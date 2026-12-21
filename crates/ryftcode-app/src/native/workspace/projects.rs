use super::*;
use ryftcode_storage::PersistentId;

struct CatalogLaunch {
    launch: Launch,
    provider: &'static str,
    agent: bool,
    profile: Option<PersistentId>,
    axis: Option<Axis>,
}

#[derive(Default)]
pub(super) struct Projects {
    pub(super) records: Vec<ProjectRecord>,
    pub(super) selected: Option<ProjectId>,
    pub(super) session_projects: BTreeMap<SessionId, ProjectId>,
    pub(super) query: String,
    pub(super) show_archived: bool,
    pub(super) show_sidebar: bool,
    pub(super) busy: bool,
}

impl Projects {
    pub(super) fn selected(&self) -> Option<&ProjectRecord> {
        self.records.iter().find(|project| {
            Some(project.id) == self.selected && project.archived_at_unix_seconds.is_none()
        })
    }

    pub(super) fn filtered(&self) -> impl Iterator<Item = &ProjectRecord> {
        self.records.iter().filter(|project| {
            project.archived_at_unix_seconds.is_some() == self.show_archived
                && (self.query.is_empty()
                    || project.name.to_lowercase().contains(&self.query)
                    || project
                        .display_path
                        .to_string_lossy()
                        .to_lowercase()
                        .contains(&self.query))
        })
    }
}

pub(super) enum ProjectChange {
    Register(PathBuf),
    Rename(ProjectId, String),
    Archive(ProjectId),
    Restore(ProjectId),
    Remove(ProjectId),
}

impl Workspace {
    pub(super) fn request_version_probe(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(provider) = self
            .providers
            .as_ref()
            .and_then(|providers| providers.get(index))
            .cloned()
        else {
            return;
        };
        let Some(path) = provider.executable.as_ref() else {
            return;
        };
        if provider.checking_version
            || self.providers_loading
            || self.provider_probes_disabled
            || self.closing.get()
        {
            return;
        }
        let message = format!(
            "RyftCode will run {} to read its version. The executable uses its own environment and may access the network.",
            path.display()
        );
        let answer = window.prompt(
            PromptLevel::Warning,
            "Check CLI version?",
            Some(&message),
            &["Check version", "Cancel"],
            cx,
        );
        let workspace = cx.weak_entity();
        let executor = cx.background_executor().clone();
        window
            .spawn(cx, async move |cx| {
                if answer.await != Ok(0) {
                    return;
                }
                let started = cx
                    .update(|_, app| {
                        workspace.update(app, |view, cx| {
                            if view.closing.get() || view.providers_loading || view.provider_probes_disabled {
                                return false;
                            }
                            let Some(current) = view
                                .providers
                                .as_mut()
                                .and_then(|providers| providers.get_mut(index))
                                .filter(|current| {
                                    current.executable == provider.executable
                                        && !current.checking_version
                                })
                            else {
                                return false;
                            };
                            current.checking_version = true;
                            view.providers_loading = true;
                            cx.notify();
                            true
                        })
                    })
                    .ok()
                    .and_then(Result::ok)
                    .unwrap_or(false);
                if !started {
                    return;
                }
                let probe_provider = provider.clone();
                let timer = executor.clone();
                let result = executor
                    .spawn(async move { providers::probe_version(&probe_provider, timer).await })
                    .await;
                let cleanup_pending = result.is_err();
                let _ = cx.update(|_, app| {
                    workspace.update(app, |view, cx| {
                        if let Some(current) = view
                            .providers
                            .as_mut()
                            .and_then(|providers| providers.get_mut(index))
                            .filter(|current| current.executable == provider.executable)
                        {
                            current.checking_version = false;
                            current.version = Some(result.ok().flatten().unwrap_or_else(|| "Unknown".into()));
                        }
                        view.providers_loading = false;
                        if cleanup_pending {
                            view.provider_probes_disabled = true;
                            view.issue = Some("Version probe termination was not confirmed. Restart RyftCode before probing again.".into());
                        }
                        cx.notify();
                    })
                });
            })
            .detach();
    }

    pub(super) fn refresh_providers(&mut self, cx: &mut Context<Self>) {
        if self.providers_loading || self.closing.get() {
            return;
        }
        self.providers_loading = true;
        Self::discover_providers(cx);
        cx.notify();
    }

