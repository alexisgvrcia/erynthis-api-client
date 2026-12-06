use gpui_component::{
    dialog::DialogButtonProps,
    input::{Input, InputEvent},
    switch::Switch,
};

use super::{
    appearance::{DARK_SYNTAX, LIGHT_SYNTAX},
    fields::Rows,
    *,
};
use crate::workspace::{Environment, Folder, id};

pub(super) enum Edit {
    Folder(Option<String>),
    Request(String),
    Method(String),
    Timeout(String),
    Environment(Option<String>),
}

impl ClientView {
    pub(super) fn edit(&mut self, edit: Edit, window: &mut Window, cx: &mut Context<Self>) {
        let (title, label, value) = match &edit {
            Edit::Folder(id) => (
                if id.is_some() {
                    "Rename folder"
                } else {
                    "New folder"
                },
                "Folder name",
                id.as_ref()
                    .and_then(|id| self.workspace.folders.iter().find(|item| item.id == *id))
                    .map(|item| item.name.clone())
                    .unwrap_or_default(),
            ),
            Edit::Request(id) => (
                "Rename request",
                "Request name",
                self.workspace
                    .request_mut(id)
                    .map(|item| item.name.clone())
                    .unwrap_or_default(),
            ),
            Edit::Method(id) => (
                "Custom method",
                "e.g. PROPFIND",
                self.workspace
                    .request_mut(id)
                    .map(|item| item.request.method.clone())
                    .unwrap_or_default(),
            ),
            Edit::Timeout(id) => (
                "Request timeout",
                "Milliseconds",
                self.workspace
                    .request_mut(id)
                    .map(|item| item.request.timeout.to_string())
                    .unwrap_or_default(),
            ),
            Edit::Environment(id) => (
                if id.is_some() {
                    "Rename environment"
                } else {
                    "New environment"
                },
                "Environment name",
                id.as_deref()
                    .and_then(|id| self.workspace.environment(id))
                    .map(|item| item.name.clone())
                    .unwrap_or_default(),
            ),
        };
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(label)
                .default_value(value)
        });
        let error = cx.new(|_| None::<String>);
        let view = cx.weak_entity();
        let commit = Rc::new({
            let error = error.clone();
            move |value: &str, window: &mut Window, cx: &mut App| {
                let result = view.update(cx, |this, cx| {
                    this.apply_edit(&edit, value.trim())?;
                    this.changed(cx);
                    Ok::<_, anyhow::Error>(())
                });
                match result {
                    Ok(Err(cause)) => {
                        error.update(cx, |message, _| *message = Some(cause.to_string()));
                        window.refresh();
                        false
                    }
                    _ => true,
                }
            }
        });
        window
            .subscribe(&input, cx, {
                let commit = commit.clone();
                move |input, event: &InputEvent, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. })
                        && commit(input.read(cx).value().as_ref(), window, cx)
                    {
                        window.close_dialog(cx);
                    }
                }
            })
            .detach();
        window.open_dialog(cx, {
            let input = input.clone();
            move |dialog, _, cx| {
                dialog
                    .title(title)
                    .w(px(380.))
                    .overlay_closable(false)
                    .confirm()
                    .child(
                        column()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(label),
                            )
                            .child(Input::new(&input))
                            .children(error.read(cx).clone().map(|message| {
                                div().text_xs().text_color(cx.theme().danger).child(message)
                            })),
                    )
                    .on_ok({
                        let (input, commit) = (input.clone(), commit.clone());
                        move |_, window, cx| commit(input.read(cx).value().as_ref(), window, cx)
                    })
            }
        });
        input.focus_handle(cx).focus(window);
    }

    fn apply_edit(&mut self, edit: &Edit, value: &str) -> anyhow::Result<()> {
        anyhow::ensure!(!value.is_empty(), "Enter a value to continue.");
        match edit {
            Edit::Method(id) => {
                crate::http::parse_method(value)?;
                if let Some(item) = self.workspace.request_mut(id) {
                    item.request.method = value.into();
                }
            }
            Edit::Timeout(id) => {
                let timeout = value
                    .parse::<u64>()
                    .ok()
                    .filter(|timeout| (1..=86_400_000).contains(timeout))
                    .ok_or_else(|| {
                        anyhow::anyhow!("Enter between 1 and 86,400,000 milliseconds.")
                    })?;
                if let Some(item) = self.workspace.request_mut(id) {
                    item.request.timeout = timeout;
                }
            }
            Edit::Request(id) => {
                if let Some(item) = self.workspace.request_mut(id) {
                    item.name = value.into();
                }
            }
            Edit::Folder(id_to_edit) => {
                anyhow::ensure!(
                    !self.workspace.folders.iter().any(|folder| {
                        Some(&folder.id) != id_to_edit.as_ref()
                            && folder.name.to_lowercase() == value.to_lowercase()
                    }),
                    "A folder with that name already exists."
                );
                match id_to_edit {
                    Some(id) => {
                        if let Some(folder) = self
                            .workspace
                            .folders
                            .iter_mut()
                            .find(|item| item.id == *id)
                        {
                            folder.name = value.into();
                        }
                    }
                    None => self.workspace.folders.push(Folder {
                        id: id(),
                        name: value.into(),
                        expanded: true,
                        requests: Vec::new(),
                    }),
                }
            }
            Edit::Environment(id_to_edit) => {
                anyhow::ensure!(
                    !self.workspace.environments.iter().any(|env| {
                        Some(&env.id) != id_to_edit.as_ref()
                            && env.name.to_lowercase() == value.to_lowercase()
                    }),
                    "An environment with that name already exists."
                );
                match id_to_edit {
                    Some(id) => {
                        if let Some(env) = self.workspace.environment_mut(id) {
                            env.name = value.into();
                        }
                    }
                    None => {
                        let id = id();
                        self.workspace.environments.push(Environment {
                            id: id.clone(),
                            name: value.into(),
                            variables: Vec::new(),
                        });
                        self.workspace.active_environment_id = Some(id.clone());
                        self.edited_environment = Some(id);
                        self.inputs.clear();
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn confirm(
        &self,
        title: &'static str,
        message: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
        action: impl Fn(&mut Self) + 'static,
    ) {
        use gpui_component::button::ButtonVariant;

        let view = cx.weak_entity();
        let action = Rc::new(action);
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .title(title)
                .w(px(410.))
                .child(message)
                .confirm()
                .button_props(
                    DialogButtonProps::default()
                        .ok_text("Delete")
                        .ok_variant(ButtonVariant::Danger),
                )
                .on_ok({
                    let (view, action) = (view.clone(), action.clone());
                    move |_, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            action(this);
                            this.changed(cx);
                        });
                        true
                    }
                })
        });
    }

    pub(super) fn environments(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = cx.theme().colors;
        let selected = self.edited_environment.clone();
        let environment = selected
            .as_deref()
            .and_then(|id| self.workspace.environment(id));
        let name = environment.map_or_else(|| "Global variables".into(), |env| env.name.clone());
        let mut list = column()
            .id("environment-list")
            .flex_1()
            .overflow_y_scroll()
            .gap_1()
            .p_2()
            .child(
                Button::new("globals")
                    .ghost()
                    .small()
                    .justify_start()
                    .label("Global variables")
                    .when(selected.is_none(), |button| button.bg(theme.list_active))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.edited_environment = None;
                        this.inputs.clear();
                        cx.notify();
                    })),
            );
        for environment in &self.workspace.environments {
            let id = environment.id.clone();
            list = list.child(
                Button::new(SharedString::from(id.clone()))
                    .ghost()
                    .small()
                    .justify_start()
                    .child(div().min_w_0().truncate().child(environment.name.clone()))
                    .when(selected.as_ref() == Some(&id), |button| {
                        button.bg(theme.list_active)
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edited_environment = Some(id.clone());
                        this.inputs.clear();
                        cx.notify();
                    })),
            );
        }
        let entries = self.entries_panel(
            Rows::Variables(selected.clone()),
            "Variable",
            "Use {{variable}} in requests.",
            window,
            cx,
        );
        column()
            .size_full()
            .child(self.page_heading("Environments", cx))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        column()
                            .w(px(170.))
                            .flex_shrink_0()
                            .border_r_1()
                            .border_color(theme.border)
                            .child(list)
                            .child(
                                div().p_2().child(
                                    Button::new("new-environment")
                                        .small()
                                        .w_full()
                                        .icon(IconName::Plus)
                                        .label("New environment")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.edit(Edit::Environment(None), window, cx)
                                        })),
                                ),
                            ),
                    )
                    .child(
                        column()
                            .flex_1()
                            .child(
                                row()
                                    .gap_2()
                                    .justify_between()
                                    .h(px(44.))
                                    .px_3()
                                    .border_b_1()
                                    .border_color(theme.border)
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(name),
                                    )
                                    .when_some(selected, |row, id| {
                                        let rename_id = id.clone();
                                        row.child(
                                            icon_button(
                                                "rename-environment",
                                                IconName::Settings2,
                                                "Rename environment",
                                            )
                                            .on_click(
                                                cx.listener(move |this, _, window, cx| {
                                                    this.edit(
                                                        Edit::Environment(Some(rename_id.clone())),
                                                        window,
                                                        cx,
                                                    )
                                                }),
                                            ),
                                        )
                                        .child(
                                            icon_button(
                                                "delete-environment",
                                                IconName::Delete,
                                                "Delete environment",
                                            )
                                            .on_click(
                                                cx.listener(move |this, _, window, cx| {
                                                    this.confirm(
                                                        "Delete environment?",
                                                        "Its variables will be removed.",
                                                        window,
                                                        cx,
                                                        {
                                                            let id = id.clone();
                                                            move |this| {
                                                                this.workspace
                                                                    .environments
                                                                    .retain(|env| env.id != id);
                                                                if this
                                                                    .workspace
                                                                    .active_environment_id
                                                                    .as_ref()
                                                                    == Some(&id)
                                                                {
                                                                    this.workspace
                                                                        .active_environment_id =
                                                                        None;
                                                                }
                                                                this.edited_environment = None;
                                                                this.inputs.clear();
                                                            }
                                                        },
                                                    )
                                                }),
                                            ),
                                        )
                                    }),
                            )
                            .child(entries),
                    ),
            )
            .into_any_element()
    }

    pub(super) fn settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.weak_entity();
        let theme = cx.theme().colors;
        let status = match &self.update_status {
            UpdateStatus::Idle => concat!("Installed version ", env!("CARGO_PKG_VERSION")).into(),
            UpdateStatus::Checking => "Checking for updates…".into(),
            UpdateStatus::Current => "Erynthis is up to date.".into(),
            UpdateStatus::Available(version) => format!("Version {version} is available."),
            UpdateStatus::Failed => "Could not check for updates.".into(),
        };
        let mut syntax = column().gap_2();
        for (id, label, saved, options) in [
            (
                "light-syntax",
                "Light syntax",
                &self.workspace.settings.light_theme,
                LIGHT_SYNTAX,
            ),
            (
                "dark-syntax",
                "Dark syntax",
                &self.workspace.settings.dark_theme,
                DARK_SYNTAX,
            ),
        ] {
            let selected = options
                .iter()
                .find(|(theme, _)| theme == saved)
                .unwrap_or(&options[0])
                .0;
            let view = view.clone();
            syntax = syntax.child(row().justify_between().gap_3().child(label).child(dropdown(
                id,
                selected,
                options,
                move |palette, window, cx| {
                    let _ = view.update(cx, |this, cx| {
                        if id == "dark-syntax" {
                            this.workspace.settings.dark_theme = palette.into();
                        } else {
                            this.workspace.settings.light_theme = palette.into();
                        }
                        apply_appearance(&this.workspace.settings, window, cx);
                        this.changed(cx);
                    });
                },
            )));
        }
        column()
            .size_full()
            .child(self.page_heading("Settings", cx))
            .child(
                column()
                    .id("settings-content")
                    .flex_1()
                    .overflow_y_scroll()
                    .gap_4()
                    .p_4()
                    .max_w(px(540.))
                    .child(
                        row()
                            .gap_3()
                            .justify_between()
                            .child(
                                column()
                                    .gap_1()
                                    .child(
                                        div().font_weight(FontWeight::MEDIUM).child("Appearance"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child("Choose the window theme."),
                                    ),
                            )
                            .child(dropdown(
                                "appearance",
                                self.workspace.settings.theme,
                                &[
                                    (Appearance::Light, "Light"),
                                    (Appearance::Dark, "Dark"),
                                    (Appearance::System, "System"),
                                ],
                                move |theme, window, cx| {
                                    let _ = view.update(cx, |this, cx| {
                                        this.workspace.settings.theme = theme;
                                        apply_appearance(&this.workspace.settings, window, cx);
                                        this.changed(cx);
                                    });
                                },
                            )),
                    )
                    .child(syntax)
                    .child(
                        row()
                            .gap_3()
                            .justify_between()
                            .pt_4()
                            .border_t_1()
                            .border_color(theme.border)
                            .child(
                                column()
                                    .gap_1()
                                    .child(div().font_weight(FontWeight::MEDIUM).child("Updates"))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.muted_foreground)
                                            .child(status),
                                    ),
                            )
                            .child(
                                row()
                                    .gap_2()
                                    .child(
                                        Button::new("check-updates")
                                            .small()
                                            .label("Check now")
                                            .disabled(matches!(
                                                self.update_status,
                                                UpdateStatus::Checking
                                            ))
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.check_updates(cx)
                                                }),
                                            ),
                                    )
                                    .child(
                                        Button::new("releases")
                                            .small()
                                            .label("View releases")
                                            .icon(IconName::ExternalLink)
                                            .on_click(|_, _, cx| cx.open_url(RELEASES)),
                                    ),
                            ),
                    )
                    .child(
                        Switch::new("automatic-update-checks")
                            .label("Check for updates on launch")
                            .checked(self.workspace.settings.check_for_updates)
                            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                                this.workspace.settings.check_for_updates = *checked;
                                this.changed(cx);
                            })),
                    ),
            )
            .into_any_element()
    }

    fn page_heading(
        &self,
        title: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        row()
            .gap_2()
            .px_3()
            .h(px(56.))
            .flex_shrink_0()
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                icon_button("back-to-requests", IconName::ArrowLeft, "Back to requests").on_click(
                    cx.listener(|this, _, window, cx| this.show_page(Page::Requests, window, cx)),
                ),
            )
            .child(
                div()
                    .text_base()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
    }
}
