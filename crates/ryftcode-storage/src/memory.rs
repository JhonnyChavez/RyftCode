use std::fmt;

use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};
use uuid::Uuid;

use crate::{StorageError, database::StorageDatabase, utc_now};

const MAX_RECORDS: i64 = 1000;
const MAX_REVISIONS: i64 = 100;

#[derive(Clone, PartialEq, Eq)]
pub enum MemoryScope {
    Personal,
    Project(Uuid),
    Module {
        project_id: Uuid,
        module_key: String,
    },
}

impl fmt::Debug for MemoryScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Personal => f.write_str("Personal"),
            Self::Project(id) => f.debug_tuple("Project").field(id).finish(),
            Self::Module { project_id, .. } => f
                .debug_struct("Module")
                .field("project_id", project_id)
                .field("module_key", &"[redacted]")
                .finish(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryKind {
    Preference,
    Decision,
    Experience,
    Workflow,
}

impl MemoryKind {
    fn as_db(self) -> &'static str {
        match self {
            Self::Preference => "preference",
            Self::Decision => "decision",
            Self::Experience => "experience",
            Self::Workflow => "workflow",
        }
    }
    fn from_db(value: &str) -> Result<Self, StorageError> {
        match value {
            "preference" => Ok(Self::Preference),
            "decision" => Ok(Self::Decision),
            "experience" => Ok(Self::Experience),
            "workflow" => Ok(Self::Workflow),
            _ => Err(StorageError::InvalidPersistentState("unknown memory kind")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryOrigin {
    User,
}

#[derive(Clone, PartialEq, Eq)]
pub struct MemoryDraft {
    pub scope: MemoryScope,
    pub key: String,
    pub text: String,
    pub kind: MemoryKind,
    pub origin: MemoryOrigin,
}

// User-entered memory and keys must not be exposed by diagnostics.
impl fmt::Debug for MemoryDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MemoryDraft")
            .field("scope", &"[redacted]")
            .field("key", &"[redacted]")
            .field("text", &"[redacted]")
            .field("kind", &self.kind)
            .field("origin", &self.origin)
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct MemoryRecord {
    pub id: Uuid,
    pub scope: MemoryScope,
    pub key: String,
    pub text: String,
    pub kind: MemoryKind,
    pub origin: MemoryOrigin,
    pub active: bool,
    pub revision: u64,
    pub created_at_unix_seconds: i64,
    pub updated_at_unix_seconds: i64,
}

impl fmt::Debug for MemoryRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MemoryRecord")
            .field("id", &self.id)
            .field("scope", &"[redacted]")
            .field("key", &"[redacted]")
            .field("text", &"[redacted]")
            .field("kind", &self.kind)
            .field("origin", &self.origin)
            .field("active", &self.active)
            .field("revision", &self.revision)
            .finish()
    }
}

impl MemoryScope {
    fn fields(&self) -> Result<(&'static str, Option<String>, Option<&str>), StorageError> {
        Ok(match self {
            Self::Personal => ("personal", None, None),
            Self::Project(project_id) => ("project", Some(project_id.to_string()), None),
            Self::Module {
                project_id,
                module_key,
            } => {
                // Module keys are portable relative identifiers. No path resolution or
                // filesystem access is implied by storing one.
                if module_key.is_empty()
                    || module_key.len() > 1024
                    || module_key.contains(['\\', ':', '\0'])
                    || module_key
                        .split('/')
                        .any(|part| part.is_empty() || part == "." || part == "..")
                    || module_key.chars().any(char::is_control)
                {
                    return Err(StorageError::InvalidPersistentState(
                        "invalid memory module key",
                    ));
                }
                ("module", Some(project_id.to_string()), Some(module_key))
            }
        })
    }
}

fn validate(draft: &MemoryDraft) -> Result<String, StorageError> {
    draft.scope.fields()?;
    let key = draft.key.trim();
    let text = draft.text.trim();
    if key.is_empty()
        || key.len() > 256
        || text.is_empty()
        || text.len() > 4096
        || key.chars().any(char::is_control)
        || text
            .chars()
            .any(|ch| ch.is_control() && ch != '\n' && ch != '\t')
    {
        return Err(StorageError::InvalidPersistentState(
            "invalid memory key or text",
        ));
    }
    let module = match &draft.scope {
        MemoryScope::Module { module_key, .. } => module_key.as_str(),
        _ => "",
    };
    let combined = format!(
        "{}\n{}\n{}",
        key.to_lowercase(),
        text.to_lowercase(),
        module.to_lowercase()
    );
    // Best-effort obvious markers, not a guarantee that arbitrary secrets are detected.
    if [
        "-----begin private key-----",
        "-----begin rsa private key-----",
        "sk-proj-",
        "sk-ant-",
        "bearer ",
        "api_key=",
        "api_key:",
        "password=",
        "password:",
        "secret_key=",
    ]
    .iter()
    .any(|marker| combined.contains(marker))
    {
        return Err(StorageError::SensitiveMemory);
    }
    Ok(key.to_lowercase())
}

fn map_constraint(error: rusqlite::Error) -> StorageError {
    if matches!(&error, rusqlite::Error::SqliteFailure(detail, _)
        if detail.extended_code.get() == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE)
    {
        StorageError::DuplicateMemory
    } else {
        error.into()
    }
}

fn record_revision(transaction: &Transaction<'_>, id: Uuid) -> Result<(), StorageError> {
    transaction.execute(
        "INSERT INTO memory_revisions(memory_id,revision,memory_key,content,kind,active,updated_at_unix_seconds)
         SELECT id,revision,memory_key,content,kind,active,updated_at_unix_seconds FROM memory_records WHERE id=?1",
        [id.to_string()],
    )?;
    transaction.execute(
        "DELETE FROM memory_revisions WHERE memory_id=?1 AND revision <=
         (SELECT revision FROM memory_records WHERE id=?1) - ?2",
        params![id.to_string(), MAX_REVISIONS],
    )?;
    Ok(())
}

struct RawMemory {
    id: String,
    scope: String,
    project: Option<String>,
    module: Option<String>,
    key: String,
    text: String,
    kind: String,
    active: bool,
    revision: i64,
    created: i64,
    updated: i64,
}

impl RawMemory {
    fn from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            scope: row.get(1)?,
            project: row.get(2)?,
            module: row.get(3)?,
            key: row.get(4)?,
            text: row.get(5)?,
            kind: row.get(6)?,
            active: row.get(7)?,
            revision: row.get(8)?,
            created: row.get(9)?,
            updated: row.get(10)?,
        })
    }
    fn decode(self) -> Result<MemoryRecord, StorageError> {
        let invalid = || StorageError::InvalidPersistentState("invalid stored memory");
        let scope = match (self.scope.as_str(), self.project, self.module) {
            ("personal", None, None) => MemoryScope::Personal,
            ("project", Some(project), None) => {
                MemoryScope::Project(Uuid::parse_str(&project).map_err(|_| invalid())?)
            }
            ("module", Some(project), Some(module_key)) => MemoryScope::Module {
                project_id: Uuid::parse_str(&project).map_err(|_| invalid())?,
                module_key,
            },
            _ => return Err(invalid()),
        };
        scope.fields()?;
        Ok(MemoryRecord {
            id: Uuid::parse_str(&self.id).map_err(|_| invalid())?,
            scope,
            key: self.key,
            text: self.text,
            kind: MemoryKind::from_db(&self.kind)?,
            origin: MemoryOrigin::User,
            active: self.active,
            revision: u64::try_from(self.revision).map_err(|_| invalid())?,
            created_at_unix_seconds: self.created,
            updated_at_unix_seconds: self.updated,
        })
    }
}

