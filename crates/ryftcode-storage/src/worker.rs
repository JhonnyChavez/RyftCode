use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use async_channel::{Receiver, Sender, TrySendError};
use uuid::Uuid;

use crate::{
    AgentProfileRecord, ArchivedSessionRecord, LayoutRevision, LayoutSnapshot, MemoryDraft,
    MemoryRecord, MemoryScope, ProjectRecord, SessionRecord, Settings, StorageError, StoragePaths,
    WorkspaceRecord, WorkspaceSnapshot, database::StorageDatabase, paths::directory_identity,
    settings::SettingsRepository as SettingsFile, utc_now,
};

const QUEUE_CAPACITY: usize = 32;
const RETAIN_BACKUPS: usize = 5;

type Operation = Box<dyn FnOnce(&mut Worker) + Send>;

struct Worker {
    database: StorageDatabase,
    settings: SettingsFile,
    paths: StoragePaths,
    _writer_lock: File,
}

#[derive(Clone)]
pub struct StorageRepository {
    pending: Sender<Operation>,
    stopped: Receiver<()>,
    drained: Arc<AtomicBool>,
}

pub struct BackupReport {
    pub path: PathBuf,
    /// A backup can succeed while pruning old backups fails.
    pub retention_error: Option<std::io::ErrorKind>,
}

impl StorageRepository {
    pub async fn open_local() -> Result<Self, StorageError> {
        Self::start(StoragePaths::from_local_app_data).await
    }

    pub async fn open(paths: StoragePaths) -> Result<Self, StorageError> {
        Self::start(move || Ok(paths)).await
    }

    async fn start(
        paths: impl FnOnce() -> Result<StoragePaths, crate::PathError> + Send + 'static,
    ) -> Result<Self, StorageError> {
        let (pending, operations) = async_channel::bounded::<Operation>(QUEUE_CAPACITY);
        let (started, startup) = async_channel::bounded::<Result<(), StorageError>>(1);
        let (lifetime, stopped) = async_channel::bounded::<()>(1);
        let drained = Arc::new(AtomicBool::new(false));
        let worker_drained = drained.clone();
        thread::Builder::new()
            .name("ryftcode-storage".into())
            .spawn(move || {
                let _lifetime = lifetime;
                let mut worker = match paths().map_err(StorageError::from).and_then(Worker::open) {
                    Ok(worker) => worker,
                    Err(error) => {
                        let _ = started.try_send(Err(error));
                        return;
                    }
                };
                if started.try_send(Ok(())).is_err() {
                    return;
                }
                while let Ok(operation) = operations.recv_blocking() {
                    operation(&mut worker);
                }
                drop(worker);
                worker_drained.store(true, Ordering::Release);
                tracing::debug!("storage worker drained");
            })?;
        startup
            .recv()
            .await
            .map_err(|_| StorageError::WorkerStopped)??;
        Ok(Self {
            pending,
            stopped,
            drained,
        })
    }

