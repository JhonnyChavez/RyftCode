//! Local, metadata-only persistence. The repositories share one non-UI writer.

#![cfg(windows)]

mod database;
mod layout;
mod memory;
mod paths;
mod settings;
mod worker;

pub use database::{
    AgentProfileRecord, ArchivedSessionRecord, ObservedProcessStatus, ProjectRecord, SessionKind,
    SessionRecord, WorkspaceRecord, WorkspaceSnapshot,
};
pub use layout::{
    ConversationMetadata, ConversationProvider, LAYOUT_VERSION, LayoutNode, LayoutRevision,
    LayoutSnapshot, LayoutTab, MAX_LAYOUT_BYTES, ReviewGroup, ReviewMetadata, ReviewView,
    SplitAxis,
};
pub use memory::{MemoryDraft, MemoryKind, MemoryOrigin, MemoryRecord, MemoryScope};
pub use paths::{PathError, StoragePaths};
pub use settings::{
    AppearanceSettings, GeneralSettings, PrivacySettings, Settings, SettingsError, TerminalFont,
    TerminalSettings, UiFont,
};
pub use uuid::Uuid as ProjectId;
pub use uuid::Uuid as PersistentId;
pub use worker::{
    BackupReport, MemoryRepository, ProjectRepository, SessionRepository, SettingsRepository,
    StorageRepository, WorkspaceRepository,
};

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("another instance owns writes for this storage root")]
    WriterBusy,
    #[error("the storage request queue is full; retry after pending writes finish")]
    QueueFull,
    #[error("the storage worker is closing or unavailable")]
    WorkerClosed,
    #[error("the storage worker exited before finishing shutdown")]
    WorkerStopped,
    #[error("foreign key enforcement is unavailable")]
    ForeignKeysDisabled,
    #[error("WAL is unavailable for this storage root")]
    WalUnavailable,
    #[error("SQLite did not apply the requested busy timeout")]
    BusyTimeoutUnavailable,
    #[error("database schema version {0} is newer than this application")]
    FutureSchema(i64),
    #[error("layout update conflicts with a newer revision")]
    StaleLayout,
    #[error("memory update conflicts with a newer revision")]
    StaleMemory,
    #[error("an active memory already uses this key in the selected scope")]
    DuplicateMemory,
    #[error("memory contains a detected credential or secret")]
    SensitiveMemory,
    #[error("invalid workspace layout: {0}")]
    InvalidLayout(&'static str),
    #[error("invalid persisted data: {0}")]
    InvalidPersistentState(&'static str),
    #[error("the session is not eligible for archival")]
    SessionNotArchivable,
    #[error("detach the session from its workspace layout before archiving")]
    SessionReferencedByLayout,
    #[error("a recovery or backup file already exists")]
    BackupExists(std::path::PathBuf),
    #[error("invalid backup location")]
    InvalidBackupPath(std::path::PathBuf),
    #[error("the SQLite backup failed integrity validation")]
    BackupIntegrity(String),
    #[error("storage I/O failed ({})", .0.kind())]
    Io(#[from] std::io::Error),
    #[error("the SQLite database is corrupt or has an invalid format")]
    CorruptDatabase(#[source] rusqlite::Error),
    #[error("SQLite storage operation failed")]
    Sqlite(#[source] rusqlite::Error),
    #[error("storage path operation failed")]
    Path(#[source] PathError),
    #[error("settings operation failed")]
    Settings(#[from] SettingsError),
    #[error("layout JSON operation failed")]
    Json(#[from] serde_json::Error),
}

impl From<PathError> for StorageError {
    fn from(error: PathError) -> Self {
        match error {
            PathError::WriterAlreadyActive { .. } => Self::WriterBusy,
            error => Self::Path(error),
        }
    }
}

impl From<rusqlite::Error> for StorageError {
    fn from(error: rusqlite::Error) -> Self {
        use rusqlite::ErrorCode::{DatabaseCorrupt, NotADatabase};
        if matches!(&error, rusqlite::Error::SqliteFailure(detail, _)
            if matches!(detail.code, DatabaseCorrupt | NotADatabase))
        {
            Self::CorruptDatabase(error)
        } else {
            Self::Sqlite(error)
        }
    }
}

pub(crate) fn utc_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|duration| i64::try_from(duration.as_secs()).ok())
        .unwrap_or(0)
}
