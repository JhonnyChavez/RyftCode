use super::*;
use ryftcode_storage::{AgentProfileRecord, PersistentId};

#[derive(Default)]
pub(super) struct Profiles {
    pub(super) records: Vec<AgentProfileRecord>,
    pub(super) busy: bool,
}

impl Workspace {
    pub(super) fn load_profiles(&mut self, cx: &mut Context<Self>) {
        self.update_profiles(None, cx);
    }

    pub(super) fn rename_profile(
        &mut self,
        id: PersistentId,
        name: String,
        cx: &mut Context<Self>,
    ) {
        let Some(mut profile) = self
            .profiles
            .records
            .iter()
            .find(|profile| profile.id == id)
            .cloned()
        else {
            return;
        };
        profile.display_name = name;
        profile.updated_at_unix_seconds = persistence::utc_seconds();
        self.update_profiles(Some(profile), cx);
    }

    pub(super) fn save_profile(&mut self, provider: usize, name: String, cx: &mut Context<Self>) {
        let Some(provider) = self
            .providers
            .as_ref()
            .and_then(|providers| providers.get(provider))
            .filter(|provider| provider.executable.is_some())
        else {
            return;
        };
        let now = persistence::utc_seconds();
        let existing = self
            .profiles
            .records
            .iter()
            .find(|profile| profile.provider == provider.name && profile.display_name == name);
        let profile = AgentProfileRecord {
            id: existing.map_or_else(PersistentId::new_v4, |profile| profile.id),
            provider: provider.name.into(),
            display_name: name,
            created_at_unix_seconds: existing
                .map_or(now, |profile| profile.created_at_unix_seconds),
            updated_at_unix_seconds: now,
        };
        self.update_profiles(Some(profile), cx);
    }

    fn update_profiles(&mut self, profile: Option<AgentProfileRecord>, cx: &mut Context<Self>) {
        if self.profiles.busy || self.closing.get() {
            return;
        }
        let Some(storage) = &self.storage else { return };
        let repository = storage.sessions();
        self.profiles.busy = true;
        cx.notify();
        cx.spawn(async move |workspace, cx| {
            let result = async {
                if let Some(profile) = profile {
                    repository.save_profile_label(profile).await?;
                }
                repository.profile_labels().await
            }
            .await;
            let _ = workspace.update(cx, |view, cx| {
                view.profiles.busy = false;
                match result {
                    Ok(profiles) => view.profiles.records = profiles,
                    Err(error) => view.issue = Some(format!("Launcher profiles: {error}").into()),
                }
                cx.notify();
            });
        })
        .detach();
    }
}