    pub(super) fn discover_providers(cx: &mut Context<Self>) {
        let discovery = cx
            .background_executor()
            .spawn(async { providers::discover() });
        cx.spawn(async move |workspace, cx| {
            let providers = discovery.await;
            let _ = workspace.update(cx, |view, cx| {
                view.providers = Some(providers);
                if !view.home_kind_selected
                    && view.home_selection.picker.is_none()
                    && view.home_selection.provider.is_none()
                    && view.home_selection.axis.is_none()
                    && view.session_name.fields[0].is_empty()
                    && view.session_name.marked.is_empty()
                    && view.conversation_program().is_some()
                {
                    view.home_conversation = true;
                }
                view.providers_loading = false;
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn pick_project(&mut self, cx: &mut Context<Self>) {
        if self.storage.is_none() || self.projects.busy || self.archive.busy || self.closing.get() {
            return;
        }
        self.projects.busy = true;
        self.issue = None;
        cx.notify();
        let picker = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open a local project folder".into()),
        });
        cx.spawn(async move |workspace, cx| {
            let selection = picker.await;
            let _ = workspace.update(cx, |view, cx| {
                view.projects.busy = false;
                match selection {
                    Ok(Ok(Some(paths))) => {
                        if let Some(path) = paths.into_iter().next() {
                            view.change_project(ProjectChange::Register(path), cx);
                        }
                    }
                    Ok(Ok(None)) => {}
                    Ok(Err(_)) | Err(_) => {
                        view.issue = Some("The folder picker could not open.".into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn change_project(&mut self, change: ProjectChange, cx: &mut Context<Self>) {
        if self.projects.busy || self.archive.busy || self.closing.get() {
            return;
        }
        let Some(storage) = &self.storage else { return };
        let repository = storage.projects();
        let revision_source = (self.persistence.enabled
            && matches!(&change, ProjectChange::Remove(_)))
        .then(|| storage.workspaces());
        self.projects.busy = true;
        self.issue = None;
        cx.notify();
        cx.spawn(async move |workspace, cx| {
            let mut removed = None;
            let mut revision = None;
            let needs_revision = revision_source.is_some();
            let result = async {
                let selected = match change {
                    ProjectChange::Register(path) => Some(repository.register(path).await?),
                    ProjectChange::Rename(id, name) => {
                        repository.rename(id, name).await?;
                        None
                    }
                    ProjectChange::Archive(id) => {
                        repository.archive(id).await?;
                        None
                    }
                    ProjectChange::Restore(id) => {
                        repository.restore(id).await?;
                        None
                    }
                    ProjectChange::Remove(id) => {
                        if repository.remove(id).await? {
                            removed = Some(id);
                        }
                        None
                    }
                };
                if let Some(workspaces) = revision_source {
                    revision = Some(
                        workspaces
                            .load(persistence::LOCAL_WORKSPACE)
                            .await?
                            .map(|workspace| workspace.revision),
                    );
                }
                Ok::<_, ryftcode_storage::StorageError>((repository.list().await?, selected))
            }
            .await;
            let _ = workspace.update(cx, |view, cx| {
                view.projects.busy = false;
                if let Some(id) = removed {
                    view.projects.records.retain(|project| project.id != id);
                    view.projects.session_projects.retain(|_, project| *project != id);
                    if view.projects.selected == Some(id) {
                        view.projects.selected = None;
                    }
                }
                if let Some(revision) = revision {
                    view.persistence.revision = revision;
                }
                let unsafe_to_save = needs_revision && removed.is_some() && revision.is_none();
                if unsafe_to_save {
                    view.persistence.enabled = false;
                }
                match result {
                    Ok((records, registered)) => {
                        view.projects.records = records;
                        if let Some(project) = registered {
                            view.projects.show_sidebar = true;
                            view.archive.shown = false;
                            view.set_sidebar_visible(true);
                            view.projects.query.clear();
                            view.projects.show_archived =
                                project.archived_at_unix_seconds.is_some();
                            if view.projects.show_archived {
                                view.issue =
                                    Some("Restore the archived project to select it.".into());
                            } else {
                                view.projects.selected = Some(project.id);
                            }
                        }
                        if view.projects.selected().is_none() {
                            view.projects.selected = None;
                        }
                    }
                    Err(error) => {
                        let message = if unsafe_to_save {
                            format!("Project removed, but the workspace revision could not be reloaded: {error}. Restart before making layout changes you need to save.")
                        } else {
                            format!("Projects: {error}")
                        };
                        view.issue = Some(message.into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn confirm_remove_project(
        &mut self,
        id: ProjectId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let answer = window.prompt(
            PromptLevel::Warning,
            "Remove or archive this project?",
            Some("Archive hides the project and preserves its memories. Delete permanently removes the project and its project and module memories. Its folder, files and running terminals will be kept."),
            &["Archive project", "Delete project and memories", "Cancel"],
            cx,
        );
        cx.spawn(async move |workspace, cx| {
            let change = match answer.await {
                Ok(0) => Some(ProjectChange::Archive(id)),
                Ok(1) => Some(ProjectChange::Remove(id)),
                _ => None,
            };
            if let Some(change) = change {
                let _ = workspace.update(cx, |view, cx| view.change_project(change, cx));
            }
        })
        .detach();
    }

    pub(super) fn new_terminal(
        &mut self,
        axis: Option<Axis>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.new_named_terminal("PowerShell".into(), axis, window, cx)
    }

    pub(super) fn new_named_terminal(
        &mut self,
        name: String,
        axis: Option<Axis>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.launch_provider(
            Launch {
                name,
                program: None,
                args: vec!["-NoProfile".into()],
                cwd: None,
            },
            axis,
            window,
            cx,
        )
        .is_some()
    }

    pub(super) fn launch_discovered_at(
        &mut self,
        index: usize,
        profile: Option<PersistentId>,
        axis: Option<Axis>,
        session_name: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(provider) = self
            .providers
            .as_ref()
            .and_then(|providers| providers.get(index))
        else {
            return;
        };
        let Some(executable) = provider.executable.clone() else {
            return;
        };
        let name = provider.name;
        let default_title = if let Some(id) = profile {
            let Some(profile) = self
                .profiles
                .records
                .iter()
                .find(|entry| entry.id == id && entry.provider == name)
            else {
                return;
            };
            profile.display_name.clone()
        } else {
            name.into()
        };
        let title = session_name.unwrap_or(default_title);
        let directory = self
            .projects
            .selected()
            .map(|project| (project.id, project.display_path.clone()));
        let detail = format!(
            "Executable: {}\nDirectory: {}\nThe provider runs with your Windows account and its own settings. Continue only if you trust the executable and folder.",
            executable.display(),
            directory.as_ref().map_or_else(
                || "RyftCode working directory".to_owned(),
                |(_, path)| presentation_path(path),
            ),
        );
        let (program, args) = if executable
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("cmd"))
        {
            let Some((command, args)) = providers::batch_invocation(&executable, provider.args)
            else {
                self.issue =
                    Some("The batch launcher path contains unsupported characters.".into());
                cx.notify();
                return;
            };
            (command, args)
        } else {
            (
                executable,
                provider.args.iter().map(|&arg| arg.to_owned()).collect(),
            )
        };
        let launch = Launch {
            name: title,
            program: Some(program),
            args,
            cwd: None,
        };
        let selection = CatalogLaunch {
            launch,
            provider: name,
            agent: provider.is_agent,
            profile,
            axis,
        };
        if !provider.is_agent {
            self.launch_catalog(selection, window, cx);
            return;
        }
        let question = format!("Open {name} in a terminal?");
        let confirm = window.prompt(
            PromptLevel::Warning,
            &question,
            Some(&detail),
            &["Open terminal", "Cancel"],
            cx,
        );
        let workspace = cx.weak_entity();
        window
            .spawn(cx, async move |cx| {
                if confirm.await != Ok(0) {
                    return;
                }
                let _ = cx.update(|window, app| {
                    let _ = workspace.update(app, |view, cx| {
                        if view
                            .projects
                            .selected()
                            .map(|project| (project.id, &project.display_path))
                            == directory.as_ref().map(|(id, path)| (*id, path))
                        {
                            view.launch_catalog(selection, window, cx);
                        }
                    });
                });
            })
            .detach();
    }

    fn launch_provider(
        &mut self,
        mut launch: Launch,
        axis: Option<Axis>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<SessionId> {
        let selected = self
            .projects
            .selected()
            .map(|project| (project.id, project.display_path.clone()));
        launch.cwd = selected.as_ref().map(|(_, path)| path.clone());
        let session = self.launch(launch, axis, window, cx)?;
        if let Some((project, _)) = selected {
            self.projects.session_projects.insert(session, project);
        }
        Some(session)
    }

    fn launch_catalog(
        &mut self,
        selection: CatalogLaunch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(session) = self.launch_provider(selection.launch, selection.axis, window, cx)
        else {
            return;
        };
        if selection.agent
            && let Some(pane) = self.sessions.get(session)
        {
            pane.update(cx, |pane, cx| {
                pane.shell = false;
                cx.notify();
            });
        }
        if let Some(record) = self.persistence.records.get_mut(&session) {
            record.provider = Some(selection.provider.into());
            record.profile_id = selection.profile;
            if selection.agent {
                record.kind = ryftcode_storage::SessionKind::Agent;
            }
        }
    }
}
