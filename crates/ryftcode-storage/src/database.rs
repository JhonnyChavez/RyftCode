use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use uuid::Uuid;

use crate::{
    LayoutRevision, LayoutSnapshot, MAX_LAYOUT_BYTES, StorageError,
    paths::{decode_path, encode_path},
};

const MIGRATIONS: &[(i64, &str)] = &[
    (1, include_str!("migrations/001_initial.sql")),
    (2, include_str!("migrations/002_repository_indexes.sql")),
    (3, include_str!("migrations/003_explicit_memory.sql")),
];
const CURRENT_SCHEMA_VERSION: i64 = 3;
const BUSY_TIMEOUT_MILLISECONDS: i64 = 3_000;
const MAX_SESSIONS_PER_WORKSPACE: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectRecord {
    pub id: Uuid,
    pub name: String,
    pub display_path: PathBuf,
    pub directory_identity: Option<Vec<u8>>,
    pub created_at_unix_seconds: i64,
    pub last_opened_at_unix_seconds: Option<i64>,
    pub archived_at_unix_seconds: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceRecord {
    pub id: Uuid,
    pub selected_project_id: Option<Uuid>,
    pub name: String,
    pub updated_at_unix_seconds: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentProfileRecord {
    pub id: Uuid,
    pub provider: String,
    pub display_name: String,
    pub created_at_unix_seconds: i64,
    pub updated_at_unix_seconds: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionKind {
    Shell,
    Agent,
    Custom,
}

impl SessionKind {
    fn as_db(self) -> &'static str {
        match self {
            Self::Shell => "shell",
            Self::Agent => "agent",
            Self::Custom => "custom",
        }
    }

    fn from_db(value: &str) -> Result<Self, StorageError> {
        match value {
            "shell" => Ok(Self::Shell),
            "agent" => Ok(Self::Agent),
            "custom" => Ok(Self::Custom),
            _ => Err(StorageError::InvalidPersistentState("unknown session kind")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservedProcessStatus {
    Starting,
    Running,
    Interrupted,
    Exited,
    Failed,
    Stopped,
}

impl ObservedProcessStatus {
    /// Process IDs and live process state never survive a storage round-trip.
    fn persisted(self) -> Self {
        match self {
            Self::Starting | Self::Running => Self::Interrupted,
            other => other,
        }
    }

    fn as_db(self) -> &'static str {
        match self.persisted() {
            Self::Interrupted => "interrupted",
            Self::Exited => "exited",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
            Self::Starting | Self::Running => unreachable!("transient statuses are normalized"),
        }
    }

    fn from_db(value: &str) -> Result<Self, StorageError> {
        match value {
            "interrupted" => Ok(Self::Interrupted),
            "exited" => Ok(Self::Exited),
            "failed" => Ok(Self::Failed),
            "stopped" => Ok(Self::Stopped),
            _ => Err(StorageError::InvalidPersistentState(
                "unknown persisted process status",
            )),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRecord {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub profile_id: Option<Uuid>,
    pub kind: SessionKind,
    pub provider: Option<String>,
    pub title: String,
    pub working_directory: PathBuf,
    pub created_at_unix_seconds: i64,
    pub ended_at_unix_seconds: Option<i64>,
    pub exit_code: Option<i64>,
    pub observed_process_status: ObservedProcessStatus,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceSnapshot {
    pub workspace: WorkspaceRecord,
    pub sessions: Vec<SessionRecord>,
    pub layout: LayoutSnapshot,
    pub revision: LayoutRevision,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchivedSessionRecord {
    pub original_session_id: Uuid,
    pub project_name: Option<String>,
    pub project_path: Option<PathBuf>,
    pub profile_name: Option<String>,
    pub kind: SessionKind,
    pub provider: Option<String>,
    pub title: String,
    pub working_directory: PathBuf,
    pub created_at_unix_seconds: i64,
    pub ended_at_unix_seconds: i64,
    pub exit_code: Option<i64>,
    pub archived_at_unix_seconds: i64,
}

pub(crate) struct StorageDatabase {
    pub(crate) connection: Connection,
}

impl StorageDatabase {
    pub(crate) fn open(path: &Path) -> Result<Self, StorageError> {
        if path.try_exists()? {
            Self::preflight_existing_database(path)?;
        }
        let connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_millis(BUSY_TIMEOUT_MILLISECONDS as u64))?;
        connection.pragma_update(None, "trusted_schema", "OFF")?;
        if connection.query_row("PRAGMA busy_timeout", [], |row| row.get::<_, i64>(0))?
            != BUSY_TIMEOUT_MILLISECONDS
        {
            return Err(StorageError::BusyTimeoutUnavailable);
        }
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        if connection.query_row("PRAGMA foreign_keys", [], |row| row.get::<_, i64>(0))? != 1 {
            return Err(StorageError::ForeignKeysDisabled);
        }
        if !connection
            .query_row("PRAGMA journal_mode", [], |row| row.get::<_, String>(0))?
            .eq_ignore_ascii_case("wal")
        {
            return Err(StorageError::WalUnavailable);
        }
        let mut database = Self { connection };
        database.migrate()?;
        Ok(database)
    }

    fn migrate(&mut self) -> Result<(), StorageError> {
        let current = Self::schema_version(&self.connection)?;
        for &(version, ddl) in MIGRATIONS {
            if version > current {
                apply_migration(&mut self.connection, version, ddl)?;
            }
        }
        Ok(())
    }

    pub(crate) fn upsert_project(&mut self, project: &ProjectRecord) -> Result<(), StorageError> {
        let display_path = encode_path(&project.display_path);
        self.connection.execute(
            "INSERT INTO projects(id,name,display_path,directory_identity,created_at_unix_seconds,last_opened_at_unix_seconds,archived_at_unix_seconds)
             VALUES(?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(id) DO UPDATE SET name=excluded.name,display_path=excluded.display_path,
             directory_identity=excluded.directory_identity,last_opened_at_unix_seconds=excluded.last_opened_at_unix_seconds,
             archived_at_unix_seconds=excluded.archived_at_unix_seconds",
            params![project.id.to_string(), project.name, display_path, project.directory_identity,
                project.created_at_unix_seconds, project.last_opened_at_unix_seconds, project.archived_at_unix_seconds],
        )?;
        Ok(())
    }

    pub(crate) fn list_projects(&self) -> Result<Vec<ProjectRecord>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT id,name,display_path,directory_identity,created_at_unix_seconds,last_opened_at_unix_seconds,archived_at_unix_seconds
             FROM projects
             ORDER BY last_opened_at_unix_seconds DESC,created_at_unix_seconds DESC",
        )?;
        let rows = statement
            .query_map([], raw_project_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        rows.into_iter().map(ProjectRecord::try_from).collect()
    }

    pub(crate) fn project_by_directory_identity(
        &self,
        identity: &[u8],
    ) -> Result<Option<ProjectRecord>, StorageError> {
        self.connection
            .query_row(
                "SELECT id,name,display_path,directory_identity,created_at_unix_seconds,last_opened_at_unix_seconds,archived_at_unix_seconds
                 FROM projects WHERE directory_identity=?1",
                [identity],
                raw_project_from_row,
            )
            .optional()?
            .map(ProjectRecord::try_from)
            .transpose()
    }

    pub(crate) fn rename_project(&mut self, id: Uuid, name: &str) -> Result<bool, StorageError> {
        Ok(self.connection.execute(
            "UPDATE projects SET name=?2 WHERE id=?1",
            params![id.to_string(), name],
        )? == 1)
    }

    pub(crate) fn archive_project(
        &mut self,
        id: Uuid,
        archived_at_unix_seconds: i64,
    ) -> Result<bool, StorageError> {
        Ok(self.connection.execute(
            "UPDATE projects SET archived_at_unix_seconds=?2 WHERE id=?1 AND archived_at_unix_seconds IS NULL",
            params![id.to_string(), archived_at_unix_seconds],
        )? == 1)
    }

    pub(crate) fn restore_project(&mut self, id: Uuid) -> Result<bool, StorageError> {
        Ok(self.connection.execute(
            "UPDATE projects SET archived_at_unix_seconds=NULL WHERE id=?1 AND archived_at_unix_seconds IS NOT NULL",
            [id.to_string()],
        )? == 1)
    }

    pub(crate) fn remove_project(&mut self, id: Uuid) -> Result<bool, StorageError> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let deleted =
            transaction.execute("DELETE FROM projects WHERE id=?1", [id.to_string()])? == 1;
        if !deleted {
            return Ok(false);
        }
        let layouts = {
            let mut statement =
                transaction.prepare("SELECT workspace_id, CASE WHEN length(layout_json)<=?1 THEN layout_json END FROM workspace_layouts")?;
            let rows = statement.query_map([MAX_LAYOUT_BYTES as i64], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, Option<Vec<u8>>>(1)?))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for (workspace_id, payload) in layouts {
            let mut layout = decode_layout(payload.as_deref())?;
            let old_len = layout.open_projects.len();
            layout.open_projects.retain(|project_id| *project_id != id);
            if layout.selected_project == Some(id) {
                layout.selected_project = None;
            }
            if layout.open_projects.len() != old_len {
                transaction.execute(
                    "UPDATE workspace_layouts SET layout_json=?2,revision=revision+1 WHERE workspace_id=?1",
                    params![workspace_id, layout.encode()?],
                )?;
            }
        }
        transaction.commit()?;
        Ok(true)
    }

    pub(crate) fn upsert_agent_profile(
        &mut self,
        profile: &AgentProfileRecord,
    ) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO agent_profiles(id,provider,display_name,created_at_unix_seconds,updated_at_unix_seconds)
             VALUES(?1,?2,?3,?4,?5)
             ON CONFLICT(id) DO UPDATE SET provider=excluded.provider,display_name=excluded.display_name,
             updated_at_unix_seconds=excluded.updated_at_unix_seconds",
            params![profile.id.to_string(), profile.provider, profile.display_name,
                profile.created_at_unix_seconds, profile.updated_at_unix_seconds],
        )?;
        Ok(())
    }

    pub(crate) fn list_agent_profiles(&self) -> Result<Vec<AgentProfileRecord>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT id,provider,display_name,created_at_unix_seconds,updated_at_unix_seconds
             FROM agent_profiles ORDER BY provider,display_name",
        )?;
        statement
            .query_map([], agent_profile_from_row)?
            .collect::<Result<_, _>>()
            .map_err(Into::into)
    }

    pub(crate) fn save_workspace(
        &mut self,
        workspace: WorkspaceRecord,
        sessions: Vec<SessionRecord>,
        layout: LayoutSnapshot,
        expected: Option<LayoutRevision>,
    ) -> Result<LayoutRevision, StorageError> {
        layout.validate()?;
        if workspace.selected_project_id != layout.selected_project {
            return Err(StorageError::InvalidPersistentState(
                "workspace/layout selected project mismatch",
            ));
        }
        if sessions.len() > MAX_SESSIONS_PER_WORKSPACE {
            return Err(StorageError::InvalidPersistentState(
                "workspace session limit exceeded",
            ));
        }
        let session_ids: std::collections::HashSet<_> =
            sessions.iter().map(|session| session.id).collect();
        if session_ids.len() != sessions.len()
            || layout
                .session_ids()
                .into_iter()
                .any(|id| !session_ids.contains(&id))
        {
            return Err(StorageError::InvalidPersistentState(
                "layout references a missing session",
            ));
        }
        let encoded_layout = layout.encode()?;
        let encoded_sessions = sessions
            .into_iter()
            .map(EncodedSession::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = transaction
            .query_row(
                "SELECT revision FROM workspace_layouts WHERE workspace_id=?1",
                [workspace.id.to_string()],
                |row| row.get::<_, i64>(0),
            )
            .optional()?;
        if current != expected {
            return Err(StorageError::StaleLayout);
        }
        let revision = match current {
            None => 0,
            Some(value) => value
                .checked_add(1)
                .ok_or(StorageError::InvalidPersistentState(
                    "layout revision overflow",
                ))?,
        };
        check_layout_projects(&transaction, &layout)?;
        for session in &encoded_sessions {
            let archived: i64 = transaction.query_row(
                "SELECT EXISTS(SELECT 1 FROM archived_sessions WHERE original_session_id=?1)",
                [session.id.to_string()],
                |row| row.get(0),
            )?;
            if archived != 0 {
                return Err(StorageError::InvalidPersistentState(
                    "archived session cannot be reinserted",
                ));
            }
        }
        transaction.execute(
            "INSERT INTO workspaces(id,selected_project_id,name,updated_at_unix_seconds) VALUES(?1,?2,?3,?4)
             ON CONFLICT(id) DO UPDATE SET selected_project_id=excluded.selected_project_id,name=excluded.name,
             updated_at_unix_seconds=excluded.updated_at_unix_seconds",
            params![workspace.id.to_string(), workspace.selected_project_id.map(|id| id.to_string()),
                workspace.name, workspace.updated_at_unix_seconds],
        )?;
        transaction.execute(
            "DELETE FROM sessions WHERE workspace_id=?1",
            [workspace.id.to_string()],
        )?;
        for session in &encoded_sessions {
            insert_session(&transaction, workspace.id, session)?;
        }
        transaction.execute(
            "INSERT INTO workspace_layouts(workspace_id,schema_version,revision,layout_json,updated_at_unix_seconds)
             VALUES(?1,?2,?3,?4,?5)
             ON CONFLICT(workspace_id) DO UPDATE SET schema_version=excluded.schema_version,revision=excluded.revision,
             layout_json=excluded.layout_json,updated_at_unix_seconds=excluded.updated_at_unix_seconds",
            params![workspace.id.to_string(), i64::from(layout.version), revision, encoded_layout, workspace.updated_at_unix_seconds],
        )?;
        transaction.commit()?;
        Ok(revision)
    }

    pub(crate) fn load_workspace(
        &self,
        id: Uuid,
    ) -> Result<Option<WorkspaceSnapshot>, StorageError> {
        let workspace = self.connection.query_row(
            "SELECT id,selected_project_id,name,updated_at_unix_seconds FROM workspaces WHERE id=?1", [id.to_string()], workspace_from_row,
        ).optional()?;
        let Some(workspace) = workspace else {
            return Ok(None);
        };
        let (revision, schema_version, layout_data): (i64, i64, Option<Vec<u8>>) = self.connection.query_row(
            "SELECT revision,schema_version,CASE WHEN length(layout_json)<=?2 THEN layout_json END
             FROM workspace_layouts WHERE workspace_id=?1", params![id.to_string(), MAX_LAYOUT_BYTES as i64],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        ).optional()?.ok_or(StorageError::InvalidPersistentState("workspace missing layout"))?;
        let layout = decode_layout(layout_data.as_deref())?;
        if schema_version != i64::from(layout.version)
            || workspace.selected_project_id != layout.selected_project
        {
            return Err(StorageError::InvalidLayout(
                "workspace metadata does not match layout",
            ));
        }
        check_layout_projects(&self.connection, &layout)?;
        let mut statement = self.connection.prepare(
            "SELECT id,project_id,profile_id,kind,provider,title,working_directory,created_at_unix_seconds,
             ended_at_unix_seconds,exit_code,observed_process_status FROM sessions WHERE workspace_id=?1
             ORDER BY created_at_unix_seconds,id LIMIT ?2",
        )?;
        let rows = statement
            .query_map(
                params![id.to_string(), (MAX_SESSIONS_PER_WORKSPACE + 1) as i64],
                raw_session_from_row,
            )?
            .collect::<Result<Vec<_>, _>>()?;
        if rows.len() > MAX_SESSIONS_PER_WORKSPACE {
            return Err(StorageError::InvalidPersistentState(
                "workspace session limit exceeded",
            ));
        }
        let sessions = rows
            .into_iter()
            .map(SessionRecord::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        let present: std::collections::HashSet<_> =
            sessions.iter().map(|session| session.id).collect();
        if layout
            .session_ids()
            .into_iter()
            .any(|session| !present.contains(&session))
        {
            return Err(StorageError::InvalidPersistentState(
                "layout references missing session",
            ));
        }
        Ok(Some(WorkspaceSnapshot {
            workspace,
            sessions,
            layout,
            revision,
        }))
    }

    pub(crate) fn list_workspaces(&self) -> Result<Vec<WorkspaceRecord>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT id,selected_project_id,name,updated_at_unix_seconds FROM workspaces ORDER BY updated_at_unix_seconds DESC,id",
        )?;
        statement
            .query_map([], workspace_from_row)?
            .collect::<Result<_, _>>()
            .map_err(Into::into)
    }

    pub(crate) fn archive_session(
        &mut self,
        session_id: Uuid,
        archived_at_unix_seconds: i64,
    ) -> Result<(), StorageError> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (workspace_id, payload) = transaction
            .query_row(
                "SELECT sessions.workspace_id,
                 CASE WHEN length(workspace_layouts.layout_json)<=?2 THEN workspace_layouts.layout_json END FROM sessions
             JOIN workspace_layouts USING (workspace_id) WHERE sessions.id=?1",
                params![session_id.to_string(), MAX_LAYOUT_BYTES as i64],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<Vec<u8>>>(1)?)),
            )
            .optional()?
            .ok_or(StorageError::SessionNotArchivable)?;
        if decode_layout(payload.as_deref())?
            .session_ids()
            .contains(&session_id)
        {
            return Err(StorageError::SessionReferencedByLayout);
        }
        let inserted = transaction.execute(
            "INSERT INTO archived_sessions(original_session_id,project_name,project_path,profile_name,kind,provider,title,working_directory,
             created_at_unix_seconds,ended_at_unix_seconds,exit_code,archived_at_unix_seconds)
             SELECT s.id,p.name,p.display_path,a.display_name,s.kind,s.provider,s.title,s.working_directory,
             s.created_at_unix_seconds,s.ended_at_unix_seconds,s.exit_code,?1
             FROM sessions s LEFT JOIN projects p ON p.id=s.project_id LEFT JOIN agent_profiles a ON a.id=s.profile_id
             WHERE s.id=?2 AND s.ended_at_unix_seconds IS NOT NULL",
            params![archived_at_unix_seconds, session_id.to_string()],
        )?;
        if inserted != 1 {
            return Err(StorageError::SessionNotArchivable);
        }
        transaction.execute("DELETE FROM sessions WHERE id=?1", [session_id.to_string()])?;
        transaction.execute(
            "UPDATE workspace_layouts SET revision=revision+1 WHERE workspace_id=?1",
            [workspace_id],
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub(crate) fn list_archived_sessions(
        &self,
    ) -> Result<Vec<ArchivedSessionRecord>, StorageError> {
        let mut statement = self.connection.prepare(
            "SELECT original_session_id,project_name,project_path,profile_name,kind,provider,title,working_directory,
             created_at_unix_seconds,ended_at_unix_seconds,exit_code,archived_at_unix_seconds
             FROM archived_sessions ORDER BY archived_at_unix_seconds DESC,original_session_id",
        )?;
        let rows = statement
            .query_map([], raw_archive_from_row)?
            .collect::<Result<Vec<_>, _>>()?;
        rows.into_iter()
            .map(ArchivedSessionRecord::try_from)
            .collect()
    }

    pub(crate) fn delete_archived_session(
        &mut self,
        original_session_id: Uuid,
    ) -> Result<bool, StorageError> {
        Ok(self.connection.execute(
            "DELETE FROM archived_sessions WHERE original_session_id=?1",
            [original_session_id.to_string()],
        )? == 1)
    }

    pub(crate) fn backup_to(&self, destination: &Path) -> Result<(), StorageError> {
        Self::copy_database(&self.connection, destination)
    }

    pub(crate) fn validate_backup(source: &Path) -> Result<(), StorageError> {
        let source =
            Connection::open_with_flags(source, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        Self::validate_snapshot(&source)
    }

    /// Restores only to a new destination. Existing production data is never overwritten.
    pub(crate) fn restore_backup_to(source: &Path, destination: &Path) -> Result<(), StorageError> {
        let source =
            Connection::open_with_flags(source, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        Self::validate_snapshot(&source)?;
        Self::copy_database(&source, destination)
    }

    fn copy_database(source: &Connection, destination: &Path) -> Result<(), StorageError> {
        let temporary = temporary_database_path(destination)?;
        let path: &Path = &temporary;
        {
            let mut target = Connection::open(path)?;
            {
                let backup = rusqlite::backup::Backup::new(source, &mut target)?;
                let mut deferred = 0;
                loop {
                    use rusqlite::backup::StepResult::{Busy, Done, Locked, More};
                    match backup.step(128)? {
                        Done => break,
                        More => deferred = 0,
                        Busy | Locked if deferred < 30 => {
                            deferred += 1;
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        _ => {
                            return Err(StorageError::BackupIntegrity(
                                "backup could not complete".into(),
                            ));
                        }
                    }
                }
            }
            // Publish only a self-contained database file, even if the source uses WAL.
            let mode: String =
                target.query_row("PRAGMA journal_mode=DELETE", [], |row| row.get(0))?;
            if !mode.eq_ignore_ascii_case("delete") {
                return Err(StorageError::BackupIntegrity(
                    "backup uses an external journal".into(),
                ));
            }
        }
        Self::validate_backup(path)?;
        fs::OpenOptions::new().write(true).open(path)?.sync_all()?;
        temporary
            .persist_noclobber(destination)
            .map_err(|error| StorageError::Io(error.error))?;
        Ok(())
    }

    fn preflight_existing_database(path: &Path) -> Result<(), StorageError> {
        let connection =
            Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        Self::validate_existing(&connection, false)
    }

    fn validate_snapshot(connection: &Connection) -> Result<(), StorageError> {
        Self::validate_existing(connection, true)
    }

    fn validate_existing(
        connection: &Connection,
        require_schema: bool,
    ) -> Result<(), StorageError> {
        connection.pragma_update(None, "trusted_schema", "OFF")?;
        let version = Self::schema_version(connection)?;
        if require_schema && version == 0 {
            return Err(StorageError::BackupIntegrity(
                "backup lacks the RyftCode schema".into(),
            ));
        }
        if version != 0 {
            let mut expected = Connection::open_in_memory()?;
            for &(migration, ddl) in MIGRATIONS {
                if migration <= version {
                    apply_migration(&mut expected, migration, ddl)?;
                }
            }
            if schema_objects(connection)? != schema_objects(&expected)? {
                return Err(StorageError::InvalidPersistentState(
                    "database schema differs from its migrations",
                ));
            }
        }
        Self::integrity_check(connection)?;
        let foreign_key_error = connection
            .query_row("PRAGMA foreign_key_check", [], |_| Ok(()))
            .optional()?
            .is_some();
        if foreign_key_error {
            return Err(StorageError::InvalidPersistentState(
                "database contains orphaned foreign keys",
            ));
        }
        Ok(())
    }

    fn schema_version(connection: &Connection) -> Result<i64, StorageError> {
        let migration_exists: i64 = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='schema_migrations')",
            [], |row| row.get(0),
        )?;
        if migration_exists == 0 {
            let empty: i64 = connection.query_row(
                "SELECT NOT EXISTS(SELECT 1 FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*')",
                [],
                |row| row.get(0),
            )?;
            return if empty == 1 {
                Ok(0)
            } else {
                Err(StorageError::InvalidPersistentState(
                    "database lacks the RyftCode migration ledger",
                ))
            };
        }
        let (version, count, first): (i64, i64, i64) = connection.query_row(
            "SELECT COALESCE(MAX(version), 0), COUNT(*), COALESCE(MIN(version), 0) FROM schema_migrations",
            [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
        if version > CURRENT_SCHEMA_VERSION {
            return Err(StorageError::FutureSchema(version));
        }
        let tables: i64 = connection.query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE type='table' AND name IN
             ('schema_migrations','projects','workspaces','agent_profiles','sessions','workspace_layouts','archived_sessions')",
            [], |row| row.get(0),
        )?;
        if first != 1 || count != version || tables != 7 {
            return Err(StorageError::InvalidPersistentState(
                "incomplete schema or migration ledger",
            ));
        }
        Ok(version)
    }

    fn integrity_check(connection: &Connection) -> Result<(), StorageError> {
        let integrity: String =
            connection.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        if integrity == "ok" {
            Ok(())
        } else {
            Err(StorageError::BackupIntegrity(integrity))
        }
    }
}

#[derive(PartialEq, Eq)]
struct SchemaObject {
    kind: String,
    name: String,
    table: String,
    sql: Option<String>,
}

fn schema_objects(connection: &Connection) -> Result<Vec<SchemaObject>, StorageError> {
    let mut statement = connection.prepare(
        "SELECT type,name,tbl_name,sql FROM sqlite_schema
         WHERE name NOT GLOB 'sqlite_*' ORDER BY type,name,tbl_name",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(SchemaObject {
            kind: row.get(0)?,
            name: row.get(1)?,
            table: row.get(2)?,
            sql: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn check_layout_projects(
    connection: &Connection,
    layout: &LayoutSnapshot,
) -> Result<(), StorageError> {
    let mut statement = connection.prepare("SELECT EXISTS(SELECT 1 FROM projects WHERE id=?1)")?;
    for project_id in &layout.open_projects {
        let exists: bool = statement.query_row([project_id.to_string()], |row| row.get(0))?;
        if !exists {
            return Err(StorageError::InvalidPersistentState(
                "layout references missing project",
            ));
        }
    }
    Ok(())
}

fn decode_layout(payload: Option<&[u8]>) -> Result<LayoutSnapshot, StorageError> {
    LayoutSnapshot::decode(
        payload.ok_or(StorageError::InvalidLayout("layout size limit exceeded"))?,
    )
}

fn apply_migration(
    connection: &mut Connection,
    version: i64,
    ddl: &str,
) -> Result<(), StorageError> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    transaction.execute_batch(ddl)?;
    transaction.execute(
        "INSERT INTO schema_migrations(version, applied_at_unix_seconds) VALUES (?1, unixepoch())",
        [version],
    )?;
    transaction.commit()?;
    Ok(())
}

fn temporary_database_path(path: &Path) -> Result<tempfile::TempPath, StorageError> {
    if path.exists() {
        return Err(StorageError::BackupExists(path.to_owned()));
    }
    let parent = path
        .parent()
        .ok_or_else(|| StorageError::InvalidBackupPath(path.to_owned()))?;
    fs::create_dir_all(parent)?;
    Ok(tempfile::NamedTempFile::new_in(parent)?.into_temp_path())
}

struct EncodedSession {
    id: Uuid,
    project_id: Option<Uuid>,
    profile_id: Option<Uuid>,
    kind: SessionKind,
    provider: Option<String>,
    title: String,
    working_directory: Vec<u8>,
    created_at_unix_seconds: i64,
    ended_at_unix_seconds: Option<i64>,
    exit_code: Option<i64>,
    observed_process_status: ObservedProcessStatus,
}

impl TryFrom<SessionRecord> for EncodedSession {
    type Error = StorageError;
    fn try_from(value: SessionRecord) -> Result<Self, Self::Error> {
        Ok(Self {
            id: value.id,
            project_id: value.project_id,
            profile_id: value.profile_id,
            kind: value.kind,
            provider: value.provider,
            title: value.title,
            working_directory: encode_path(&value.working_directory),
            created_at_unix_seconds: value.created_at_unix_seconds,
            ended_at_unix_seconds: value.ended_at_unix_seconds,
            exit_code: value.exit_code,
            observed_process_status: value.observed_process_status.persisted(),
        })
    }
}

fn insert_session(
    transaction: &Transaction<'_>,
    workspace_id: Uuid,
    session: &EncodedSession,
) -> Result<(), StorageError> {
    transaction.execute(
        "INSERT INTO sessions(id,workspace_id,project_id,profile_id,kind,provider,title,working_directory,created_at_unix_seconds,
         ended_at_unix_seconds,exit_code,observed_process_status) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
        params![session.id.to_string(), workspace_id.to_string(), session.project_id.map(|id| id.to_string()),
            session.profile_id.map(|id| id.to_string()), session.kind.as_db(), session.provider, session.title,
            session.working_directory, session.created_at_unix_seconds, session.ended_at_unix_seconds,
            session.exit_code, session.observed_process_status.as_db()],
    )?;
    Ok(())
}

struct RawProject {
    id: String,
    name: String,
    display_path: Vec<u8>,
    directory_identity: Option<Vec<u8>>,
    created: i64,
    last_opened: Option<i64>,
    archived: Option<i64>,
}
impl TryFrom<RawProject> for ProjectRecord {
    type Error = StorageError;
    fn try_from(value: RawProject) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(value.id)?,
            name: value.name,
            display_path: decode_path(value.display_path)?,
            directory_identity: value.directory_identity,
            created_at_unix_seconds: value.created,
            last_opened_at_unix_seconds: value.last_opened,
            archived_at_unix_seconds: value.archived,
        })
    }
}
fn raw_project_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawProject> {
    Ok(RawProject {
        id: row.get(0)?,
        name: row.get(1)?,
        display_path: row.get(2)?,
        directory_identity: row.get(3)?,
        created: row.get(4)?,
        last_opened: row.get(5)?,
        archived: row.get(6)?,
    })
}

struct RawSession {
    id: String,
    project_id: Option<String>,
    profile_id: Option<String>,
    kind: String,
    provider: Option<String>,
    title: String,
    directory: Vec<u8>,
    created: i64,
    ended: Option<i64>,
    exit_code: Option<i64>,
    status: String,
}
impl TryFrom<RawSession> for SessionRecord {
    type Error = StorageError;
    fn try_from(value: RawSession) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(value.id)?,
            project_id: value.project_id.map(parse_uuid).transpose()?,
            profile_id: value.profile_id.map(parse_uuid).transpose()?,
            kind: SessionKind::from_db(&value.kind)?,
            provider: value.provider,
            title: value.title,
            working_directory: decode_path(value.directory)?,
            created_at_unix_seconds: value.created,
            ended_at_unix_seconds: value.ended,
            exit_code: value.exit_code,
            observed_process_status: ObservedProcessStatus::from_db(&value.status)?,
        })
    }
}
fn raw_session_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawSession> {
    Ok(RawSession {
        id: row.get(0)?,
        project_id: row.get(1)?,
        profile_id: row.get(2)?,
        kind: row.get(3)?,
        provider: row.get(4)?,
        title: row.get(5)?,
        directory: row.get(6)?,
        created: row.get(7)?,
        ended: row.get(8)?,
        exit_code: row.get(9)?,
        status: row.get(10)?,
    })
}

