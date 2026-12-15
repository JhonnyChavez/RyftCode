CREATE INDEX sessions_workspace_idx ON sessions(workspace_id, created_at_unix_seconds);
CREATE INDEX sessions_project_idx ON sessions(project_id, created_at_unix_seconds);
CREATE INDEX archived_sessions_archived_idx ON archived_sessions(archived_at_unix_seconds DESC);
CREATE INDEX projects_last_opened_idx ON projects(last_opened_at_unix_seconds DESC);
