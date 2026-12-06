use gpui_component::{input::Input, text::TextView};

use super::{sidebar::menu_item, *};
use crate::workspace::{Response, ResponseTab, now_ms};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum BodyView {
    Pretty,
    Raw,
    Html,
}

impl BodyView {
    fn text(self, response: &Response) -> &str {
        match self {
            Self::Pretty => response.body_pretty.as_deref().unwrap_or(&response.body),
            Self::Raw | Self::Html => &response.body,
        }
    }
}

impl ClientView {
    pub(super) fn response_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(item) = self.workspace.active_request() else {
            return div().into_any_element();
        };
        let id = item.id.clone();
        let selected = item.selected_response().cloned();
        let active_tab = item.request.active_response_tab;
        let loading = self.pending.contains(&id);
        let theme = cx.theme().colors;
        let dark = cx.theme().is_dark();
        let view = cx.weak_entity();
        let history = if item.responses.is_empty() {
            None
        } else {
            let results = item.responses.clone();
            let request_id = id.clone();
            let selected_id = selected.as_ref().map(|response| response.id.clone());
            Some(
                icon_button("response-history", IconName::Calendar, "Response history")
                    .dropdown_menu_with_anchor(Corner::TopRight, move |mut menu, _, _| {
                        let now = now_ms();
                        for item in &results {
                            let status = item.response.as_ref().map_or_else(
                                || "Request failed".into(),
                                |response| {
                                    format!("{} · {} ms", response.status, response.response_time)
                                },
                            );
                            let elapsed = now.saturating_sub(item.timestamp) / 1_000;
                            let age = match elapsed {
                                0..60 => "just now".into(),
                                60..3600 => format!("{}m ago", elapsed / 60),
                                3600..86400 => format!("{}h ago", elapsed / 3600),
                                _ => format!("{}d ago", elapsed / 86400),
                            };
                            let (request_id, response_id) = (request_id.clone(), item.id.clone());
                            let checked = selected_id.as_ref() == Some(&response_id);
                            menu = menu.item(
                                menu_item(
                                    &view,
                                    format!("{status} · {age}"),
                                    move |this, _, cx| {
                                        if let Some(item) = this.workspace.request_mut(&request_id)
                                        {
                                            item.selected_response_id = Some(response_id.clone());
                                            this.copied_response = None;
                                            this.changed(cx);
                                        }
                                    },
                                )
                                .checked(checked),
                            );
                        }
                        menu.separator()
                            .item(menu_item(&view, "Clear history…", {
                                let id = request_id.clone();
                                move |this, window, cx| {
                                    this.confirm(
                                        "Clear response history?",
                                        "This deletes all responses for the request.",
                                        window,
                                        cx,
                                        {
                                            let id = id.clone();
                                            move |this| {
                                                if let Some(item) = this.workspace.request_mut(&id)
                                                {
                                                    item.responses.clear();
                                                    item.selected_response_id = None;
                                                }
                                                this.response_editor = None;
                                            }
                                        },
                                    )
                                }
                            }))
                            .scrollable(true)
                            .max_h(px(320.))
                    })
                    .into_any_element(),
            )
        };
        let stats = if loading {
            row()
                .text_color(theme.muted_foreground)
                .child("Sending request…")
                .into_any_element()
        } else if let Some(response) = selected.as_ref().and_then(|item| item.response.as_ref()) {
            let status_color = match (response.status, dark) {
                (200..=299, false) => 0x166534,
                (200..=299, true) => 0x86efac,
                (300..=399, false) => 0x92400e,
                (300..=399, true) => 0xfcd34d,
                (400..=599, false) => 0xb91c1c,
                (400..=599, true) => 0xfca5a5,
                (_, false) => 0x40404a,
                (_, true) => 0xd4d4d8,
            };
            let size = response.body_size.unwrap_or(response.body.len());
            let size = if size >= 1024 {
                format!(
                    "{:.1} KB{}",
                    size as f64 / 1024.0,
                    if response.truncated { "+" } else { "" }
                )
            } else {
                format!("{size} B")
            };
            row()
                .gap_2()
                .min_w_0()
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(rgb(status_color))
                        .font_weight(FontWeight::MEDIUM)
                        .child(format!("{} {}", response.status, response.status_text)),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(format!("{} ms · {size}", response.response_time)),
                )
                .into_any_element()
        } else if selected.as_ref().is_some_and(|item| item.error.is_some()) {
            div()
                .text_color(if dark { rgb(0xfca5a5) } else { rgb(0xb91c1c) })
                .font_weight(FontWeight::MEDIUM)
                .child("Request failed")
                .into_any_element()
        } else {
            div()
                .font_weight(FontWeight::MEDIUM)
                .child("Response")
                .into_any_element()
        };
        let mut panel = column()
            .size_full()
            .overflow_hidden()
            .border_l_1()
            .border_color(theme.border)
            .child(
                row()
                    .gap_1()
                    .h(px(56.))
                    .px_3()
                    .justify_between()
                    .border_b_1()
                    .border_color(theme.border)
                    .flex_shrink_0()
                    .child(stats)
                    .children(history),
            );

        if loading {
            return panel
                .child(empty(IconName::Loader, "Waiting for response", "", cx))
                .into_any_element();
        }
        let Some(selected) = selected else {
            return panel
                .child(empty(
                    IconName::Inbox,
                    "No response yet",
                    "Send a request to see its response.",
                    cx,
                ))
                .into_any_element();
        };
        let Some(response) = selected.response.as_ref() else {
            let message = selected.error.as_ref().map_or_else(
                || "No response data".into(),
                |error| {
                    error.status.map_or_else(
                        || error.error.clone(),
                        |status| format!("HTTP {status}: {}", error.error),
                    )
                },
            );
            let result_id = selected.id.clone();
            return panel
                .child(
                    column()
                        .id("response-error")
                        .flex_1()
                        .overflow_y_scroll()
                        .gap_3()
                        .p_4()
                        .child(message)
                        .child(
                            Button::new("remove-error")
                                .small()
                                .ghost()
                                .label("Delete response")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.remove_response(&id, &result_id, cx)
                                })),
                        ),
                )
                .into_any_element();
        };
        panel = panel.child(
            div().border_b_1().border_color(theme.border).child(
                TabBar::new("response-tabs")
                    .underline()
                    .px_3()
                    .selected_index(usize::from(active_tab == ResponseTab::Headers))
                    .child(Tab::new().label("Body"))
                    .child(Tab::new().label(format!("Headers ({})", response.headers.len())))
                    .on_click(cx.listener({
                        let id = id.clone();
                        move |this, index: &usize, _, cx| {
                            this.change_request(&id, cx, |request| {
                                request.active_response_tab = if *index == 0 {
                                    ResponseTab::Body
                                } else {
                                    ResponseTab::Headers
                                };
                            })
                        }
                    })),
            ),
        );
        match active_tab {
            ResponseTab::Body => panel
                .child(self.response_body(&id, selected, window, cx))
                .into_any_element(),
            ResponseTab::Headers => panel
                .child(self.response_headers(response, cx))
                .into_any_element(),
        }
    }

    fn remove_response(&mut self, request: &str, response: &str, cx: &mut Context<Self>) {
        if let Some(item) = self.workspace.request_mut(request) {
            item.responses.retain(|item| item.id != response);
            if item.selected_response_id.as_deref() == Some(response) {
                item.selected_response_id = item.responses.first().map(|item| item.id.clone());
            }
            self.response_editor = None;
            self.copied_response = None;
            self.changed(cx);
        }
    }

    fn response_body(
        &mut self,
        request_id: &str,
        item: Arc<HistoryItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        const EDITOR_LIMIT: usize = 256 * 1024;
        let Some(response) = item.response.as_ref() else {
            return div().into_any_element();
        };
        let can_preview = !response.truncated
            && response.body.len() <= EDITOR_LIMIT
            && response
                .content_type()
                .to_ascii_lowercase()
                .starts_with("text/html");
        let modes = if can_preview {
            &[
                (BodyView::Pretty, "Pretty"),
                (BodyView::Raw, "Raw"),
                (BodyView::Html, "HTML preview"),
            ][..]
        } else {
            &[(BodyView::Pretty, "Pretty"), (BodyView::Raw, "Raw")][..]
        };
        let mode = if self.body_view == BodyView::Html && !can_preview {
            BodyView::Pretty
        } else {
            self.body_view
        };
        let text = mode.text(response);
        let view = cx.weak_entity();
        let theme = cx.theme().colors;
        let copied = self
            .copied_response
            .as_ref()
            .is_some_and(|(id, view)| id == &item.id && *view == mode);
        let empty_body = text.is_empty();
        let copy = icon_button(
            "copy-response",
            if copied {
                IconName::Check
            } else {
                IconName::Copy
            },
            if copied {
                "Copied"
            } else {
                "Copy response body"
            },
        )
        .disabled(empty_body)
        .on_click(cx.listener({
            let item = item.clone();
            move |this, _, _, cx| {
                if let Some(response) = &item.response {
                    cx.write_to_clipboard(ClipboardItem::new_string(mode.text(response).into()));
                    this.copied_response = Some((item.id.clone(), mode));
                    cx.notify();
                }
            }
        }));
        let delete = icon_button("delete-response", IconName::Delete, "Delete this response")
            .on_click(cx.listener({
                let (request, response) = (request_id.to_owned(), item.id.clone());
                move |this, _, _, cx| this.remove_response(&request, &response, cx)
            }));
        let toolbar = row()
            .px_3()
            .py_2()
            .gap_2()
            .border_b_1()
            .border_color(theme.border)
            .child(dropdown(
                "response-mode",
                mode,
                modes,
                move |mode, _, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.body_view = mode;
                        this.copied_response = None;
                        cx.notify();
                    });
                },
            ))
            .child(div().ml_auto().child(copy))
            .child(delete);
        let content = if empty_body {
            empty(IconName::File, "No response body", "", cx).into_any_element()
        } else if mode == BodyView::Html {
            let preview = window.use_keyed_state(
                SharedString::from(format!("static-html:{}", item.id)),
                cx,
                |_, _| {
                    SharedString::from(
                        ammonia::Builder::default()
                            .rm_tags(&["a", "img"])
                            .clean(text)
                            .to_string(),
                    )
                },
            );
            column()
                .flex_1()
                .overflow_hidden()
                .p_3()
                .child(
                    TextView::html(
                        "response-html-preview",
                        preview.read(cx).clone(),
                        window,
                        cx,
                    )
                    .scrollable(true)
                    .selectable(true)
                    .size_full(),
                )
                .into_any_element()
        } else {
            let editor =
                match &self.response_editor {
                    Some((id, current_mode, input)) if *id == item.id && *current_mode == mode => {
                        input.clone()
                    }
                    _ => {
                        let preview =
                            &text[..text.floor_char_boundary(EDITOR_LIMIT.min(text.len()))];
                        let is_json =
                            mode == BodyView::Pretty
                                && (response.content_type().split(';').next().is_some_and(
                                    |mime| mime.ends_with("/json") || mime.ends_with("+json"),
                                ) || response
                                    .body_pretty
                                    .as_ref()
                                    .is_some_and(|pretty| pretty != &response.body));
                        let input = cx.new(|cx| {
                            InputState::new(window, cx)
                                .code_editor(if is_json { "json" } else { "text" })
                                .line_number(false)
                                .default_value(preview.to_owned())
                        });
                        self.response_editor = Some((item.id.clone(), mode, input.clone()));
                        input
                    }
                };
            let note = if response.truncated {
                Some("Response exceeds 2 MB. Only the first 2 MB are captured.")
            } else if text.len() > EDITOR_LIMIT {
                Some("Showing the first 256 KB. Copy to get the full response.")
            } else {
                None
            };
            column()
                .flex_1()
                .overflow_hidden()
                .p_2()
                .when_some(note, |column, note| {
                    column.child(
                        div()
                            .mb_2()
                            .px_2()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(note),
                    )
                })
                .child(
                    div().flex_1().min_h_0().child(
                        Input::new(&editor)
                            .appearance(false)
                            .disabled(true)
                            .size_full()
                            .text_size(px(12.))
                            .bg(theme.popover),
                    ),
                )
                .into_any_element()
        };
        column()
            .flex_1()
            .overflow_hidden()
            .child(toolbar)
            .child(content)
            .into_any_element()
    }

    fn response_headers(&self, response: &Response, cx: &App) -> impl IntoElement + use<> {
        let mut list = column().id("response-headers").flex_1().overflow_y_scroll();
        let theme = cx.theme().colors;
        let mono = cx.theme().mono_font_family.clone();
        for (name, value) in &response.headers {
            list = list.child(
                row()
                    .gap_2()
                    .min_h(px(34.))
                    .px_3()
                    .border_b_1()
                    .border_color(theme.border)
                    .text_xs()
                    .font_family(mono.clone())
                    .child(
                        div()
                            .w(px(112.))
                            .flex_shrink_0()
                            .truncate()
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(theme.muted_foreground)
                            .child(value.clone()),
                    ),
            );
        }
        let headers = response
            .headers
            .iter()
            .map(|(name, value)| format!("{name}: {value}"))
            .collect::<Vec<_>>()
            .join("\n");
        column()
            .flex_1()
            .overflow_hidden()
            .child(
                row()
                    .justify_end()
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        icon_button("copy-headers", IconName::Copy, "Copy response headers")
                            .disabled(headers.is_empty())
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(headers.clone()))
                            }),
                    ),
            )
            .child(list)
    }
}
