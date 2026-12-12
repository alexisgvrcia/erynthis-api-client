use gpui_component::input::{Input, InputEvent};
use std::time::Instant;

use super::*;
use crate::workspace::{Environment, Folder, id};

const EXIT: Duration = Duration::from_millis(110);

pub(super) struct Modal {
    title: &'static str,
    focus: FocusHandle,
    content: Content,
    opened: Instant,
    closing: Option<Instant>,
}

#[derive(Clone)]
enum Content {
    Environments,
    Edit {
        edit: Edit,
        label: &'static str,
        button: &'static str,
        input: Entity<InputState>,
        error: Option<String>,
    },
    Delete {
        message: &'static str,
        success: &'static str,
        action: Rc<dyn Fn(&mut ClientView)>,
    },
}

#[derive(Clone)]
pub(super) enum Edit {
    Folder(Option<String>),
    Request(String),
    Method(String),
    Timeout(String),
    Environment(Option<String>),
}

impl ClientView {
    fn show_modal(
        &mut self,
        title: &'static str,
        content: Content,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let focus = cx.focus_handle();
        if let Content::Edit { input, .. } = &content {
            input.focus_handle(cx).focus(window);
        } else {
            focus.focus(window);
        }
        self.modals.push(Modal {
            title,
            focus,
            content,
            opened: Instant::now(),
            closing: None,
        });
        cx.notify();
    }

    pub(super) fn show_environments(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.show_modal("Environment Manager", Content::Environments, window, cx);
    }

    fn dismiss_modal(&mut self, _: &DismissModal, window: &mut Window, cx: &mut Context<Self>) {
        let Some(modal) = self.modals.last_mut().filter(|m| m.closing.is_none()) else {
            return;
        };
        if self.workspace.settings.reduce_motion {
            self.finish_modal(window, cx);
            return;
        }
        let start = Instant::now();
        modal.closing = Some(start);
        modal.focus.focus(window);
        cx.notify();
        let timer = cx.background_executor().timer(EXIT);
        cx.spawn_in(window, async move |view, cx| {
            timer.await;
            let _ = view.update_in(cx, |this, window, cx| {
                if this.modals.last().is_some_and(|m| m.closing == Some(start)) {
                    this.finish_modal(window, cx);
                }
            });
        })
        .detach();
    }