const FIELDS: &str = "id,scope,project_id,module_key,memory_key,content,kind,active,revision,created_at_unix_seconds,updated_at_unix_seconds";
const EXACT_SCOPE: &str = "scope=?1 AND project_id IS ?2 AND module_key IS ?3";

impl StorageDatabase {
    pub(crate) fn memory_create(
        &mut self,
        draft: MemoryDraft,
    ) -> Result<MemoryRecord, StorageError> {
        let normalized = validate(&draft)?;
        let (scope, project, module) = draft.scope.fields()?;
        let id = Uuid::new_v4();
        let now = utc_now();
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let count: i64 =
            transaction.query_row("SELECT COUNT(*) FROM memory_records", [], |row| row.get(0))?;
        if count >= MAX_RECORDS {
            return Err(StorageError::InvalidPersistentState(
                "memory record limit reached",
            ));
        }
        transaction.execute(
            "INSERT INTO memory_records(id,scope,project_id,module_key,memory_key,normalized_key,content,kind,origin,active,revision,created_at_unix_seconds,updated_at_unix_seconds)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,'user',1,1,?9,?9)",
            params![id.to_string(), scope, project, module, draft.key.trim(), normalized, draft.text.trim(), draft.kind.as_db(), now],
        ).map_err(map_constraint)?;
        record_revision(&transaction, id)?;
        transaction.commit()?;
        self.memory_get(&draft.scope, id)?
            .ok_or(StorageError::InvalidPersistentState(
                "memory creation failed",
            ))
    }

