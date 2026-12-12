use gpui_component::switch::Switch;

use crate::updates;

use super::{
    appearance::{DARK_SYNTAX, LIGHT_SYNTAX},
    *,
};

#[derive(Default)]
pub(super) enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    Current,
    Available(String),
    Failed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    General,
    Appearance,
}

impl Section {
    fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Appearance => "Appearance",
        }
    }
}

struct SettingsView {
    client: Entity<ClientView>,
    focus: FocusHandle,
    section: Section,
}

impl ClientView {
    pub(super) fn check_updates(&mut self, cx: &mut Context<Self>) {
        if matches!(self.update_status, UpdateStatus::Checking) {
            return;
        }
        self.update_status = UpdateStatus::Checking;
        cx.notify();
        let task = cx
            .background_executor()
            .spawn(async { updates::latest_release() });
        cx.spawn(async move |view, cx| {
            let status = match task.await {
                Ok(Some(version)) => UpdateStatus::Available(version),
                Ok(None) => UpdateStatus::Current,
                Err(_) => UpdateStatus::Failed,
            };
            let _ = view.update(cx, |this, cx| {
                this.update_status = status;
                cx.notify();
            });
        })
        .detach();
    }

    pub(super) fn open_settings(&self, cx: &mut Context<Self>) {
        let client = cx.entity();
        cx.defer(move |cx| {
            if let Some(handle) = client.read(cx).settings_window
                && handle
                    .update(cx, |_, window, _| window.activate_window())
                    .is_ok()
            {
                return;
            }
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(size(px(800.), px(600.)), cx)),
                window_min_size: Some(size(px(600.), px(450.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Settings".into()),
                    ..TitleBar::title_bar_options()
                }),
                ..Default::default()
            };
            let owner = client.clone();
            match cx.open_window(options, move |window, cx| {
                let close_owner = owner.downgrade();
                window.on_window_should_close(cx, move |window, cx| {
                    close_owner
                        .update(cx, |client, cx| client.can_close(window, cx))
                        .unwrap_or(true)
                });
                let settings = cx.new(|cx| {
                    let focus = cx.focus_handle();
                    focus.focus(window);
                    cx.observe(&owner, |_, _, cx| cx.notify()).detach();
                    SettingsView {
                        client: owner,
                        focus,
                        section: Section::General,
                    }
                });
                cx.new(|cx| Root::new(settings, window, cx))
            }) {
                Ok(handle) => client.update(cx, |client, _| client.settings_window = Some(handle)),
                Err(error) => eprintln!("Could not open Settings: {error:#}"),
            }
        });
    }
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().colors;
        let section = self.section;
        let sidebar = column().w(px(208.)).flex_shrink_0().py_2().children(
            [
                (Section::General, IconName::Settings),
                (Section::Appearance, IconName::Palette),
            ]
            .into_iter()
            .map(|(item, icon)| {
                controls::navigation_row(item.label(), item == section, window, cx)
                    .h(px(36.))
                    .child(Icon::new(icon).size(px(14.)).flex_shrink_0())
                    .child(item.label())
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        if matches!(event, ClickEvent::Mouse(_)) {
                            this.focus.focus(window);
                        }
                        this.section = item;
                        cx.notify();
                    }))
            }),
        );
        let panel = match section {
            Section::General => self.general(cx),
            Section::Appearance => self.appearance(cx),
        };
        column()
            .id("settings-window")
            .track_focus(&self.focus)
            .size_full()
            .text_size(px(13.))
            .bg(theme.secondary)
            .on_action(|_: &OpenSettings, window, _| window.activate_window())
            .child(
                TitleBar::new().bg(theme.secondary).border_0().child(
                    row()
                        .size_full()
                        .justify_center()
                        .when(cfg!(target_os = "macos"), |title| title.pr(px(80.)))
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Settings"),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .gap_2()
                    .p_2()
                    .child(sidebar)
                    .child(
                        column()
                            .flex_1()
                            .overflow_hidden()
                            .rounded(px(10.))
                            .border_1()
                            .border_color(theme.border)
                            .bg(theme.popover)
                            .child(
                                div()
                                    .px_4()
                                    .py_3()
                                    .border_b_1()
                                    .border_color(theme.border)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(section.label()),
                            )
                            .child(
                                column()
                                    .id("settings-content")
                                    .flex_1()
                                    .overflow_y_scroll()
                                    .p_4()
                                    .child(panel),
                            ),
                    ),
            )
    }
}