struct RawArchive {
    original_id: String,
    project_name: Option<String>,
    project_path: Option<Vec<u8>>,
    profile_name: Option<String>,
    kind: String,
    provider: Option<String>,
    title: String,
    directory: Vec<u8>,
    created: i64,
    ended: i64,
    exit_code: Option<i64>,
    archived: i64,
}
impl TryFrom<RawArchive> for ArchivedSessionRecord {
    type Error = StorageError;
    fn try_from(value: RawArchive) -> Result<Self, Self::Error> {
        Ok(Self {
            original_session_id: parse_uuid(value.original_id)?,
            project_name: value.project_name,
            project_path: value.project_path.map(decode_path).transpose()?,
            profile_name: value.profile_name,
            kind: SessionKind::from_db(&value.kind)?,
            provider: value.provider,
            title: value.title,
            working_directory: decode_path(value.directory)?,
            created_at_unix_seconds: value.created,
            ended_at_unix_seconds: value.ended,
            exit_code: value.exit_code,
            archived_at_unix_seconds: value.archived,
        })
    }
}
fn raw_archive_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<RawArchive> {
    Ok(RawArchive {
        original_id: row.get(0)?,
        project_name: row.get(1)?,
        project_path: row.get(2)?,
        profile_name: row.get(3)?,
        kind: row.get(4)?,
        provider: row.get(5)?,
        title: row.get(6)?,
        directory: row.get(7)?,
        created: row.get(8)?,
        ended: row.get(9)?,
        exit_code: row.get(10)?,
        archived: row.get(11)?,
    })
}