    async fn call<T: Send + 'static>(
        &self,
        operation: impl FnOnce(&mut Worker) -> Result<T, StorageError> + Send + 'static,
    ) -> Result<T, StorageError> {
        let (reply, answer) = async_channel::bounded(1);
        self.pending
            .try_send(Box::new(move |worker| {
                let result = operation(worker);
                // Dropping a waiter's future does not cancel an accepted write.
                let _ = reply.try_send(result);
            }))
            .map_err(|error| match error {
                TrySendError::Full(_) => StorageError::QueueFull,
                TrySendError::Closed(_) => StorageError::WorkerClosed,
            })?;
        answer
            .recv()
            .await
            .map_err(|_| StorageError::WorkerStopped)?
    }

    /// Stop accepting requests and await every accepted operation and lock release.
    pub async fn shutdown(&self) -> Result<(), StorageError> {
        self.pending.close();
        let _ = self.stopped.recv().await;
        if self.drained.load(Ordering::Acquire) {
            Ok(())
        } else {
            Err(StorageError::WorkerStopped)
        }
    }

    pub fn projects(&self) -> ProjectRepository {
        ProjectRepository(self.clone())
    }
    pub fn workspaces(&self) -> WorkspaceRepository {
        WorkspaceRepository(self.clone())
    }
    pub fn sessions(&self) -> SessionRepository {
        SessionRepository(self.clone())
    }
    pub fn settings(&self) -> SettingsRepository {
        SettingsRepository(self.clone())
    }
    pub fn memory(&self) -> MemoryRepository {
        MemoryRepository(self.clone())
    }

    pub async fn backup(&self) -> Result<BackupReport, StorageError> {
        self.call(|worker| {
            let path = worker
                .paths
                .backups
                .join(format!("ryftcode-{}.db", Uuid::new_v4()));
            worker.database.backup_to(&path)?;
            let retention_error = prune_backups(&worker.paths.backups, &path)
                .err()
                .map(|error| error.kind());
            Ok(BackupReport {
                path,
                retention_error,
            })
        })
        .await
    }

    /// Recovery works even when the primary database cannot be opened.
    /// The recovered database is staged alongside backups for explicit adoption.
    pub async fn recover_backup(
        paths: StoragePaths,
        source: PathBuf,
    ) -> Result<PathBuf, StorageError> {
        let (reply, answer) = async_channel::bounded(1);
        thread::Builder::new()
            .name("ryftcode-storage-recovery".into())
            .spawn(move || {
                let result = (|| {
                    paths.prepare()?;
                    let _lock = paths.acquire_writer_lock()?;
                    let dest = paths
                        .backups
                        .join(format!("recovered-{}.db", Uuid::new_v4()));
                    StorageDatabase::restore_backup_to(&source, &dest)?;
                    Ok(dest)
                })();
                let _ = reply.try_send(result);
            })?;
        answer
            .recv()
            .await
            .map_err(|_| StorageError::WorkerStopped)?
    }
}

impl Worker {
    fn open(paths: StoragePaths) -> Result<Self, StorageError> {
        paths.prepare()?;
        let writer_lock = paths.acquire_writer_lock()?;
        let database = StorageDatabase::open(&paths.database)?;
        let settings = SettingsFile::new(&paths);
        Ok(Self {
            database,
            settings,
            paths,
            _writer_lock: writer_lock,
        })
    }
}

