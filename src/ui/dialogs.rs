use gpui_component::{
    button::ButtonVariant,
    dialog::Dialog,
    input::{Input, InputEvent},
};

use super::*;
use crate::workspace::{Environment, Folder, id};

fn compact_confirmation(
    dialog: Dialog,
    label: &'static str,
    variant: ButtonVariant,
    confirm: impl Fn(&mut Window, &mut App) -> bool + 'static,
) -> Dialog {
    let confirm = Rc::new(confirm);
    let submit = confirm.clone();
    dialog
        .p_4()
        .close_button(false)
        .overlay_closable(false)
        .on_ok(move |_, window, cx| confirm(window, cx))
        .footer(move |_, _, _, cx| {
            let submit = submit.clone();
            let theme = cx.theme().colors;
            vec![
                text_button("cancel")
                    .child(div().text_color(theme.foreground).child("Cancel"))
                    .on_click(|_, window, cx| window.close_dialog(cx)),
                text_button("ok")
                    .with_variant(variant)
                    .child(
                        div()
                            .text_color(if variant == ButtonVariant::Danger {
                                theme.danger_foreground
                            } else {
                                theme.primary_foreground
                            })
                            .child(label),
                    )
                    .on_click(move |_, window, cx| {
                        if submit(window, cx) {
                            window.close_dialog(cx);
                        }
                    }),
            ]
        })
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
        if !window.has_active_dialog(cx) {
            self.focus.focus(window);
        }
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
        let error = cx.new(|_| None::<String>);
        window
            .subscribe(&input, cx, {
                let error = error.clone();
                move |_, event: &InputEvent, window, cx| {
                    if matches!(event, InputEvent::Change) && error.read(cx).is_some() {
                        error.update(cx, |message, _| *message = None);
                        window.refresh();
                    }
                }
            })
            .detach();
        let view = cx.weak_entity();
        window.open_dialog(cx, {
            let input = input.clone();
            move |dialog, _, cx| {
                compact_confirmation(
                    dialog.title(title).w(px(384.)).child(
                        column()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(label),
                            )
                            .child(Input::new(&input).small())
                            .children(error.read(cx).clone().map(|message| {
                                div().text_xs().text_color(cx.theme().danger).child(message)
                            })),
                    ),
                    button,
                    ButtonVariant::Primary,
                    {
                        let (view, input, error, edit) =
                            (view.clone(), input.clone(), error.clone(), edit.clone());
                        move |window, cx| {
                            let value = input.read(cx).value();
                            match view.update(cx, |this, cx| {
                                this.apply_edit(&edit, value.trim())?;
                                this.changed(cx);
                                Ok::<_, anyhow::Error>(())
                            }) {
                                Ok(Err(cause)) => {
                                    error.update(cx, |message, _| {
                                        *message = Some(cause.to_string())
                                    });
                                    window.refresh();
                                    false
                                }
                                _ => true,
                            }
                        }
                    },
                )
            }
        });
        input.focus_handle(cx).focus(window);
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
        &self,
        title: &'static str,
        message: &'static str,
        success: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
        action: impl Fn(&mut Self) + 'static,
    ) {
        if !window.has_active_dialog(cx) {
            self.focus.focus(window);
        }
        let view = cx.weak_entity();
        let action = Rc::new(action);
        window.open_dialog(cx, move |dialog, _, _| {
            compact_confirmation(
                dialog.title(title).w(px(410.)).child(message),
                "Delete",
                ButtonVariant::Danger,
                {
                    let (view, action) = (view.clone(), action.clone());
                    move |window, cx| {
                        if view
                            .update(cx, |this, cx| {
                                action(this);
                                this.changed(cx);
                            })
                            .is_ok()
                        {
                            window.push_notification(
                                gpui_component::notification::Notification::success(success),
                                cx,
                            );
                        }
                        true
                    }
                },
            )
        });
    }
}
