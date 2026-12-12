use gpui_component::{input::Input, spinner::Spinner, text::TextView};

use super::{history::response_history, *};
use crate::workspace::{Response, ResponseTab};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum BodyView {
    Pretty,
    Raw,
}

impl BodyView {
    fn text(self, response: &Response) -> &str {
        match self {
            Self::Pretty => response.body_pretty.as_deref().unwrap_or(&response.body),
            Self::Raw => &response.body,
        }
    }
}

fn is_html(content_type: &str, body: &str) -> bool {
    let body = body.trim_start_matches(|ch: char| ch.is_whitespace() || ch == '\u{feff}');
    let starts_with = |prefix: &[u8]| {
        body.as_bytes()
            .get(..prefix.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(prefix))
    };
    content_type
        .split(';')
        .next()
        .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("text/html"))
        || starts_with(b"<!doctype html")
        || starts_with(b"<html")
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
        let history = response_history(item, cx);
        let panel = column().size_full().overflow_hidden();
        if loading {
            return panel
                .relative()
                .items_center()
                .justify_center()
                .child(
                    row()
                        .gap_2p5()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(Spinner::new().color(theme.primary))
                        .child("Sending request…"),
                )
                .children(history.map(|history| div().absolute().top_3().right_4().child(history)))
                .into_any_element();
        }
        let Some(selected) = selected else {
            return panel
                .child(empty(
                    IconName::Inbox,
                    "No response yet",
                    "Send a request to see the response",
                    cx,
                ))
                .into_any_element();
        };
        let stats = if let Some(response) = selected.response.as_ref() {
            let status_color: Hsla = match (response.status, dark) {
                (200..=299, _) => theme.success,
                (300..=399, false) => rgb(0xa16207).into(),
                (300..=399, true) => rgb(0xfcd34d).into(),
                (400..=599, _) => theme.danger,
                (_, _) => theme.muted_foreground,
            };
            let size = response.body_size.unwrap_or(response.body.len());
            let size = if size >= 1024 {
                let value = format!("{:.2}", size as f64 / 1024.0);
                let value = value.trim_end_matches('0').trim_end_matches('.');
                format!("{value} KB{}", if response.truncated { "+" } else { "" })
            } else {
                format!("{size} B")
            };
            let duration = match response.response_time {
                millis @ 0..=999 => format!("{millis}ms"),
                millis @ 1_000..=59_999 => format!("{:.2}s", millis as f64 / 1_000.),
                millis => format!("{:.2}m", millis as f64 / 60_000.),
            };
            row()
                .gap_3()
                .min_w_0()
                .text_xs()
                .child(
                    row()
                        .min_w_0()
                        .gap_1p5()
                        .px_2()
                        .text_color(status_color)
                        .child(
                            div()
                                .flex_shrink_0()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(response.status.to_string()),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .opacity(0.8)
                                .child(response.status_text.clone()),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_color(theme.muted_foreground)
                        .child(format!("{duration} · {size}")),
                )
                .into_any_element()
        } else if selected.error.is_some() {
            div()
                .text_xs()
                .text_color(theme.danger)
                .font_weight(FontWeight::MEDIUM)
                .child("Request failed")
                .into_any_element()
        } else {
            div()
                .font_weight(FontWeight::MEDIUM)
                .child("Response")
                .into_any_element()
        };
        let panel = panel.child(
            toolbar(cx)
                .gap_1()
                .h(px(48.))
                .justify_between()
                .child(stats)
                .children(history),
        );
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
                            text_button("remove-error")
                                .ghost()
                                .label("Delete response")
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.remove_response(&id, &result_id, window, cx)
                                })),
                        ),
                )
                .into_any_element();
        };
        let panel = panel.child(panel_tabs(
            "response-tabs",
            [
                SharedString::from("Body"),
                SharedString::from(format!("Headers ({})", response.headers.len())),
            ],
            usize::from(active_tab == ResponseTab::Headers),
            cx.listener({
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
            }),
            cx,
        ));
        match active_tab {
            ResponseTab::Body => panel
                .child(self.response_body(&id, selected, window, cx))
                .into_any_element(),
            ResponseTab::Headers => panel
                .child(self.response_headers(&selected.id, response, cx))
                .into_any_element(),
        }
    }

    pub(super) fn remove_response(
        &mut self,
        request: &str,
        response: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(item) = self.workspace.request_mut(request) {
            let count = item.responses.len();
            item.responses.retain(|item| item.id != response);
            if item.responses.len() == count {
                return;
            }
            if item.selected_response_id.as_deref() == Some(response) {
                item.selected_response_id = item.responses.first().map(|item| item.id.clone());
            }
            self.response_editor = None;
            self.changed(cx);
            window.push_notification(
                gpui_component::notification::Notification::success("Response deleted"),
                cx,
            );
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
        let mode = self.body_view;
        let html = is_html(response.content_type(), &response.body);
        let preview_html = mode == BodyView::Pretty
            && !response.truncated
            && response.body.len() <= EDITOR_LIMIT
            && html;
        let open_in_browser = response
            .browser_url
            .as_deref()
            .filter(|_| {
                html || ((300..400).contains(&response.status)
                    && response
                        .headers
                        .iter()
                        .any(|(name, _)| name.eq_ignore_ascii_case("location")))
            })
            .and_then(|address| url::Url::parse(address).ok())
            .filter(|url| matches!(url.scheme(), "http" | "https"))
            .map(|url| {
                icon_button(
                    "open-response-url",
                    IconName::ExternalLink,
                    "Open URL in browser",
                )
                .text_color(cx.theme().muted_foreground)
                .on_click(move |_, _, cx| cx.open_url(url.as_str()))
            });
        let text = mode.text(response);
        let view = cx.weak_entity();
        let theme = cx.theme().colors;
        let empty_body = text.is_empty();
        let copy_key =
            SharedString::from(format!("copy-body:{}:{}", item.id, mode == BodyView::Raw));
        let copy = CopyButton::new(copy_key, "Copy response body", !empty_body, {
            let item = item.clone();
            move || {
                item.response
                    .as_ref()
                    .map_or_else(String::new, |response| mode.text(response).into())
            }
        });
        let delete =
            delete_button("delete-response", "Delete this response", cx).on_click(cx.listener({
                let (request, response) = (request_id.to_owned(), item.id.clone());
                move |this, _, window, cx| this.remove_response(&request, &response, window, cx)
            }));
        let toolbar = toolbar(cx)
            .py_2()
            .gap_1p5()
            .child(dropdown_items(
                selector(
                    "response-mode",
                    96.,
                    if mode == BodyView::Pretty {
                        "Pretty"
                    } else {
                        "Raw"
                    },
                    cx,
                ),
                mode,
                &[(BodyView::Pretty, "Pretty"), (BodyView::Raw, "Raw")],
                move |mode, _, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.body_view = mode;
                        cx.notify();
                    });
                },
            ))
            .child(div().ml_auto())
            .children(open_in_browser)
            .child(copy)
            .child(delete);
        let can_preview = mode == BodyView::Pretty && html && !response.truncated && !empty_body;
        #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
        let web_preview = if can_preview {
            super::html_preview::render(
                &mut self.html_preview,
                item.clone(),
                !self.modals.is_empty(),
                window,
                cx,
            )
        } else {
            None
        };
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        let web_preview = None;
        let show_preview_notice = can_preview && web_preview.is_none();
        #[cfg(target_os = "linux")]
        let separate_preview = show_preview_notice && super::html_preview::is_wayland(window);
        #[cfg(not(target_os = "linux"))]
        let separate_preview = false;
        let content = if let Some(preview) = web_preview {
            preview
        } else if empty_body {
            empty(IconName::TriangleAlert, "No response body", "", cx).into_any_element()
        } else if preview_html {
            let preview = window.use_keyed_state(
                SharedString::from(format!("static-html:{}", item.id)),
                cx,
                |_, _| {
                    SharedString::from(
                        ammonia::Builder::default()
                            .rm_tags(&["a", "img"])
                            .clean(&response.body)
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
                                .indent_guides(false)
                                .default_value(preview.to_owned())
                        });
                        self.response_editor = Some((item.id.clone(), mode, input.clone()));
                        input
                    }
                };
            let note = if response.truncated {
                Some("This saved response was truncated.")
            } else if text.len() > EDITOR_LIMIT {
                Some("Showing the first 256 KB. Copy to get the full response.")
            } else {
                None
            };
            column()
                .flex_1()
                .overflow_hidden()
                .p_3()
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
                            .h_full()
                            .size_full()
                            .p_3()
                            .font_family(cx.theme().mono_font_family.clone())
                            .text_size(px(12.))
                            .line_height(px(18.)),
                    ),
                )
                .into_any_element()
        };
        column()
            .flex_1()
            .overflow_hidden()
            .child(toolbar)
            .when(show_preview_notice && !separate_preview, |panel| {
                panel.child(
                    div()
                        .px_4()
                        .pt_2()
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child("Browser preview unavailable"),
                )
            })
            .map(|panel| {
                #[cfg(target_os = "linux")]
                let panel = panel.when(separate_preview, |panel| {
                    panel.child(
                        row()
                            .px_4()
                            .pt_2()
                            .child(super::html_preview::wayland_button(item, cx)),
                    )
                });
                panel
            })
            .child(content)
            .into_any_element()
    }

    fn response_headers(
        &self,
        id: &str,
        response: &Response,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let mut list = column().id("header-list").flex_1().overflow_y_scroll();
        let theme = cx.theme().colors;
        let mono = cx.theme().mono_font_family.clone();
        for (index, (name, value)) in response.headers.iter().enumerate() {
            let copied_value = value.clone();
            list = list.child(
                row()
                    .id(("response-header", index))
                    .gap_2()
                    .h(px(40.))
                    .flex_shrink_0()
                    .px_4()
                    .border_b_1()
                    .border_color(theme.border.opacity(0.4))
                    .text_xs()
                    .child(
                        div()
                            .max_w(relative(0.45))
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(name.clone()),
                    )
                    .child(div().text_color(theme.muted_foreground).child(":"))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(mono.clone())
                            .child(value.clone()),
                    )
                    .child(CopyButton::new(
                        ("copy-value", index),
                        "Copy header value",
                        true,
                        move || copied_value.clone(),
                    )),
            );
        }
        let headers = response
            .headers
            .iter()
            .map(|(name, value)| format!("{name}: {value}"))
            .collect::<Vec<_>>()
            .join("\n");
        column()
            .id(SharedString::from(format!("response-headers:{id}")))
            .flex_1()
            .overflow_hidden()
            .child(
                toolbar(cx).justify_end().py_1().child(
                    CopyButton::new(
                        "copy-headers",
                        "Copy all headers",
                        !headers.is_empty(),
                        move || headers.clone(),
                    )
                    .with_label(),
                ),
            )
            .child(list)
    }
}

#[cfg(test)]
mod tests {
    use super::is_html;

    #[test]
    fn detects_html_by_content_type_or_document_prefix() {
        assert!(is_html("Text/HTML; charset=UTF-8", "<p>Hello</p>"));
        assert!(is_html("", "  \u{feff}<!DOCTYPE HTML><p>Hello</p>"));
        assert!(is_html("text/plain", " <HTML lang=\"en\">"));
        assert!(!is_html("application/json", r#"{"tag":"<html>"}"#));
    }
}
