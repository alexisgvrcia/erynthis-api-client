use super::{dialogs::Edit, fields::Rows, *};

#[derive(IntoElement)]
struct EnvironmentManager {
    client: WeakEntity<ClientView>,
    height: Pixels,
}

impl RenderOnce for EnvironmentManager {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let content = self
            .client
            .update(cx, |client, cx| client.environment_panel(window, cx));
        div()
            .h(self.height)
            .min_h_0()
            .child(content.unwrap_or_else(|_| div().into_any_element()))
    }
}

impl ClientView {
    pub(super) fn open_environment_manager(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.edited_environment = None;
        self.clear_variable_inputs();
        self.focus.focus(window);
        let client = cx.weak_entity();
        window.open_dialog(cx, move |dialog, window, cx| {
            let size = window.viewport_size();
            dialog
                .title("Environment Manager")
                .w((size.width - px(32.)).min(px(768.)))
                .margin_top(size.height * 0.1 - px(30.))
                .bg(cx.theme().secondary)
                .p_3()
                .child(EnvironmentManager {
                    client: client.clone(),
                    height: size.height * 0.8 - px(58.),
                })
        });
    }

    pub(super) fn clear_variable_inputs(&mut self) {
        self.inputs
            .retain(|key, _| !matches!(key, Field::Row(Rows::Variables(_), _, _)));
    }

    fn environment_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().colors;
        let environment = self
            .edited_environment
            .as_deref()
            .and_then(|id| self.workspace.environment(id));
        let selected = environment.map(|env| env.id.clone());
        let (title, variables) = environment.map_or(
            (
                "Global Variables",
                self.workspace.global_variables.as_slice(),
            ),
            |env| (env.name.as_str(), env.variables.as_slice()),
        );
        let title = title.to_owned();
        let count = variables.iter().filter(|entry| !entry.is_empty()).count();
        let enabled = variables
            .iter()
            .filter(|entry| entry.enabled && !entry.is_empty())
            .count();
        let entries = self.entries_panel(Rows::Variables(selected.clone()), window, cx);
        div()
            .flex()
            .size_full()
            .gap_2()
            .child(self.environment_sidebar(selected.as_deref(), window, cx))
            .child(
                column()
                    .flex_1()
                    .overflow_hidden()
                    .border_1()
                    .border_color(theme.border)
                    .rounded(px(10.))
                    .bg(theme.popover)
                    .child(
                        column()
                            .gap_1()
                            .px_4()
                            .py_3()
                            .border_b_1()
                            .border_color(theme.border)
                            .child(
                                div()
                                    .w_full()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.muted_foreground)
                                    .child(format!("{count} variables  ·  {enabled} enabled")),
                            ),
                    )
                    .child(entries),
            )
            .into_any_element()
    }

    fn environment_sidebar(
        &self,
        selected: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let theme = cx.theme().colors;
        let globals = controls::navigation_row("globals", selected.is_none(), window, cx)
            .h(px(35.))
            .child(Icon::new(IconName::Globe).size(px(14.)).flex_shrink_0())
            .child("Global Variables")
            .on_click(cx.listener(|this, _, _, cx| {
                if this.edited_environment.take().is_some() {
                    this.clear_variable_inputs();
                    cx.notify();
                }
            }));
        let entries: Vec<_> = self
            .workspace
            .environments
            .iter()
            .map(|env| {
                let id = env.id.clone();
                let count = env
                    .variables
                    .iter()
                    .filter(|entry| !entry.is_empty())
                    .count();
                let selected = selected == Some(id.as_str());
                row()
                    .id(SharedString::from(id.clone()))
                    .w_full()
                    .border_b_1()
                    .border_color(theme.border)
                    .when(selected, |row| row.bg(theme.list_active))
                    .child(
                        controls::navigation_row(
                            SharedString::from(format!("select-environment:{id}")),
                            selected,
                            window,
                            cx,
                        )
                        .w_auto()
                        .flex_1()
                        .h(px(48.))
                        .child(
                            column()
                                .w_full()
                                .gap_1()
                                .text_left()
                                .child(div().w_full().truncate().text_xs().child(env.name.clone()))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.muted_foreground)
                                        .child(format!("{count} variables")),
                                ),
                        )
                        .on_click(cx.listener({
                            let id = id.clone();
                            move |this, _, _, cx| {
                                if this.edited_environment.as_ref() != Some(&id) {
                                    this.edited_environment = Some(id.clone());
                                    this.clear_variable_inputs();
                                    cx.notify();
                                }
                            }
                        })),
                    )
                    .child(
                        icon_action("rename-environment", "Rename environment")
                            .child(outline_icon(
                                "M12 20h9M16 4a2.8 2.8 0 0 1 4 4L9 19l-5 1 1-5Z",
                                theme.muted_foreground,
                            ))
                            .on_click(cx.listener({
                                let id = id.clone();
                                move |this, _, window, cx| {
                                    this.edit(Edit::Environment(Some(id.clone())), window, cx)
                                }
                            })),
                    )
                    .child(
                        delete_button("delete-environment", "Delete environment", cx).on_click(
                            cx.listener(move |this, _, window, cx| {
                                let id = id.clone();
                                this.confirm(
                                    "Delete environment?",
                                    "Its variables will be removed.",
                                    "Environment deleted",
                                    window,
                                    cx,
                                    move |this| {
                                        this.workspace.environments.retain(|env| env.id != id);
                                        if this.workspace.active_environment_id.as_ref()
                                            == Some(&id)
                                        {
                                            this.workspace.active_environment_id = None;
                                        }
                                        if this.edited_environment.as_ref() == Some(&id) {
                                            this.edited_environment = this
                                                .workspace
                                                .environments
                                                .first()
                                                .map(|env| env.id.clone());
                                        }
                                        this.clear_variable_inputs();
                                    },
                                );
                            }),
                        ),
                    )
            })
            .collect();
        column()
            .w(px(208.))
            .flex_shrink_0()
            .child(
                row()
                    .justify_between()
                    .px_3()
                    .h(px(41.))
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Environments"),
                    )
                    .child(
                        icon_button("new-environment", IconName::Plus, "New environment").on_click(
                            cx.listener(|this, _, window, cx| {
                                this.edit(Edit::Environment(None), window, cx)
                            }),
                        ),
                    ),
            )
            .child(
                column()
                    .id("environment-list")
                    .flex_1()
                    .overflow_y_scroll()
                    .child(globals)
                    .children(entries),
            )
    }
}
