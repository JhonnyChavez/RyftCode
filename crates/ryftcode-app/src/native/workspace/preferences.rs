use super::*;
use crate::native::pane::TerminalAppearance;

pub(super) fn parse_terminal_settings(
    fields: &[String; 3],
    jetbrains_available: bool,
) -> Result<TerminalSettings, &'static str> {
    let family = fields[0].trim();
    let font = if family.eq_ignore_ascii_case("Azeret Mono") {
        TerminalFont::AzeretMono
    } else if family.eq_ignore_ascii_case("JetBrains Mono") {
        if !jetbrains_available {
            return Err("JetBrains Mono is not installed. Choose Azeret Mono.");
        }
        TerminalFont::JetBrainsMono
    } else {
        return Err("Choose Azeret Mono or JetBrains Mono.");
    };
    let Ok(font_size @ 8..=32) = fields[1].trim().parse::<u8>() else {
        return Err("Enter a font size from 8 to 32.");
    };
    let Ok(scrollback_lines @ 0..=200_000) = fields[2].trim().parse::<u32>() else {
        return Err("Enter a scrollback limit from 0 to 200000 lines.");
    };
    Ok(TerminalSettings {
        font,
        font_size,
        scrollback_lines,
    })
}

impl Workspace {
    pub(super) fn toggle_desktop_notifications(&mut self, cx: &mut Context<Self>) {
        let Some(storage) = &self.storage else {
            self.issue = Some("Local settings are unavailable.".into());
            cx.notify();
            return;
        };
        if self.desktop_notifications_busy || self.closing.get() {
            return;
        }
        let repository = storage.settings();
        let enabled = !self.desktop_notifications;
        self.desktop_notifications_busy = true;
        self.issue = None;
        cx.notify();
        cx.spawn(async move |workspace, cx| {
            let result = repository.save_desktop_notifications(enabled).await;
            let _ = workspace.update(cx, |view, cx| {
                view.desktop_notifications_busy = false;
                match result {
                    Ok(()) => {
                        view.desktop_notifications = enabled;
                        if !enabled {
                            view.desktop_notices = None;
                        }
                        view.process_notice = Some(
                            if enabled {
                                "Desktop notifications enabled."
                            } else {
                                "Desktop notifications disabled."
                            }
                            .into(),
                        );
                    }
                    Err(error) => {
                        view.issue = Some(format!("Desktop notifications: {error}").into())
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn send_desktop_notice(&mut self, message: String) {
        if !self.desktop_notifications {
            return;
        }
        if self.desktop_notices.is_none()
            && let Some(hwnd) = self.notification_window
        {
            match notifications::DesktopNotices::start(hwnd) {
                Ok(worker) => self.desktop_notices = Some(worker),
                Err(error) => {
                    self.issue =
                        Some(format!("Desktop notification worker: {}", error.kind()).into())
                }
            }
        }
        if let Some(worker) = &self.desktop_notices {
            worker.send(message);
        }
    }

    pub(super) fn terminal_appearance(&self) -> TerminalAppearance {
        TerminalAppearance {
            family: match self.terminal_settings.font {
                TerminalFont::JetBrainsMono if self.jetbrains_available => "JetBrains Mono",
                _ => self.terminal_font,
            },
            font_size: self.terminal_settings.font_size,
        }
    }

    pub(super) fn save_terminal_settings(
        &mut self,
        settings: TerminalSettings,
        cx: &mut Context<Self>,
    ) {
        let Some(storage) = &self.storage else {
            self.issue = Some("Local settings are unavailable.".into());
            cx.notify();
            return;
        };
        if self.terminal_settings_busy || self.closing.get() {
            return;
        }
        let repository = storage.settings();
        self.terminal_settings_busy = true;
        cx.spawn(async move |workspace, cx| {
            let result = repository.save_terminal(settings.clone()).await;
            let _ = workspace.update(cx, |view, cx| {
                view.terminal_settings_busy = false;
                match result {
                    Ok(()) => {
                        view.terminal_settings = settings;
                        view.process_notice =
                            Some("Terminal settings saved for new sessions.".into());
                    }
                    Err(error) => view.issue = Some(format!("Terminal settings: {error}").into()),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_settings_validate_limits_and_font_availability() {
        let mut fields = ["Azeret Mono".into(), "8".into(), "0".into()];
        assert_eq!(
            parse_terminal_settings(&fields, false)
                .unwrap()
                .scrollback_lines,
            0
        );
        fields[0] = "JetBrains Mono".into();
        assert!(parse_terminal_settings(&fields, false).is_err());
        fields[1] = "32".into();
        fields[2] = "200000".into();
        assert_eq!(
            parse_terminal_settings(&fields, true).unwrap().font_size,
            32
        );
        fields[2] = "200001".into();
        assert!(parse_terminal_settings(&fields, true).is_err());
    }
}