impl SettingsView {
    fn general(&self, cx: &mut Context<Self>) -> AnyElement {
        let client = self.client.read(cx);
        let checked = client.workspace.settings.check_for_updates;
        let checking = matches!(client.update_status, UpdateStatus::Checking);
        let status = match &client.update_status {
            UpdateStatus::Idle => concat!("Installed version ", env!("CARGO_PKG_VERSION")).into(),
            UpdateStatus::Checking => "Checking for updates…".into(),
            UpdateStatus::Current => "Erynthis is up to date.".into(),
            UpdateStatus::Available(version) => format!("Version {version} is available."),
            UpdateStatus::Failed => "Could not check for updates.".into(),
        };
        column()
            .gap_6()
            .child(
                row()
                    .gap_3()
                    .justify_between()
                    .child(setting_label(
                        "Auto Update",
                        "Automatically check for updates on launch",
                        cx,
                    ))
                    .child(Switch::new("automatic-updates").checked(checked).on_click(
                        cx.listener(|this, value: &bool, _, cx| {
                            this.client.update(cx, |client, cx| {
                                client.workspace.settings.check_for_updates = *value;
                                client.changed(cx);
                            });
                        }),
                    )),
            )
            .child(
                row()
                    .gap_3()
                    .justify_between()
                    .child(setting_label("Version", status, cx))
                    .child(
                        row()
                            .gap_2()
                            .child(
                                text_button("check-updates")
                                    .label("Check now")
                                    .when(checking, |b| {
                                        b.disabled(true)
                                            .cursor_default()
                                            .text_color(cx.theme().muted_foreground)
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.client
                                            .update(cx, |client, cx| client.check_updates(cx))
                                    })),
                            )
                            .child(
                                text_button("releases")
                                    .label("View releases")
                                    .icon(IconName::ExternalLink)
                                    .on_click(|_, _, cx| cx.open_url(updates::RELEASES)),
                            ),
                    ),
            )
            .into_any_element()
    }

    fn appearance(&self, cx: &App) -> AnyElement {
        let client = self.client.clone();
        let settings = &client.read(cx).workspace.settings;
        let set_mode = client.clone();
        let mut panel = column().gap_6().child(
            row()
                .gap_3()
                .justify_between()
                .child(setting_label("Mode", "Select the application theme", cx))
                .child(div().w(px(144.)).child(dropdown(
                    "appearance",
                    settings.theme,
                    &[
                        (Appearance::Light, "Light"),
                        (Appearance::Dark, "Dark"),
                        (Appearance::System, "System"),
                    ],
                    move |theme, window, cx| {
                        set_mode.update(cx, |client, cx| {
                            client.workspace.settings.theme = theme;
                            apply_appearance(&client.workspace.settings, window, cx);
                            client.changed(cx);
                        });
                    },
                ))),
        );
        for (dark, label, description, saved, options) in [
            (
                false,
                "Light Theme",
                "Syntax highlighting for light mode",
                &settings.light_theme,
                LIGHT_SYNTAX,
            ),
            (
                true,
                "Dark Theme",
                "Syntax highlighting for dark mode",
                &settings.dark_theme,
                DARK_SYNTAX,
            ),
        ] {
            let selected = options
                .iter()
                .find(|(id, _)| id == saved)
                .unwrap_or(&options[0])
                .0;
            let client = client.clone();
            panel = panel.child(
                row()
                    .gap_3()
                    .justify_between()
                    .child(setting_label(label, description, cx))
                    .child(div().w(px(144.)).child(dropdown(
                        label,
                        selected,
                        options,
                        move |palette, window, cx| {
                            client.update(cx, |client, cx| {
                                let selection = if dark {
                                    &mut client.workspace.settings.dark_theme
                                } else {
                                    &mut client.workspace.settings.light_theme
                                };
                                *selection = palette.into();
                                apply_appearance(&client.workspace.settings, window, cx);
                                client.changed(cx);
                            });
                        },
                    ))),
            );
        }
        let owner = client.clone();
        panel
            .child(
                row()
                    .gap_3()
                    .justify_between()
                    .child(setting_label(
                        "Reduce motion",
                        "Show dialogs and button states instantly",
                        cx,
                    ))
                    .child(
                        Switch::new("reduce-motion")
                            .checked(settings.reduce_motion)
                            .on_click(move |value, _, cx| {
                                owner.update(cx, |client, cx| {
                                    client.workspace.settings.reduce_motion = *value;
                                    client.changed(cx);
                                })
                            }),
                    ),
            )
            .into_any_element()
    }
}

fn setting_label(title: &'static str, message: impl Into<SharedString>, cx: &App) -> Div {
    column()
        .gap_1()
        .child(div().text_xs().font_weight(FontWeight::MEDIUM).child(title))
        .child(
            div()
                .text_xs()
                .text_color(cx.theme().muted_foreground)
                .child(message.into()),
        )
}