fn prune_backups(root: &Path, newest: &Path) -> std::io::Result<()> {
    let mut previous = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        let managed = entry
            .file_name()
            .to_str()
            .and_then(|name| {
                name.strip_prefix("ryftcode-")?
                    .strip_suffix(".db")?
                    .parse::<Uuid>()
                    .ok()
            })
            .is_some();
        if managed && path != newest && entry.file_type()?.is_file() {
            previous.push((entry.metadata()?.modified()?, path));
        }
    }
    previous.sort_unstable();
    let outdated = previous.len().saturating_sub(RETAIN_BACKUPS - 1);
    for (_, path) in previous.into_iter().take(outdated) {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[derive(Clone)]
pub struct ProjectRepository(StorageRepository);

#[derive(Clone)]
pub struct WorkspaceRepository(StorageRepository);

#[derive(Clone)]
pub struct SessionRepository(StorageRepository);

#[derive(Clone)]
pub struct SettingsRepository(StorageRepository);

#[derive(Clone)]
pub struct MemoryRepository(StorageRepository);

impl MemoryRepository {
    pub async fn create(&self, draft: MemoryDraft) -> Result<MemoryRecord, StorageError> {
        self.0
            .call(move |worker| worker.database.memory_create(draft))
            .await
    }

    pub async fn get(
        &self,
        scope: MemoryScope,
        id: Uuid,
    ) -> Result<Option<MemoryRecord>, StorageError> {
        self.0
            .call(move |worker| worker.database.memory_get(&scope, id))
            .await
    }

    pub async fn list(
        &self,
        scope: MemoryScope,
        query: String,
    ) -> Result<Vec<MemoryRecord>, StorageError> {
        self.0
            .call(move |worker| worker.database.memory_list(&scope, &query))
            .await
    }

    pub async fn update(
        &self,
        scope: MemoryScope,
        id: Uuid,
        expected_revision: u64,
        draft: MemoryDraft,
    ) -> Result<MemoryRecord, StorageError> {
        self.0
            .call(move |worker| {
                worker
                    .database
                    .memory_update(&scope, id, expected_revision, draft)
            })
            .await
    }

    pub async fn set_active(
        &self,
        scope: MemoryScope,
        id: Uuid,
        expected_revision: u64,
        active: bool,
    ) -> Result<MemoryRecord, StorageError> {
        self.0
            .call(move |worker| {
                worker
                    .database
                    .memory_set_active(&scope, id, expected_revision, active)
            })
            .await
    }

    pub async fn delete(
        &self,
        scope: MemoryScope,
        id: Uuid,
        expected_revision: u64,
    ) -> Result<(), StorageError> {
        self.0
            .call(move |worker| worker.database.memory_delete(&scope, id, expected_revision))
            .await
    }
}

impl ProjectRepository {
    /// Registers one existing local directory. Equivalent paths return the
    /// original record so a user-selected name and archive state are retained.
    pub async fn register(&self, path: PathBuf) -> Result<ProjectRecord, StorageError> {
        self.0
            .call(move |worker| {
                if !path.is_absolute() {
                    return Err(StorageError::InvalidPersistentState(
                        "project path must be absolute",
                    ));
                }
                let metadata = fs::metadata(&path)?;
                if !metadata.is_dir() {
                    return Err(StorageError::InvalidPersistentState(
                        "project path must be an existing directory",
                    ));
                }
                let canonical_path = fs::canonicalize(&path)?;
                let directory_identity = directory_identity(&canonical_path)?.ok_or(
                    StorageError::InvalidPersistentState(
                        "project directory identity is unavailable",
                    ),
                )?;
                if let Some(existing) = worker
                    .database
                    .project_by_directory_identity(&directory_identity)?
                {
                    return Ok(existing);
                }
                let name = project_name(&path)?;
                let now = utc_now();
                let project = ProjectRecord {
                    id: Uuid::new_v4(),
                    name,
                    display_path: path,
                    directory_identity: Some(directory_identity),
                    created_at_unix_seconds: now,
                    last_opened_at_unix_seconds: Some(now),
                    archived_at_unix_seconds: None,
                };
                worker.database.upsert_project(&project)?;
                Ok(project)
            })
            .await
    }

    pub async fn save(&self, mut project: ProjectRecord) -> Result<(), StorageError> {
        self.0
            .call(move |worker| {
                if !project.display_path.is_absolute() {
                    return Err(StorageError::InvalidPersistentState(
                        "project path must be absolute",
                    ));
                }
                project.directory_identity = directory_identity(&project.display_path)?;
                worker.database.upsert_project(&project)
            })
            .await
    }

    pub async fn list(&self) -> Result<Vec<ProjectRecord>, StorageError> {
        self.0.call(|worker| worker.database.list_projects()).await
    }

    pub async fn archive(&self, id: Uuid) -> Result<bool, StorageError> {
        self.0
            .call(move |worker| worker.database.archive_project(id, utc_now()))
            .await
    }

    pub async fn restore(&self, id: Uuid) -> Result<bool, StorageError> {
        self.0
            .call(move |worker| worker.database.restore_project(id))
            .await
    }

    pub async fn rename(&self, id: Uuid, name: String) -> Result<bool, StorageError> {
        let name = name.trim().to_owned();
        if name.is_empty() || name.chars().count() > 256 {
            return Err(StorageError::InvalidPersistentState(
                "project name must contain 1 to 256 characters",
            ));
        }
        self.0
            .call(move |worker| worker.database.rename_project(id, &name))
            .await
    }

    pub async fn remove(&self, id: Uuid) -> Result<bool, StorageError> {
        self.0
            .call(move |worker| worker.database.remove_project(id))
            .await
    }
}

fn project_name(path: &Path) -> Result<String, StorageError> {
    let name = path
        .file_name()
        .map(|part| part.to_string_lossy().trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "Local project".to_owned());
    if name.chars().count() > 256 {
        return Err(StorageError::InvalidPersistentState(
            "project directory name exceeds 256 characters",
        ));
    }
    Ok(name)
}

impl WorkspaceRepository {
    /// Saves the workspace, all its session records and the layout as one revision.
    pub async fn save(
        &self,
        workspace: WorkspaceRecord,
        sessions: Vec<SessionRecord>,
        layout: LayoutSnapshot,
        expected: Option<LayoutRevision>,
    ) -> Result<LayoutRevision, StorageError> {
        self.0
            .call(move |worker| {
                worker
                    .database
                    .save_workspace(workspace, sessions, layout, expected)
            })
            .await
    }

    pub async fn load(&self, id: Uuid) -> Result<Option<WorkspaceSnapshot>, StorageError> {
        self.0
            .call(move |worker| worker.database.load_workspace(id))
            .await
    }

    pub async fn list(&self) -> Result<Vec<WorkspaceRecord>, StorageError> {
        self.0
            .call(|worker| worker.database.list_workspaces())
            .await
    }
}

impl SessionRepository {
    pub async fn archive(&self, session: Uuid) -> Result<(), StorageError> {
        self.0
            .call(move |worker| worker.database.archive_session(session, utc_now()))
            .await
    }

    pub async fn archives(&self) -> Result<Vec<ArchivedSessionRecord>, StorageError> {
        self.0
            .call(|worker| worker.database.list_archived_sessions())
            .await
    }

    pub async fn remove_archive(&self, session: Uuid) -> Result<bool, StorageError> {
        self.0
            .call(move |worker| worker.database.delete_archived_session(session))
            .await
    }

    pub async fn save_profile_label(
        &self,
        profile: AgentProfileRecord,
    ) -> Result<(), StorageError> {
        self.0
            .call(move |worker| worker.database.upsert_agent_profile(&profile))
            .await
    }

    pub async fn profile_labels(&self) -> Result<Vec<AgentProfileRecord>, StorageError> {
        self.0
            .call(|worker| worker.database.list_agent_profiles())
            .await
    }
}

impl SettingsRepository {
    pub async fn save_desktop_notifications(&self, enabled: bool) -> Result<(), StorageError> {
        self.0
            .call(move |worker| {
                let mut settings = worker.settings.load()?;
                settings.privacy.desktop_notifications = enabled;
                Ok(worker.settings.save(&settings)?)
            })
            .await
    }

    pub async fn save_terminal(
        &self,
        terminal: crate::TerminalSettings,
    ) -> Result<(), StorageError> {
        self.0
            .call(move |worker| {
                let mut settings = worker.settings.load()?;
                settings.terminal = terminal;
                Ok(worker.settings.save(&settings)?)
            })
            .await
    }

    pub async fn save_sidebar(&self, width: u16, visible: bool) -> Result<(), StorageError> {
        self.0
            .call(move |worker| {
                let mut settings = worker.settings.load()?;
                settings.appearance.sidebar_width = width;
                settings.appearance.sidebar_visible = visible;
                Ok(worker.settings.save(&settings)?)
            })
            .await
    }

    pub async fn load(&self) -> Result<Settings, StorageError> {
        self.0.call(|worker| Ok(worker.settings.load()?)).await
    }

    pub async fn save(&self, settings: Settings) -> Result<(), StorageError> {
        self.0
            .call(move |worker| Ok(worker.settings.save(&settings)?))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        future::Future,
        sync::mpsc,
        task::{Context, Poll, Wake, Waker},
        time::{Duration, Instant},
    };

    struct ThreadWake(thread::Thread);

    impl Wake for ThreadWake {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }

    fn block_on<T>(future: impl Future<Output = T>) -> T {
        let mut future = std::pin::pin!(future);
        let waker = Waker::from(Arc::new(ThreadWake(thread::current())));
        let mut context = Context::from_waker(&waker);
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let Poll::Ready(result) = future.as_mut().poll(&mut context) {
                return result;
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            assert!(!remaining.is_zero(), "storage operation timed out");
            thread::park_timeout(remaining);
        }
    }

    fn draft(scope: MemoryScope, key: &str, text: &str) -> MemoryDraft {
        MemoryDraft {
            scope,
            key: key.into(),
            text: text.into(),
            kind: crate::MemoryKind::Preference,
            origin: crate::MemoryOrigin::User,
        }
    }

    #[test]
    fn memory_crud_is_scoped_versioned_and_survives_reopen() {
        let root = tempfile::tempdir().unwrap();
        let paths = StoragePaths::from_root(root.path().join("storage"));
        let directory_a = root.path().join("proyecto ñ");
        let directory_b = root.path().join("proyecto b");
        fs::create_dir_all(&directory_a).unwrap();
        fs::create_dir_all(&directory_b).unwrap();
        let storage = block_on(StorageRepository::open(paths.clone())).unwrap();
        let project_a = block_on(storage.projects().register(directory_a)).unwrap();
        let project_b = block_on(storage.projects().register(directory_b)).unwrap();
        let a = MemoryScope::Project(project_a.id);
        let b = MemoryScope::Project(project_b.id);
        let module = MemoryScope::Module {
            project_id: project_a.id,
            module_key: "src/módulo".into(),
        };
        let memory = storage.memory();
        let first = block_on(memory.create(draft(a.clone(), "Idioma", "Español 🦀"))).unwrap();
        assert_eq!(first.revision, 1);
        let _other = block_on(memory.create(draft(b.clone(), "idioma", "Português"))).unwrap();
        let _module = block_on(memory.create(draft(module.clone(), "idioma", "Euskara"))).unwrap();
        let _personal =
            block_on(memory.create(draft(MemoryScope::Personal, "idioma", "Català"))).unwrap();
        assert!(matches!(
            block_on(memory.create(draft(a.clone(), "IDIOMA", "Otro"))),
            Err(StorageError::DuplicateMemory)
        ));
        assert_eq!(
            block_on(memory.list(a.clone(), "ESPAÑOL".into()))
                .unwrap()
                .len(),
            1
        );
        assert!(
            block_on(memory.list(b.clone(), "español".into()))
                .unwrap()
                .is_empty()
        );
        assert!(
            block_on(memory.list(module.clone(), "português".into()))
                .unwrap()
                .is_empty()
        );
        assert!(block_on(memory.get(b.clone(), first.id)).unwrap().is_none());
        assert!(matches!(
            block_on(memory.delete(b, first.id, first.revision)),
            Err(StorageError::StaleMemory)
        ));
        let edited =
            block_on(memory.update(a.clone(), first.id, 1, draft(a.clone(), "Idioma", "日本語")))
                .unwrap();
        assert_eq!(edited.revision, 2);
        assert!(matches!(
            block_on(memory.update(a.clone(), first.id, 1, draft(a.clone(), "Idioma", "stale"))),
            Err(StorageError::StaleMemory)
        ));
        let disabled = block_on(memory.set_active(a.clone(), first.id, 2, false)).unwrap();
        assert!(!disabled.active);
        let replacement = block_on(memory.create(draft(a.clone(), "idioma", "Active"))).unwrap();
        assert!(matches!(
            block_on(memory.set_active(a.clone(), first.id, disabled.revision, true)),
            Err(StorageError::DuplicateMemory)
        ));
        assert_eq!(
            block_on(memory.get(a.clone(), first.id))
                .unwrap()
                .unwrap()
                .revision,
            disabled.revision
        );
        block_on(storage.shutdown()).unwrap();
        let reopened = block_on(StorageRepository::open(paths.clone())).unwrap();
        let memory = reopened.memory();
        assert_eq!(
            block_on(memory.list(a.clone(), "日本".into()))
                .unwrap()
                .len(),
            1
        );
        block_on(memory.delete(a.clone(), first.id, disabled.revision)).unwrap();
        assert!(block_on(memory.list(a, "日本".into())).unwrap().is_empty());
        assert!(block_on(reopened.projects().remove(project_b.id)).unwrap());
        assert!(
            block_on(memory.list(MemoryScope::Project(project_b.id), String::new()))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            block_on(memory.list(module, String::new())).unwrap().len(),
            1
        );
        assert_eq!(
            block_on(memory.list(MemoryScope::Personal, String::new()))
                .unwrap()
                .len(),
            1
        );
        block_on(reopened.shutdown()).unwrap();
        let database = StorageDatabase::open(&paths.database).unwrap();
        let revisions: i64 = database
            .connection
            .query_row(
                "SELECT COUNT(*) FROM memory_revisions WHERE memory_id=?1",
                [first.id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(revisions, 0);
        assert_eq!(
            database
                .memory_get(&MemoryScope::Project(project_a.id), replacement.id)
                .unwrap()
                .unwrap()
                .text,
            "Active"
        );
    }

    #[test]
    fn memory_rejects_bad_module_keys_and_common_synthetic_secret_markers() {
        let root = tempfile::tempdir().unwrap();
        let storage = block_on(StorageRepository::open(StoragePaths::from_root(
            root.path().to_path_buf(),
        )))
        .unwrap();
        let memory = storage.memory();
        for module_key in [
            "../outside",
            "/absolute",
            "src/../outside",
            "C:/root",
            "a\\b",
        ] {
            let scope = MemoryScope::Module {
                project_id: Uuid::new_v4(),
                module_key: module_key.into(),
            };
            assert!(matches!(
                block_on(memory.create(draft(scope, "key", "value"))),
                Err(StorageError::InvalidPersistentState(_))
            ));
        }
        for value in [
            "api_key=synthetic",
            "Bearer synthetic",
            "-----BEGIN PRIVATE KEY-----",
        ] {
            assert!(matches!(
                block_on(memory.create(draft(MemoryScope::Personal, "key", value))),
                Err(StorageError::SensitiveMemory)
            ));
        }
        let secret_scope = MemoryScope::Module {
            project_id: Uuid::new_v4(),
            module_key: "src/api_key=synthetic".into(),
        };
        assert!(matches!(
            block_on(memory.create(draft(secret_scope, "key", "value"))),
            Err(StorageError::SensitiveMemory)
        ));
        let sensitive = draft(MemoryScope::Personal, "hidden-key", "hidden-value");
        let debug = format!("{sensitive:?}");
        assert!(!debug.contains("hidden-key"));
        assert!(!debug.contains("hidden-value"));
        assert!(
            block_on(memory.list(MemoryScope::Personal, "".into()))
                .unwrap()
                .is_empty()
        );
        block_on(storage.shutdown()).unwrap();
    }

    #[test]
    fn memory_concurrent_compare_and_swap_allows_one_writer() {
        let root = tempfile::tempdir().unwrap();
        let storage = block_on(StorageRepository::open(StoragePaths::from_root(
            root.path().to_path_buf(),
        )))
        .unwrap();
        let memory = storage.memory();
        let scope = MemoryScope::Personal;
        let record = block_on(memory.create(draft(scope.clone(), "key", "original"))).unwrap();
        let barrier = std::sync::Barrier::new(2);
        let results = thread::scope(|threads| {
            let edit = || {
                barrier.wait();
                block_on(memory.update(
                    scope.clone(),
                    record.id,
                    record.revision,
                    draft(scope.clone(), "key", "updated"),
                ))
            };
            let first = threads.spawn(edit);
            let second = edit();
            [first.join().unwrap(), second]
        });
        assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
        assert_eq!(
            results
                .iter()
                .filter(|result| matches!(result, Err(StorageError::StaleMemory)))
                .count(),
            1
        );
        block_on(storage.shutdown()).unwrap();
    }

    #[test]
    fn writer_lock_is_exclusive_until_shutdown_finishes() {
        let root = tempfile::tempdir().unwrap();
        let paths = StoragePaths::from_root(root.path().to_path_buf());
        let first = block_on(StorageRepository::open(paths.clone())).unwrap();
        assert!(matches!(
            block_on(StorageRepository::open(paths.clone())),
            Err(StorageError::WriterBusy)
        ));
        block_on(first.shutdown()).unwrap();
        let reopened = block_on(StorageRepository::open(paths)).unwrap();
        block_on(reopened.shutdown()).unwrap();
    }

    #[test]
    fn partial_preferences_survive_reopen_without_overwriting_other_fields() {
        let root = tempfile::tempdir().unwrap();
        let paths = StoragePaths::from_root(root.path().to_path_buf());
        let storage = block_on(StorageRepository::open(paths.clone())).unwrap();
        let mut initial = Settings::default();
        assert!(!initial.privacy.desktop_notifications);
        initial.general.restore_layout = false;
        block_on(storage.settings().save(initial.clone())).unwrap();
        let terminal = crate::TerminalSettings {
            font: crate::TerminalFont::AzeretMono,
            font_size: 21,
            scrollback_lines: 123,
        };
        block_on(storage.settings().save_terminal(terminal.clone())).unwrap();
        block_on(storage.settings().save_desktop_notifications(true)).unwrap();
        block_on(storage.settings().save_sidebar(300, false)).unwrap();
        block_on(storage.shutdown()).unwrap();

        let reopened = block_on(StorageRepository::open(paths)).unwrap();
        let observed = block_on(reopened.settings().load()).unwrap();
        assert_eq!(observed.general, initial.general);
        assert_eq!(observed.terminal, terminal);
        assert!(observed.privacy.desktop_notifications);
        assert!(!observed.privacy.diagnostics_opt_in);
        assert_eq!(observed.appearance.sidebar_width, 300);
        assert!(!observed.appearance.sidebar_visible);
        block_on(reopened.shutdown()).unwrap();
    }

    #[test]
    fn closing_drains_the_bounded_queue_and_rejects_new_requests() {
        let root = tempfile::tempdir().unwrap();
        let paths = StoragePaths::from_root(root.path().to_path_buf());
        let storage = block_on(StorageRepository::open(paths.clone())).unwrap();
        let (started, running) = mpsc::sync_channel(0);
        let (release, wait) = mpsc::sync_channel(0);
        assert!(
            storage
                .pending
                .try_send(Box::new(move |_| {
                    started.send(()).unwrap();
                    wait.recv().unwrap();
                }))
                .is_ok()
        );
        running.recv_timeout(Duration::from_secs(5)).unwrap();

        let (complete, done) = mpsc::channel();
        for index in 0..QUEUE_CAPACITY {
            let complete = complete.clone();
            assert!(
                storage
                    .pending
                    .try_send(Box::new(move |worker| {
                        let mut settings = Settings::default();
                        settings.appearance.sidebar_width = 248 + u16::try_from(index).unwrap();
                        complete.send(worker.settings.save(&settings)).unwrap();
                    }))
                    .is_ok()
            );
        }
        assert!(matches!(
            block_on(storage.settings().load()),
            Err(StorageError::QueueFull)
        ));
        let mut stopping = std::pin::pin!(storage.shutdown());
        let waker = Waker::from(Arc::new(ThreadWake(thread::current())));
        let mut context = Context::from_waker(&waker);
        assert!(stopping.as_mut().poll(&mut context).is_pending());
        assert!(matches!(
            block_on(storage.settings().load()),
            Err(StorageError::WorkerClosed)
        ));
        release.send(()).unwrap();
        block_on(stopping).unwrap();
        for _ in 0..QUEUE_CAPACITY {
            done.recv_timeout(Duration::from_secs(5)).unwrap().unwrap();
        }
        let reopened = block_on(StorageRepository::open(paths)).unwrap();
        let settings = block_on(reopened.settings().load()).unwrap();
        assert_eq!(
            usize::from(settings.appearance.sidebar_width),
            248 + QUEUE_CAPACITY - 1
        );
        block_on(reopened.shutdown()).unwrap();
    }

    #[test]
    fn projects_keep_lossless_paths_and_removal_never_touches_the_directory() {
        let root = tempfile::tempdir().unwrap();
        let paths = StoragePaths::from_root(root.path().join("storage"));
        let project_path = root.path().join("日本語 carpeta local");
        fs::create_dir_all(project_path.join("sub")).unwrap();
        let marker = project_path.join("keep.txt");
        fs::write(&marker, b"fixture").unwrap();
        let repo = block_on(StorageRepository::open(paths.clone())).unwrap();
        let project = ProjectRecord {
            id: Uuid::new_v4(),
            name: "Proyecto de prueba".into(),
            display_path: project_path.clone(),
            directory_identity: None,
            created_at_unix_seconds: utc_now(),
            last_opened_at_unix_seconds: None,
            archived_at_unix_seconds: None,
        };
        block_on(repo.projects().save(project.clone())).unwrap();
        let alias = ProjectRecord {
            id: Uuid::new_v4(),
            display_path: project_path.join("sub").join(".."),
            ..project.clone()
        };
        assert!(block_on(repo.projects().save(alias)).is_err());
        let missing = ProjectRecord {
            id: Uuid::new_v4(),
            display_path: root.path().join("desconectado"),
            ..project.clone()
        };
        block_on(repo.projects().save(missing.clone())).unwrap();
        block_on(repo.shutdown()).unwrap();
        let reopened = block_on(StorageRepository::open(paths)).unwrap();
        let records = block_on(reopened.projects().list()).unwrap();
        let persisted = records
            .iter()
            .find(|record| record.id == project.id)
            .unwrap();
        assert_eq!(persisted.display_path, project_path);
        assert!(persisted.directory_identity.is_some());
        assert!(
            records
                .iter()
                .any(|record| record.id == missing.id && record.directory_identity.is_none())
        );
        assert!(block_on(reopened.projects().remove(project.id)).unwrap());
        assert_eq!(fs::read(marker).unwrap(), b"fixture");
        block_on(reopened.shutdown()).unwrap();
    }

    #[test]
    fn registering_an_alias_keeps_project_metadata_and_archive_state() {
        let root = tempfile::tempdir().unwrap();
        let paths = StoragePaths::from_root(root.path().join("storage"));
        let project_path = root.path().join("proyecto ñ");
        fs::create_dir_all(project_path.join("child")).unwrap();
        let repo = block_on(StorageRepository::open(paths)).unwrap();

        let registered = block_on(repo.projects().register(project_path.clone())).unwrap();
        assert_eq!(registered.name, "proyecto ñ");
        assert_eq!(registered.display_path, project_path);
        assert!(registered.directory_identity.is_some());
        assert!(block_on(repo.projects().rename(registered.id, "Mi proyecto".into())).unwrap());
        assert!(block_on(repo.projects().archive(registered.id)).unwrap());

        let alias = project_path.join("child").join("..");
        let returned = block_on(repo.projects().register(alias)).unwrap();
        assert_eq!(returned.id, registered.id);
        assert_eq!(returned.name, "Mi proyecto");
        assert!(returned.archived_at_unix_seconds.is_some());
        assert!(block_on(repo.projects().restore(registered.id)).unwrap());
        assert!(!block_on(repo.projects().restore(registered.id)).unwrap());

        let missing = root.path().join("missing project");
        assert!(block_on(repo.projects().register(missing)).is_err());
        assert!(block_on(repo.shutdown()).is_ok());
    }

    #[test]
    fn recovery_stages_a_valid_backup_without_replacing_a_corrupt_primary() {
        let root = tempfile::tempdir().unwrap();
        let paths = StoragePaths::from_root(root.path().to_path_buf());
        let repo = block_on(StorageRepository::open(paths.clone())).unwrap();
        let report = block_on(repo.backup()).unwrap();
        assert!(report.retention_error.is_none());
        block_on(repo.shutdown()).unwrap();
        let corrupted = b"invalid SQLite fixture";
        fs::write(&paths.database, corrupted).unwrap();
        assert!(block_on(StorageRepository::open(paths.clone())).is_err());
        assert_eq!(fs::read(&paths.database).unwrap(), corrupted);
        let recovered = block_on(StorageRepository::recover_backup(
            paths.clone(),
            report.path,
        ))
        .unwrap();
        assert_eq!(recovered.parent(), Some(paths.backups.as_path()));
        assert_eq!(fs::read(&paths.database).unwrap(), corrupted);
        assert!(StorageDatabase::validate_backup(&recovered).is_ok());
    }

    #[test]
    fn concurrent_saves_of_the_same_revision_acknowledge_only_one_write() {
        let root = tempfile::tempdir().unwrap();
        let paths = StoragePaths::from_root(root.path().to_path_buf());
        let repo = block_on(StorageRepository::open(paths)).unwrap();
        let workspace = WorkspaceRecord {
            id: Uuid::new_v4(),
            selected_project_id: None,
            name: "Concurrent workspace".into(),
            updated_at_unix_seconds: utc_now(),
        };
        let workspace_repo = repo.workspaces();
        assert_eq!(
            block_on(workspace_repo.save(
                workspace.clone(),
                Vec::new(),
                LayoutSnapshot::default(),
                None
            ))
            .unwrap(),
            0
        );
        let barrier = std::sync::Barrier::new(2);
        let results = thread::scope(|scope| {
            let save = || {
                barrier.wait();
                block_on(workspace_repo.save(
                    workspace.clone(),
                    Vec::new(),
                    LayoutSnapshot::default(),
                    Some(0),
                ))
            };
            let first = scope.spawn(save);
            let second = save();
            [first.join().unwrap(), second]
        });
        assert_eq!(
            results
                .iter()
                .filter(|result| matches!(result, Ok(1)))
                .count(),
            1
        );
        assert_eq!(
            results
                .iter()
                .filter(|result| matches!(result, Err(StorageError::StaleLayout)))
                .count(),
            1
        );
        assert_eq!(
            block_on(workspace_repo.load(workspace.id))
                .unwrap()
                .unwrap()
                .revision,
            1
        );
        block_on(repo.shutdown()).unwrap();
    }
}
