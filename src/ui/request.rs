use gpui_component::input::Input;

use super::{dialogs::Edit, fields::Rows, *};
use crate::workspace::{AuthType, BodyType, FormFormat, RequestTab, TextFormat};

pub(super) const URL_HINT: &str = "https://api.example.com/v1/resource";

const METHODS: &[&str] = &["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS"];
const TABS: &[(RequestTab, &str)] = &[
    (RequestTab::Body, "Body"),
    (RequestTab::Params, "Params"),
    (RequestTab::Headers, "Headers"),
    (RequestTab::Auth, "Auth"),
];
const BODY_TYPES: &[(BodyType, &str)] = &[
    (BodyType::None, "No Body"),
    (BodyType::Text, "Text"),
    (BodyType::Form, "Form Data"),
    (BodyType::Binary, "Binary"),
    (BodyType::Graphql, "GraphQL"),
];
const TEXT_TYPES: &[(TextFormat, &str)] = &[
    (TextFormat::Raw, "Raw"),
    (TextFormat::Json, "JSON"),
    (TextFormat::Xml, "XML"),
    (TextFormat::Yaml, "YAML"),
];
const FORM_TYPES: &[(FormFormat, &str)] = &[
    (FormFormat::Urlencoded, "URL encoded"),
    (FormFormat::Multipart, "Multipart"),
];
const AUTH_TYPES: &[(AuthType, &str)] = &[
    (AuthType::None, "No Auth"),
    (AuthType::Inherit, "Inherit"),
    (AuthType::Basic, "Basic Auth"),
    (AuthType::Bearer, "Bearer Token"),
    (AuthType::ApiKey, "API Key"),
    (AuthType::OAuth2, "OAuth 2.0"),
    (AuthType::Custom, "Custom header"),
];

