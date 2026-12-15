CREATE TABLE memory_records (
    id TEXT PRIMARY KEY NOT NULL,
    scope TEXT NOT NULL CHECK(scope IN ('personal', 'project', 'module')),
    project_id TEXT REFERENCES projects(id) ON DELETE CASCADE,
    module_key TEXT,
    memory_key TEXT NOT NULL,
    normalized_key TEXT NOT NULL,
    content TEXT NOT NULL,
    kind TEXT NOT NULL CHECK(kind IN ('preference', 'decision', 'experience', 'workflow')),
    origin TEXT NOT NULL CHECK(origin = 'user'),
    active INTEGER NOT NULL CHECK(active IN (0, 1)),
    revision INTEGER NOT NULL CHECK(revision > 0),
    created_at_unix_seconds INTEGER NOT NULL CHECK(created_at_unix_seconds >= 0),
    updated_at_unix_seconds INTEGER NOT NULL CHECK(updated_at_unix_seconds >= 0),
    CHECK (
        (scope = 'personal' AND project_id IS NULL AND module_key IS NULL)
        OR (scope = 'project' AND project_id IS NOT NULL AND module_key IS NULL)
        OR (scope = 'module' AND project_id IS NOT NULL AND module_key IS NOT NULL)
    )
);

CREATE UNIQUE INDEX memory_active_key
ON memory_records(scope, coalesce(project_id, ''), coalesce(module_key, ''), normalized_key)
WHERE active = 1;

CREATE INDEX memory_scope_index ON memory_records(scope, project_id, module_key);

CREATE TABLE memory_revisions (
    memory_id TEXT NOT NULL REFERENCES memory_records(id) ON DELETE CASCADE,
    revision INTEGER NOT NULL CHECK(revision > 0),
    memory_key TEXT NOT NULL,
    content TEXT NOT NULL,
    kind TEXT NOT NULL CHECK(kind IN ('preference', 'decision', 'experience', 'workflow')),
    active INTEGER NOT NULL CHECK(active IN (0, 1)),
    updated_at_unix_seconds INTEGER NOT NULL CHECK(updated_at_unix_seconds >= 0),
    PRIMARY KEY(memory_id, revision)
);