fn workspace_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<WorkspaceRecord> {
    Ok(WorkspaceRecord {
        id: parse_uuid_sql(row.get(0)?)?,
        selected_project_id: row
            .get::<_, Option<String>>(1)?
            .map(parse_uuid_sql)
            .transpose()?,
        name: row.get(2)?,
        updated_at_unix_seconds: row.get(3)?,
    })
}
fn agent_profile_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<AgentProfileRecord> {
    Ok(AgentProfileRecord {
        id: parse_uuid_sql(row.get(0)?)?,
        provider: row.get(1)?,
        display_name: row.get(2)?,
        created_at_unix_seconds: row.get(3)?,
        updated_at_unix_seconds: row.get(4)?,
    })
}
fn parse_uuid(value: String) -> Result<Uuid, StorageError> {
    Uuid::parse_str(&value).map_err(|_| StorageError::InvalidPersistentState("malformed UUID"))
}
fn parse_uuid_sql(value: String) -> rusqlite::Result<Uuid> {
    Uuid::parse_str(&value).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(error))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace() -> WorkspaceRecord {
        WorkspaceRecord {
            id: Uuid::new_v4(),
            selected_project_id: None,
            name: "Test workspace".into(),
            updated_at_unix_seconds: 1,
        }
    }

    #[test]
    fn a_fresh_database_migrates_with_fk_and_wal_enabled() {
        let root = tempfile::tempdir().unwrap();
        let database = StorageDatabase::open(&root.path().join("ryftcode.db")).unwrap();
        assert_eq!(
            database
                .connection
                .query_row("PRAGMA foreign_keys", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            1
        );
        assert_eq!(
            database
                .connection
                .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| row
                    .get::<_, i64>(
                    0
                ))
                .unwrap(),
            CURRENT_SCHEMA_VERSION
        );
        assert_eq!(
            database
                .connection
                .query_row("PRAGMA journal_mode", [], |row| row.get::<_, String>(0))
                .unwrap(),
            "wal"
        );
        assert_eq!(
            database
                .connection
                .query_row("PRAGMA busy_timeout", [], |row| row.get::<_, i64>(0))
                .unwrap(),
            BUSY_TIMEOUT_MILLISECONDS
        );
    }

    #[test]
    fn archive_restore_preserves_project_and_module_memory_history() {
        use crate::{MemoryDraft, MemoryKind, MemoryOrigin, MemoryScope};

        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("ryftcode.db");
        let project_id = Uuid::new_v4();
        let mut database = StorageDatabase::open(&path).unwrap();
        database
            .upsert_project(&ProjectRecord {
                id: project_id,
                name: "Project".into(),
                display_path: root.path().to_path_buf(),
                directory_identity: None,
                created_at_unix_seconds: 1,
                last_opened_at_unix_seconds: None,
                archived_at_unix_seconds: None,
            })
            .unwrap();
        let scopes = [
            MemoryScope::Project(project_id),
            MemoryScope::Module {
                project_id,
                module_key: "src".into(),
            },
        ];
        let mut records = Vec::new();
        for scope in scopes {
            let draft = MemoryDraft {
                scope: scope.clone(),
                key: "language".into(),
                text: "Unicode Álamo".into(),
                kind: MemoryKind::Preference,
                origin: MemoryOrigin::User,
            };
            let created = database.memory_create(draft.clone()).unwrap();
            let updated = database
                .memory_update(&scope, created.id, created.revision, draft)
                .unwrap();
            records.push((scope, updated));
        }
        assert!(database.archive_project(project_id, 2).unwrap());
        drop(database);
        let mut database = StorageDatabase::open(&path).unwrap();
        assert!(database.restore_project(project_id).unwrap());
        for (scope, expected) in &records {
            assert_eq!(
                database.memory_get(scope, expected.id).unwrap().unwrap(),
                *expected
            );
            let revisions: i64 = database
                .connection
                .query_row(
                    "SELECT COUNT(*) FROM memory_revisions WHERE memory_id=?1",
                    [expected.id.to_string()],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(revisions, 2);
        }
        assert!(database.remove_project(project_id).unwrap());
        for (scope, expected) in &records {
            assert!(database.memory_get(scope, expected.id).unwrap().is_none());
            let revisions: i64 = database
                .connection
                .query_row(
                    "SELECT COUNT(*) FROM memory_revisions WHERE memory_id=?1",
                    [expected.id.to_string()],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(revisions, 0);
        }
    }

    #[test]
    fn migration_from_v1_preserves_project_rows_and_adds_indexes() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("ryftcode.db");
        let id = Uuid::new_v4();
        {
            let mut connection = Connection::open(&path).unwrap();
            apply_migration(&mut connection, 1, MIGRATIONS[0].1).unwrap();
            let mut old = StorageDatabase { connection };
            old.upsert_project(&ProjectRecord {
                id,
                name: "Previous project".into(),
                display_path: root.path().to_path_buf(),
                directory_identity: None,
                created_at_unix_seconds: 1,
                last_opened_at_unix_seconds: None,
                archived_at_unix_seconds: None,
            })
            .unwrap();
        }
        let database = StorageDatabase::open(&path).unwrap();
        assert_eq!(database.list_projects().unwrap()[0].id, id);
        assert_eq!(
            StorageDatabase::schema_version(&database.connection).unwrap(),
            CURRENT_SCHEMA_VERSION
        );
        let has_index: bool = database.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='index' AND name='sessions_project_idx')",
            [], |row| row.get(0),
        ).unwrap();
        assert!(has_index);
    }

    #[test]
    fn migration_from_v2_preserves_projects_and_starts_with_empty_memory() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("ryftcode.db");
        let id = Uuid::new_v4();
        {
            let mut connection = Connection::open(&path).unwrap();
            for &(version, ddl) in &MIGRATIONS[..2] {
                apply_migration(&mut connection, version, ddl).unwrap();
            }
            let mut old = StorageDatabase { connection };
            old.upsert_project(&ProjectRecord {
                id,
                name: "Proyecto anterior".into(),
                display_path: root.path().to_path_buf(),
                directory_identity: None,
                created_at_unix_seconds: 1,
                last_opened_at_unix_seconds: None,
                archived_at_unix_seconds: None,
            })
            .unwrap();
        }
        let database = StorageDatabase::open(&path).unwrap();
        assert_eq!(database.list_projects().unwrap()[0].id, id);
        assert!(
            database
                .memory_list(&crate::MemoryScope::Personal, "")
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            StorageDatabase::schema_version(&database.connection).unwrap(),
            CURRENT_SCHEMA_VERSION
        );
    }

    #[test]
    fn failed_migration_rolls_back_its_ddl_and_version() {
        let mut connection = Connection::open_in_memory().unwrap();
        apply_migration(&mut connection, 1, MIGRATIONS[0].1).unwrap();
        let error = apply_migration(
            &mut connection,
            2,
            "CREATE TABLE rollback_probe (id INTEGER); CREATE TABLE projects (id INTEGER);",
        );
        assert!(error.is_err());
        let exists: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='rollback_probe')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(!exists);
        assert_eq!(StorageDatabase::schema_version(&connection).unwrap(), 1);
    }

    #[test]
    fn future_schema_is_rejected_before_writing_wal_or_migrating() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("ryftcode.db");
        {
            let mut connection = Connection::open(&path).unwrap();
            apply_migration(&mut connection, 1, MIGRATIONS[0].1).unwrap();
            connection.execute(
                "INSERT INTO schema_migrations(version, applied_at_unix_seconds) VALUES (?1, 1)",
                [CURRENT_SCHEMA_VERSION + 1],
            ).unwrap();
        }
        let original = fs::read(&path).unwrap();
        assert!(matches!(
            StorageDatabase::open(&path),
            Err(StorageError::FutureSchema(_))
        ));
        assert_eq!(fs::read(&path).unwrap(), original);
        assert!(!path.with_extension("db-wal").exists());
    }

    #[test]
    fn preflight_rejects_changed_schema_and_orphaned_rows_without_writing_database() {
        let root = tempfile::tempdir().unwrap();
        for (name, change, expected) in [
            (
                "changed-schema.db",
                "ALTER TABLE sessions ADD COLUMN unexpected_metadata TEXT;",
                "database schema differs from its migrations",
            ),
            (
                "orphaned-reference.db",
                "INSERT INTO workspaces(id,selected_project_id,name,updated_at_unix_seconds)
                 VALUES ('workspace','missing-project','Orphan fixture',1);",
                "database contains orphaned foreign keys",
            ),
        ] {
            let path = root.path().join(name);
            {
                let mut connection = Connection::open(&path).unwrap();
                for &(version, ddl) in MIGRATIONS {
                    apply_migration(&mut connection, version, ddl).unwrap();
                }
                connection
                    .pragma_update(None, "foreign_keys", "OFF")
                    .unwrap();
                connection.execute_batch(change).unwrap();
                StorageDatabase::integrity_check(&connection).unwrap();
            }
            let original = fs::read(&path).unwrap();
            for result in [
                StorageDatabase::open(&path).map(|_| ()),
                StorageDatabase::validate_backup(&path),
            ] {
                assert!(
                    matches!(result, Err(StorageError::InvalidPersistentState(reason)) if reason == expected)
                );
            }
            assert_eq!(fs::read(&path).unwrap(), original);
            assert!(!path.with_extension("db-wal").exists());
        }
    }

    #[test]
    fn workspace_save_uses_exact_compare_and_swap() {
        let root = tempfile::tempdir().unwrap();
        let mut database = StorageDatabase::open(&root.path().join("ryftcode.db")).unwrap();
        let first = workspace();
        assert_eq!(
            database
                .save_workspace(first.clone(), Vec::new(), LayoutSnapshot::default(), None)
                .unwrap(),
            0
        );
        assert!(matches!(
            database.save_workspace(first, Vec::new(), LayoutSnapshot::default(), None),
            Err(StorageError::StaleLayout)
        ));
    }

    #[test]
    fn archived_session_id_cannot_be_reinserted_by_a_stale_snapshot() {
        let root = tempfile::tempdir().unwrap();
        let mut database = StorageDatabase::open(&root.path().join("ryftcode.db")).unwrap();
        let workspace = workspace();
        let session_id = Uuid::new_v4();
        let session = SessionRecord {
            id: session_id,
            project_id: None,
            profile_id: None,
            kind: SessionKind::Shell,
            provider: None,
            title: "closed".into(),
            working_directory: root.path().to_path_buf(),
            created_at_unix_seconds: 1,
            ended_at_unix_seconds: Some(2),
            exit_code: Some(0),
            observed_process_status: ObservedProcessStatus::Exited,
        };
        database
            .save_workspace(
                workspace.clone(),
                vec![session.clone()],
                LayoutSnapshot::default(),
                None,
            )
            .unwrap();
        database.archive_session(session_id, 3).unwrap();
        assert_eq!(
            database.list_archived_sessions().unwrap()[0].original_session_id,
            session_id
        );
        assert!(matches!(
            database.save_workspace(
                workspace.clone(),
                vec![session.clone()],
                LayoutSnapshot::default(),
                Some(0)
            ),
            Err(StorageError::StaleLayout)
        ));
        assert!(matches!(
            database.save_workspace(workspace, vec![session], LayoutSnapshot::default(), Some(1)),
            Err(StorageError::InvalidPersistentState(
                "archived session cannot be reinserted"
            ))
        ));
    }

    #[test]
    fn reopen_returns_interrupted_session_metadata_and_rejects_corrupt_layout() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("ryftcode.db");
        let workspace = workspace();
        let session = SessionRecord {
            id: Uuid::new_v4(),
            project_id: None,
            profile_id: None,
            kind: SessionKind::Shell,
            provider: None,
            title: "shell".into(),
            working_directory: root.path().to_path_buf(),
            created_at_unix_seconds: 1,
            ended_at_unix_seconds: None,
            exit_code: None,
            observed_process_status: ObservedProcessStatus::Running,
        };
        let mut database = StorageDatabase::open(&path).unwrap();
        database
            .save_workspace(
                workspace.clone(),
                vec![session],
                LayoutSnapshot::default(),
                None,
            )
            .unwrap();
        drop(database);
        let database = StorageDatabase::open(&path).unwrap();
        let restored = database.load_workspace(workspace.id).unwrap().unwrap();
        assert_eq!(
            restored.sessions[0].observed_process_status,
            ObservedProcessStatus::Interrupted
        );
        database
            .connection
            .execute(
                "UPDATE workspace_layouts SET layout_json=?1 WHERE workspace_id=?2",
                params![b"{]".as_slice(), workspace.id.to_string()],
            )
            .unwrap();
        assert!(matches!(
            database.load_workspace(workspace.id),
            Err(StorageError::InvalidLayout(_))
        ));

        let orphaned = LayoutSnapshot {
            open_projects: vec![Uuid::new_v4()],
            ..LayoutSnapshot::default()
        }
        .encode()
        .unwrap();
        database
            .connection
            .execute(
                "UPDATE workspace_layouts SET layout_json=?1 WHERE workspace_id=?2",
                params![&orphaned, workspace.id.to_string()],
            )
            .unwrap();
        assert!(matches!(
            database.load_workspace(workspace.id),
            Err(StorageError::InvalidPersistentState(
                "layout references missing project"
            ))
        ));
        let stored: Vec<u8> = database
            .connection
            .query_row(
                "SELECT layout_json FROM workspace_layouts WHERE workspace_id=?1",
                [workspace.id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored, orphaned);
    }

    #[test]
    fn reopen_preserves_twenty_sessions_across_tabs_and_nested_splits() {
        use crate::{LayoutNode, LayoutTab, SplitAxis};

        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("ryftcode.db");
        let workspace = workspace();
        let mut layout = LayoutSnapshot::default();
        let mut sessions = Vec::new();
        let mut expected_order = Vec::new();
        let split = |axis, ratio, first, second| LayoutNode::Split {
            axis,
            ratio,
            first: Box::new(first),
            second: Box::new(second),
        };

        for tab in 0..5 {
            let mut leaf = |pane| {
                let id = Uuid::new_v4();
                let session = Uuid::new_v4();
                let label = format!("Session {tab}.{pane}");
                expected_order.push(session);
                sessions.push(SessionRecord {
                    id: session,
                    project_id: None,
                    profile_id: None,
                    kind: SessionKind::Shell,
                    provider: None,
                    title: label,
                    working_directory: root.path().to_path_buf(),
                    created_at_unix_seconds: 1,
                    ended_at_unix_seconds: None,
                    exit_code: None,
                    observed_process_status: ObservedProcessStatus::Running,
                });
                (id, LayoutNode::Leaf { id, session })
            };
            let (_, first) = leaf(0);
            let (active_pane, second) = leaf(1);
            let (_, third) = leaf(2);
            let (_, fourth) = leaf(3);
            layout.tabs.push(LayoutTab {
                id: Uuid::new_v4(),
                root: split(
                    SplitAxis::Right,
                    0.6,
                    split(SplitAxis::Down, 0.4, first, second),
                    split(SplitAxis::Down, 0.5, third, fourth),
                ),
                active_pane,
                maximized_pane: None,
            });
        }
        layout.active_tab = Some(layout.tabs[2].id);
        assert_eq!(layout.session_ids(), expected_order);
        let mut database = StorageDatabase::open(&path).unwrap();
        assert_eq!(
            database
                .save_workspace(workspace.clone(), sessions, layout.clone(), None)
                .unwrap(),
            0
        );
        drop(database);

        let database = StorageDatabase::open(&path).unwrap();
        let reopened = database.load_workspace(workspace.id).unwrap().unwrap();
        assert_eq!(reopened.layout, layout);
        assert_eq!(reopened.layout.session_ids(), expected_order);
        assert_eq!(reopened.sessions.len(), 20);
        assert!(reopened.sessions.iter().all(|session| {
            session.observed_process_status == ObservedProcessStatus::Interrupted
                && expected_order.contains(&session.id)
        }));
    }

    #[test]
    fn foreign_key_error_rolls_back_workspace_and_layout() {
        let root = tempfile::tempdir().unwrap();
        let mut database = StorageDatabase::open(&root.path().join("ryftcode.db")).unwrap();
        let workspace = workspace();
        let session = SessionRecord {
            id: Uuid::new_v4(),
            project_id: Some(Uuid::new_v4()),
            profile_id: None,
            kind: SessionKind::Shell,
            provider: None,
            title: "missing project".into(),
            working_directory: root.path().to_path_buf(),
            created_at_unix_seconds: 1,
            ended_at_unix_seconds: None,
            exit_code: None,
            observed_process_status: ObservedProcessStatus::Stopped,
        };
        assert!(
            database
                .save_workspace(
                    workspace.clone(),
                    vec![session],
                    LayoutSnapshot::default(),
                    None
                )
                .is_err()
        );
        assert!(database.load_workspace(workspace.id).unwrap().is_none());
    }

    #[test]
    fn storage_schema_excludes_credentials_and_launch_payloads() {
        let root = tempfile::tempdir().unwrap();
        let database = StorageDatabase::open(&root.path().join("ryftcode.db")).unwrap();
        let prohibited: i64 = database
            .connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_schema AS schema
             JOIN pragma_table_info(schema.name) AS field
             WHERE schema.type='table' AND (
                lower(field.name) IN ('pid','args','argv','arguments','environment','scrollback',
                'prompt','response','transcript','cookie','token','api_key','password')
             )",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(prohibited, 0);
    }
}