    pub(crate) fn memory_get(
        &self,
        scope: &MemoryScope,
        id: Uuid,
    ) -> Result<Option<MemoryRecord>, StorageError> {
        let (kind, project, module) = scope.fields()?;
        let sql = format!("SELECT {FIELDS} FROM memory_records WHERE {EXACT_SCOPE} AND id=?4");
        self.connection
            .query_row(
                &sql,
                params![kind, project, module, id.to_string()],
                RawMemory::from_row,
            )
            .optional()?
            .map(RawMemory::decode)
            .transpose()
    }

    pub(crate) fn memory_list(
        &self,
        scope: &MemoryScope,
        query: &str,
    ) -> Result<Vec<MemoryRecord>, StorageError> {
        let (kind, project, module) = scope.fields()?;
        if query.len() > 256 || query.chars().any(char::is_control) {
            return Err(StorageError::InvalidPersistentState(
                "invalid memory search",
            ));
        }
        let sql = format!(
            "SELECT {FIELDS} FROM memory_records WHERE {EXACT_SCOPE} ORDER BY updated_at_unix_seconds DESC,id LIMIT 1000"
        );
        let mut statement = self.connection.prepare(&sql)?;
        let records = statement
            .query_map(params![kind, project, module], RawMemory::from_row)?
            .map(|record| {
                record
                    .map_err(StorageError::from)
                    .and_then(RawMemory::decode)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let needle = query.trim().to_lowercase();
        Ok(records
            .into_iter()
            .filter(|record| {
                needle.is_empty()
                    || record.key.to_lowercase().contains(&needle)
                    || record.text.to_lowercase().contains(&needle)
            })
            .collect())
    }

    pub(crate) fn memory_update(
        &mut self,
        scope: &MemoryScope,
        id: Uuid,
        expected: u64,
        draft: MemoryDraft,
    ) -> Result<MemoryRecord, StorageError> {
        if &draft.scope != scope {
            return Err(StorageError::InvalidPersistentState(
                "memory scope cannot be changed",
            ));
        }
        let normalized = validate(&draft)?;
        let expected = i64::try_from(expected).map_err(|_| StorageError::StaleMemory)?;
        let (kind, project, module) = scope.fields()?;
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let sql = format!(
            "UPDATE memory_records SET memory_key=?5,normalized_key=?6,content=?7,kind=?8,revision=revision+1,updated_at_unix_seconds=?9 WHERE {EXACT_SCOPE} AND id=?4 AND revision=?10"
        );
        let count = transaction
            .execute(
                &sql,
                params![
                    kind,
                    project,
                    module,
                    id.to_string(),
                    draft.key.trim(),
                    normalized,
                    draft.text.trim(),
                    draft.kind.as_db(),
                    utc_now(),
                    expected
                ],
            )
            .map_err(map_constraint)?;
        if count != 1 {
            return Err(StorageError::StaleMemory);
        }
        record_revision(&transaction, id)?;
        transaction.commit()?;
        self.memory_get(scope, id)?.ok_or(StorageError::StaleMemory)
    }

    pub(crate) fn memory_set_active(
        &mut self,
        scope: &MemoryScope,
        id: Uuid,
        expected: u64,
        active: bool,
    ) -> Result<MemoryRecord, StorageError> {
        let expected = i64::try_from(expected).map_err(|_| StorageError::StaleMemory)?;
        let (kind, project, module) = scope.fields()?;
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let sql = format!(
            "UPDATE memory_records SET active=?5,revision=revision+1,updated_at_unix_seconds=?6 WHERE {EXACT_SCOPE} AND id=?4 AND revision=?7"
        );
        if transaction
            .execute(
                &sql,
                params![
                    kind,
                    project,
                    module,
                    id.to_string(),
                    active,
                    utc_now(),
                    expected
                ],
            )
            .map_err(map_constraint)?
            != 1
        {
            return Err(StorageError::StaleMemory);
        }
        record_revision(&transaction, id)?;
        transaction.commit()?;
        self.memory_get(scope, id)?.ok_or(StorageError::StaleMemory)
    }

    pub(crate) fn memory_delete(
        &mut self,
        scope: &MemoryScope,
        id: Uuid,
        expected: u64,
    ) -> Result<(), StorageError> {
        let expected = i64::try_from(expected).map_err(|_| StorageError::StaleMemory)?;
        let (kind, project, module) = scope.fields()?;
        let sql =
            format!("DELETE FROM memory_records WHERE {EXACT_SCOPE} AND id=?4 AND revision=?5");
        if self.connection.execute(
            &sql,
            params![kind, project, module, id.to_string(), expected],
        )? != 1
        {
            return Err(StorageError::StaleMemory);
        }
        Ok(())
    }
}