    fn finish_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.modals.pop();
        self.modals
            .last()
            .map_or(&self.focus, |m| &m.focus)
            .focus(window);
        cx.notify();
    }

    fn accept_modal(&mut self, _: &AcceptModal, window: &mut Window, cx: &mut Context<Self>) {
        let Some(modal) = self.modals.last().filter(|m| m.closing.is_none()) else {
            return;
        };
        match modal.content.clone() {
            Content::Environments => return,
            Content::Edit { edit, input, .. } => {
                let value = input.read(cx).value();
                if value.trim().is_empty() {
                    return;
                }
                if let Err(cause) = self.apply_edit(&edit, value.trim()) {
                    if let Some(Modal {
                        content: Content::Edit { error, .. },
                        ..
                    }) = self.modals.last_mut()
                    {
                        *error = Some(cause.to_string());
                    }
                    input.focus_handle(cx).focus(window);
                    cx.notify();
                    return;
                }
            }
            Content::Delete {
                action, success, ..
            } => {
                action(self);
                window.push_notification(
                    gpui_component::notification::Notification::success(success),
                    cx,
                );
            }
        }
        self.changed(cx);
        self.dismiss_modal(&DismissModal, window, cx);
    }

    pub(super) fn modal_layers(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let reduced = self.workspace.settings.reduce_motion;
        let theme = cx.theme().colors;
        let mut layers = Vec::new();
        for index in 0..self.modals.len() {
            let modal = &self.modals[index];
            let closing = modal.closing.is_some();
            let elapsed = modal
                .closing
                .unwrap_or_else(Instant::now)
                .duration_since(modal.opened);
            let entered = 1. - (1. - elapsed.as_secs_f32() / 0.18).max(0.).powi(3);
            let progress = if reduced {
                1.
            } else if let Some(start) = modal.closing {
                entered
                    * (1. - start.elapsed().as_secs_f32() / EXIT.as_secs_f32())
                        .max(0.)
                        .powi(2)
            } else {
                entered
            };
            if progress < 1. || closing {
                window.request_animation_frame();
            }
            let manager = matches!(modal.content, Content::Environments);
            let mut card = column()
                .id(("modal", index))
                .track_focus(&modal.focus)
                .key_context("ErynthisModal")
                .tab_group()
                .occlude()
                .on_action(cx.listener(Self::dismiss_modal))
                .on_action(cx.listener(Self::accept_modal))
                .relative()
                .top(px((6. * (1. - progress)).round()))
                .bg(if manager {
                    theme.secondary
                } else {
                    theme.popover
                })
                .border_1()
                .border_color(theme.border)
                .rounded(px(if manager { 20. } else { 14. }))
                .shadow_xl()
                .p_5()
                .gap_4()
                .child(
                    row()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(modal.title),
                        )
                        .when(manager, |row| {
                            row.child(
                                icon_button("close-manager", IconName::Close, "Close").on_click(
                                    cx.listener(|this, _, window, cx| {
                                        this.dismiss_modal(&DismissModal, window, cx)
                                    }),
                                ),
                            )
                        }),
                );
            let (button, danger, disabled) = match modal.content.clone() {
                Content::Environments => {
                    let size = window.viewport_size();
                    card = card
                        .w((size.width - px(32.)).min(px(768.)))
                        .h(size.height * 0.8)
                        .p_3()
                        .gap_3()
                        .child(column().flex_1().child(self.environment_panel(window, cx)));
                    ("", false, false)
                }
                Content::Edit {
                    label,
                    button,
                    input,
                    error,
                    ..
                } => {
                    card = card.w(px(384.)).child(
                        column()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(label),
                            )
                            .child(Input::new(&input).small().h_8().text_size(px(13.)))
                            .children(error.map(|message| {
                                div().text_xs().text_color(theme.danger).child(message)
                            })),
                    );
                    (button, false, input.read(cx).value().trim().is_empty())
                }
                Content::Delete { message, .. } => {
                    card = card.w(px(410.)).child(
                        div()
                            .line_height(px(19.))
                            .text_color(theme.muted_foreground)
                            .child(message),
                    );
                    ("Delete", true, false)
                }
            };
            if !manager {
                card = card.child(
                    row()
                        .justify_end()
                        .gap_2()
                        .child(
                            text_button("cancel")
                                .h_8()
                                .outline()
                                .child(div().text_color(theme.foreground).child("Cancel"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.dismiss_modal(&DismissModal, window, cx)
                                })),
                        )
                        .child(controls::ActionButton {
                            id: "confirm-hover",
                            danger,
                            reduced,
                            disabled,
                            button: text_button("ok")
                                .h_8()
                                .child(
                                    div()
                                        .text_color(if disabled {
                                            theme.muted_foreground
                                        } else if danger {
                                            theme.danger_foreground
                                        } else {
                                            theme.primary_foreground
                                        })
                                        .child(button),
                                )
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.accept_modal(&AcceptModal, window, cx)
                                })),
                        }),
                );
            }
            layers.push(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .occlude()
                    .bg(black().opacity(if index == 0 { 0.32 } else { 0.22 }))
                    .opacity(progress)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            if manager {
                                this.dismiss_modal(&DismissModal, window, cx);
                            }
                            cx.stop_propagation();
                        }),
                    )
                    .child(card)
                    .into_any_element(),
            );
        }
        layers
    }
    pub(super) fn can_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Err(error) = self.flush() else {
            return true;
        };
        self.storage_error = Some(format!("{error:#}"));
        cx.notify();
        let answer = window.prompt(
            PromptLevel::Warning,
            "The workspace could not be saved",
            Some("Closing Erynthis will discard unsaved changes."),
            &["Keep open", "Close anyway"],
            cx,
        );
        window
            .spawn(cx, async move |cx| {
                if answer.await.ok() == Some(1) {
                    let _ = cx.update(|window, _| window.remove_window());
                }
            })
            .detach();
        false
    }

    pub(super) fn edit(&mut self, edit: Edit, window: &mut Window, cx: &mut Context<Self>) {
        let (title, label, button, value) = match &edit {
            Edit::Folder(None) => ("New Folder", "Folder name", "Create Folder", None),
            Edit::Folder(Some(id)) => (
                "Rename Folder",
                "Folder name",
                "Save",
                self.workspace
                    .folders
                    .iter()
                    .find(|item| item.id == *id)
                    .map(|item| item.name.clone()),
            ),
            Edit::Request(id) => (
                "Rename Request",
                "Request name",
                "Save",
                self.workspace.request(id).map(|item| item.name.clone()),
            ),
            Edit::Method(id) => (
                "Custom Method",
                "Method name",
                "Save",
                self.workspace
                    .request(id)
                    .map(|item| item.request.method.clone()),
            ),
            Edit::Timeout(id) => (
                "Request Timeout",
                "Milliseconds",
                "Save",
                self.workspace
                    .request(id)
                    .map(|item| item.request.timeout.to_string()),
            ),
            Edit::Environment(None) => (
                "New Environment",
                "Environment name",
                "Create Environment",
                None,
            ),
            Edit::Environment(Some(id)) => (
                "Rename Environment",
                "Environment name",
                "Save",
                self.workspace.environment(id).map(|item| item.name.clone()),
            ),
        };
        let placeholder = if matches!(edit, Edit::Method(_)) {
            "e.g. TRACE, CONNECT"
        } else {
            label
        };
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(placeholder)
                .default_value(value.unwrap_or_default())
        });
        cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change)
                && let Some(Modal {
                    content: Content::Edit { error, .. },
                    ..
                }) = this.modals.last_mut()
            {
                *error = None;
                cx.notify();
            }
        })
        .detach();
        self.show_modal(
            title,
            Content::Edit {
                edit,
                label,
                button,
                input,
                error: None,
            },
            window,
            cx,
        );
    }

    fn apply_edit(&mut self, edit: &Edit, value: &str) -> anyhow::Result<()> {
        anyhow::ensure!(!value.is_empty(), "Enter a value to continue.");
        match edit {
            Edit::Method(id) => {
                let method = value.to_ascii_uppercase();
                anyhow::ensure!(method.len() <= 15, "Use at most 15 characters.");
                crate::http::parse_method(&method)?;
                if let Some(item) = self.workspace.request_mut(id) {
                    item.request.method = method;
                }
            }
            Edit::Timeout(id) => {
                let timeout = value
                    .parse::<u64>()
                    .ok()
                    .filter(|ms| (1..=86_400_000).contains(ms))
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
            Edit::Folder(target) => {
                let name = value.to_lowercase();
                anyhow::ensure!(
                    !self.workspace.folders.iter().any(|folder| {
                        Some(&folder.id) != target.as_ref() && folder.name.to_lowercase() == name
                    }),
                    "A folder with that name already exists."
                );
                match target {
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
            Edit::Environment(target) => {
                let name = value.to_lowercase();
                anyhow::ensure!(
                    !self.workspace.environments.iter().any(|env| {
                        Some(&env.id) != target.as_ref() && env.name.to_lowercase() == name
                    }),
                    "An environment with that name already exists."
                );
                match target {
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
                        self.clear_variable_inputs();
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn confirm(
        &mut self,
        title: &'static str,
        message: &'static str,
        success: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
        action: impl Fn(&mut Self) + 'static,
    ) {
        self.show_modal(
            title,
            Content::Delete {
                message,
                success,
                action: Rc::new(action),
            },
            window,
            cx,
        );
    }
}
