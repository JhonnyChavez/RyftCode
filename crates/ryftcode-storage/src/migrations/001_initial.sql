CREATE TABLE schema_migrations (
    version INTEGER PRIMARY KEY NOT NULL CHECK(version >= 1),
    applied_at_unix_seconds INTEGER NOT NULL CHECK(applied_at_unix_seconds >= 0)
);

CREATE TABLE projects (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 256),
    display_path BLOB NOT NULL CHECK(length(display_path) BETWEEN 1 AND 65535),
    directory_identity BLOB UNIQUE,
    created_at_unix_seconds INTEGER NOT NULL CHECK(created_at_unix_seconds >= 0),
    last_opened_at_unix_seconds INTEGER CHECK(last_opened_at_unix_seconds >= 0),
    archived_at_unix_seconds INTEGER CHECK(archived_at_unix_seconds >= 0)
);

CREATE TABLE workspaces (
    id TEXT PRIMARY KEY NOT NULL,
    selected_project_id TEXT REFERENCES projects(id) ON DELETE SET NULL,
    name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 256),
    updated_at_unix_seconds INTEGER NOT NULL CHECK(updated_at_unix_seconds >= 0)
);

-- Profiles are labels only in G2-01. Launch paths, argv, environment values and
-- credentials remain outside SQLite until their explicit, validated contract exists.
CREATE TABLE agent_profiles (
    id TEXT PRIMARY KEY NOT NULL,
    provider TEXT NOT NULL CHECK(length(provider) BETWEEN 1 AND 128),
    display_name TEXT NOT NULL CHECK(length(display_name) BETWEEN 1 AND 256),
    created_at_unix_seconds INTEGER NOT NULL CHECK(created_at_unix_seconds >= 0),
    updated_at_unix_seconds INTEGER NOT NULL CHECK(updated_at_unix_seconds >= 0),
    UNIQUE(provider, display_name)
);

CREATE TABLE sessions (
    id TEXT PRIMARY KEY NOT NULL,
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    project_id TEXT REFERENCES projects(id) ON DELETE SET NULL,
    profile_id TEXT REFERENCES agent_profiles(id) ON DELETE SET NULL,
    kind TEXT NOT NULL CHECK(kind IN ('shell', 'agent', 'custom')),
    provider TEXT CHECK(provider IS NULL OR length(provider) BETWEEN 1 AND 128),
    title TEXT NOT NULL CHECK(length(title) BETWEEN 1 AND 256),
    working_directory BLOB NOT NULL CHECK(length(working_directory) BETWEEN 1 AND 65535),
    created_at_unix_seconds INTEGER NOT NULL CHECK(created_at_unix_seconds >= 0),
    ended_at_unix_seconds INTEGER CHECK(ended_at_unix_seconds >= 0),
    exit_code INTEGER,
    observed_process_status TEXT NOT NULL CHECK(observed_process_status IN ('interrupted', 'exited', 'failed', 'stopped'))
);

CREATE TABLE workspace_layouts (
    workspace_id TEXT PRIMARY KEY NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    schema_version INTEGER NOT NULL CHECK(schema_version > 0),
    revision INTEGER NOT NULL CHECK(revision >= 0),
    layout_json BLOB NOT NULL CHECK(length(layout_json) BETWEEN 2 AND 131072),
    updated_at_unix_seconds INTEGER NOT NULL CHECK(updated_at_unix_seconds >= 0)
);

CREATE TABLE archived_sessions (
    original_session_id TEXT PRIMARY KEY NOT NULL,
    project_name TEXT,
    project_path BLOB,
    profile_name TEXT,
    kind TEXT NOT NULL CHECK(kind IN ('shell', 'agent', 'custom')),
    provider TEXT,
    title TEXT NOT NULL CHECK(length(title) BETWEEN 1 AND 256),
    working_directory BLOB NOT NULL CHECK(length(working_directory) BETWEEN 1 AND 65535),
    created_at_unix_seconds INTEGER NOT NULL CHECK(created_at_unix_seconds >= 0),
    ended_at_unix_seconds INTEGER NOT NULL CHECK(ended_at_unix_seconds >= 0),
    exit_code INTEGER,
    archived_at_unix_seconds INTEGER NOT NULL CHECK(archived_at_unix_seconds >= 0)
);