impl ClientView {
    pub(super) fn request_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(item) = self.workspace.active_request() else {
            return div().into_any_element();
        };
        let id = item.id.clone();
        let tab = item.request.active_request_tab;
        let method = item.request.method.clone();
        let pending = self.pending.contains(&id);
        let empty_url = item.request.url.trim().is_empty();
        let url = self.input_state(Field::Url(id.clone()), URL_HINT, window, cx);
        let view = cx.weak_entity();
        let theme = cx.theme().colors;
        let monospace = cx.theme().mono_font_family.clone();
        let methods = selector("method", 112., method.clone(), cx)
            .h_9()
            .font_weight(FontWeight::SEMIBOLD)
            .dropdown_menu({
                let id = id.clone();
                move |mut menu, _, _| {
                    for &method in METHODS {
                        menu = menu.item(PopupMenuItem::new(method).on_click({
                            let (view, id) = (view.clone(), id.clone());
                            move |_, _, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.change_request(&id, cx, |request| {
                                        request.method = method.into()
                                    });
                                });
                            }
                        }));
                    }
                    menu.separator()
                        .item(PopupMenuItem::new("Custom method…").on_click({
                            let (view, id) = (view.clone(), id.clone());
                            move |_, window, cx| {
                                let _ = view.update(cx, |this, cx| {
                                    this.edit(Edit::Method(id.clone()), window, cx);
                                });
                            }
                        }))
                }
            });
        let content = match tab {
            RequestTab::Body => self.body_tab(&id, window, cx),
            RequestTab::Params => self
                .entries_panel(Rows::Params(id.clone()), window, cx)
                .into_any_element(),
            RequestTab::Headers => self
                .entries_panel(Rows::Headers(id.clone()), window, cx)
                .into_any_element(),
            RequestTab::Auth => self.auth_tab(&id, window, cx),
        };
        let send = Button::new("send")
            .small()
            .size_7()
            .p_0()
            .rounded(px(6.))
            .when(!pending, |button| {
                button.child(outline_icon(
                    "M22 2 15 22l-4-9-9-4Zm0 0L11 13",
                    if empty_url {
                        theme.muted_foreground
                    } else {
                        theme.primary_foreground
                    },
                ))
            })
            .loading(pending)
            .tooltip_with_action("Send request", &SendRequest, Some("Erynthis"))
            .on_click(cx.listener(|this, _, _, cx| this.send(cx)));
        let send = controls::ActionButton {
            id: "send-hover",
            button: send,
            disabled: empty_url || pending,
            danger: false,
            reduced: self.workspace.settings.reduce_motion,
        };

        column()
            .size_full()
            .overflow_hidden()
            .child(
                row()
                    .h(px(60.))
                    .flex_shrink_0()
                    .gap_2()
                    .px_4()
                    .child(methods)
                    .child(
                        Input::new(&url)
                            .xsmall()
                            .h_9()
                            .flex_1()
                            .min_w_0()
                            .pl_2()
                            .font_family(monospace)
                            .text_size(px(12.))
                            .line_height(px(18.))
                            .suffix(send),
                    ),
            )
            .child(panel_tabs(
                "request-tabs",
                TABS.iter().map(|(_, label)| *label),
                TABS.iter()
                    .position(|(value, _)| *value == tab)
                    .unwrap_or(0),
                cx.listener(move |this, index: &usize, _, cx| {
                    if let Some((tab, _)) = TABS.get(*index) {
                        this.change_request(&id, cx, |request| request.active_request_tab = *tab);
                    }
                }),
                cx,
            ))
            .child(content)
            .into_any_element()
    }

    fn body_tab(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = self.workspace.active_request() else {
            return div().into_any_element();
        };
        let request = &item.request;
        let (body, text, form) = (
            request.body_type,
            request.text_subtype,
            request.form_subtype,
        );
        let filename = request
            .binary_path
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .or_else(|| {
                request
                    .binary_base64
                    .as_ref()
                    .map(|_| "Imported binary data".into())
            });
        let colors = cx.theme().colors;
        let view = cx.weak_entity();
        let owner = id.to_owned();
        let body_label = BODY_TYPES
            .iter()
            .find(|(value, _)| *value == body)
            .map_or("", |(_, label)| *label);
        let body_icon = match body {
            BodyType::None | BodyType::Text => IconName::File,
            BodyType::Form => IconName::LayoutDashboard,
            BodyType::Binary => IconName::ArrowUp,
            BodyType::Graphql => IconName::Asterisk,
        };
        let body_button = selector(
            "body-type",
            128.,
            row()
                .gap_1p5()
                .child(Icon::new(body_icon).size(px(14.)))
                .child(body_label),
            cx,
        );
        let choose_type = dropdown_items(body_button, body, BODY_TYPES, {
            let (view, id) = (view.clone(), owner.clone());
            move |body_type, _, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.inputs.remove(&Field::Body(id.clone()));
                    this.change_request(&id, cx, |request| request.body_type = body_type);
                });
            }
        });
        let format = match body {
            BodyType::Text => Some(
                dropdown("text-format", text, TEXT_TYPES, {
                    let (view, id) = (view.clone(), owner.clone());
                    move |format, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.inputs.remove(&Field::Body(id.clone()));
                            this.change_request(&id, cx, |request| request.text_subtype = format);
                        });
                    }
                })
                .into_any_element(),
            ),
            BodyType::Form => Some(
                dropdown("form-format", form, FORM_TYPES, {
                    let id = owner.clone();
                    move |format, _, cx| {
                        let _ = view.update(cx, |this, cx| {
                            this.inputs.remove(&Field::Body(id.clone()));
                            this.change_request(&id, cx, |request| request.form_subtype = format);
                        });
                    }
                })
                .into_any_element(),
            ),
            _ => None,
        };
        let content = match body {
            BodyType::None => column()
                .flex_1()
                .items_center()
                .justify_center()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .child("No body content")
                .into_any_element(),
            BodyType::Binary => {
                let has_file = filename.is_some();
                let remove_id = owner.clone();
                column()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .p_4()
                    .child(Icon::new(IconName::File).text_color(colors.muted_foreground))
                    .child(div().max_w_full().truncate().child(
                        filename.unwrap_or_else(|| "Choose a file to send as the body".into()),
                    ))
                    .child(
                        row()
                            .gap_2()
                            .child(
                                text_button("choose-file")
                                    .label(if has_file {
                                        "Change file…"
                                    } else {
                                        "Choose file…"
                                    })
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.choose_file(owner.clone(), window, cx)
                                    })),
                            )
                            .when(has_file, |row| {
                                row.child(
                                    text_button("remove-file").ghost().label("Remove").on_click(
                                        cx.listener(move |this, _, _, cx| {
                                            this.change_request(&remove_id, cx, |request| {
                                                request.binary_path = None;
                                                request.binary_base64 = None;
                                            });
                                        }),
                                    ),
                                )
                            }),
                    )
                    .into_any_element()
            }
            _ => {
                let hint = match body {
                    BodyType::Graphql => "query { viewer { id } }",
                    BodyType::Form if form == FormFormat::Multipart => {
                        "name=value (one field per line)"
                    }
                    BodyType::Form => "name=value&another=value",
                    _ => match text {
                        TextFormat::Json => "{ \"key\": \"value\" }",
                        TextFormat::Xml => "<root>value</root>",
                        TextFormat::Yaml => "key: value",
                        TextFormat::Raw => "Enter the request body",
                    },
                };
                let editor = self.input_state(Field::Body(owner), hint, window, cx);
                column()
                    .flex_1()
                    .overflow_hidden()
                    .child(
                        Input::new(&editor)
                            .appearance(false)
                            .h_full()
                            .size_full()
                            .p_4()
                            .font_family(cx.theme().mono_font_family.clone())
                            .text_size(px(14.))
                            .line_height(px(22.)),
                    )
                    .into_any_element()
            }
        };
        column()
            .flex_1()
            .overflow_hidden()
            .child(
                toolbar(cx)
                    .gap_3()
                    .py_3()
                    .child(choose_type)
                    .children(format),
            )
            .child(content)
            .into_any_element()
    }

    fn choose_file(&mut self, id: String, window: &Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose binary body".into()),
        });
        cx.spawn_in(window, async move |view, cx| match paths.await {
            Ok(Ok(Some(paths))) => {
                if let Some(path) = paths.into_iter().next() {
                    let _ = view.update(cx, |this, cx| {
                        this.change_request(&id, cx, |request| {
                            request.binary_path = Some(path);
                            request.binary_base64 = None;
                        })
                    });
                }
            }
            Ok(Err(error)) => eprintln!("Could not choose the binary file: {error:#}"),
            _ => {}
        })
        .detach();
    }

    fn auth_tab(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(item) = self.workspace.active_request() else {
            return div().into_any_element();
        };
        let auth = item.request.auth_type;
        let query = item.request.credential("apiKeyLocation") == "query";
        let token_type = match item.request.credential("tokenType") {
            "Token" => 1,
            "JWT" => 2,
            _ => 0,
        };
        let colors = cx.theme().colors;
        let view = cx.weak_entity();
        let owner = id.to_owned();
        let auth_type = dropdown("auth-type", auth, AUTH_TYPES, {
            let (view, id) = (view.clone(), owner.clone());
            move |auth_type, _, cx| {
                let _ = view.update(cx, |this, cx| {
                    this.change_request(&id, cx, |request| request.auth_type = auth_type);
                });
            }
        });
        let fields: &[(&str, &str)] = match auth {
            AuthType::Basic => &[("username", "Username"), ("password", "Password")],
            AuthType::Bearer => &[("token", "Token")],
            AuthType::OAuth2 => &[
                ("accessToken", "Access Token"),
                ("scope", "Scope"),
                ("authUrl", "Authorization URL"),
                ("tokenUrl", "Token URL"),
                ("clientId", "Client ID"),
                ("clientSecret", "Client Secret"),
            ],
            AuthType::ApiKey => &[("apiKeyName", "Key name"), ("apiKey", "API key")],
            AuthType::Custom => &[
                ("customKey", "Header name"),
                ("customValue", "Header value"),
            ],
            AuthType::None | AuthType::Inherit => &[],
        };
        let mut form = column().w_full().max_w(px(448.)).gap_5();
        for &(key, label) in fields {
            let state = self.input_state(Field::Credential(owner.clone(), key), label, window, cx);
            let masked = matches!(
                key,
                "password" | "token" | "accessToken" | "apiKey" | "clientSecret"
            );
            form = form.child(
                column()
                    .gap_2()
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(label))
                    .child(
                        Input::new(&state)
                            .small()
                            .h_9()
                            .when(masked, |input| input.mask_toggle()),
                    ),
            );
        }
        if auth == AuthType::ApiKey {
            form = form.child(row().gap_3().child("Add to").child(dropdown(
                "api-key-location",
                query,
                &[(false, "Header"), (true, "Query parameter")],
                move |query, _, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.change_request(&owner, cx, |request| {
                            request.credentials.insert(
                                "apiKeyLocation".into(),
                                if query { "query" } else { "header" }.into(),
                            );
                        });
                    });
                },
            )));
        } else if matches!(auth, AuthType::Bearer | AuthType::OAuth2) {
            const TOKEN_TYPES: &[&str] = &["Bearer", "Token", "JWT"];
            form = form.child(row().gap_3().child("Token type").child(dropdown(
                "token-type",
                token_type,
                &[(0, "Bearer"), (1, "Token"), (2, "JWT")],
                move |index, _, cx| {
                    let _ = view.update(cx, |this, cx| {
                        this.change_request(&owner, cx, |request| {
                            request
                                .credentials
                                .insert("tokenType".into(), TOKEN_TYPES[index].into());
                        });
                    });
                },
            )));
        }
        column()
            .flex_1()
            .overflow_hidden()
            .child(
                toolbar(cx)
                    .gap_2()
                    .py_3()
                    .child(
                        div()
                            .text_xs()
                            .text_color(colors.muted_foreground)
                            .font_weight(FontWeight::MEDIUM)
                            .child("TYPE"),
                    )
                    .child(auth_type),
            )
            .child(if fields.is_empty() {
                let title = if auth == AuthType::Inherit {
                    "No parent auth configured"
                } else {
                    "No authentication required"
                };
                empty(IconName::CircleCheck, title, "", cx).into_any_element()
            } else {
                column()
                    .id("auth-fields")
                    .flex_1()
                    .overflow_y_scroll()
                    .items_center()
                    .p_6()
                    .child(form)
                    .into_any_element()
            })
            .into_any_element()
    }
}
