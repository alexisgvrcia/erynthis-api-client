use gpui_component::{
    checkbox::Checkbox,
    input::{Input, InputEvent},
};

use super::*;
use crate::workspace::{BodyType, Entry, TextFormat};

#[derive(Clone, Eq, Hash, PartialEq)]
pub(super) enum Rows {
    Headers(String),
    Params(String),
    Variables(Option<String>),
}

impl Rows {
    fn entries<'a>(&self, workspace: &'a Workspace) -> Option<&'a [Entry]> {
        match self {
            Self::Headers(id) => Some(&workspace.request(id)?.request.headers),
            Self::Params(id) => Some(&workspace.request(id)?.request.params),
            Self::Variables(Some(id)) => Some(&workspace.environment(id)?.variables),
            Self::Variables(None) => Some(&workspace.global_variables),
        }
    }

    fn entries_mut<'a>(&self, workspace: &'a mut Workspace) -> Option<&'a mut Vec<Entry>> {
        match self {
            Self::Headers(id) => Some(&mut workspace.request_mut(id)?.request.headers),
            Self::Params(id) => Some(&mut workspace.request_mut(id)?.request.params),
            Self::Variables(Some(id)) => Some(&mut workspace.environment_mut(id)?.variables),
            Self::Variables(None) => Some(&mut workspace.global_variables),
        }
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) enum Cell {
    Name,
    Value,
}

#[derive(Clone, Eq, Hash, PartialEq)]
pub(super) enum Field {
    Url(String),
    Body(String),
    Credential(String, &'static str),
    Row(Rows, String, Cell),
}

impl Field {
    fn value<'a>(&self, workspace: &'a Workspace) -> Option<&'a str> {
        match self {
            Self::Url(id) => Some(&workspace.request(id)?.request.url),
            Self::Body(id) => Some(&workspace.request(id)?.request.body),
            Self::Credential(id, key) => Some(workspace.request(id)?.request.credential(key)),
            Self::Row(rows, id, cell) => {
                let entry = rows
                    .entries(workspace)?
                    .iter()
                    .find(|entry| entry.id == *id)?;
                Some(match cell {
                    Cell::Name => &entry.key,
                    Cell::Value => &entry.value,
                })
            }
        }
    }

    fn set(&self, workspace: &mut Workspace, value: String) -> Option<()> {
        match self {
            Self::Url(id) => workspace.request_mut(id)?.request.url = value,
            Self::Body(id) => workspace.request_mut(id)?.request.body = value,
            Self::Credential(id, key) => {
                workspace
                    .request_mut(id)?
                    .request
                    .credentials
                    .insert((*key).into(), value);
            }
            Self::Row(rows, id, cell) => {
                let entry = rows
                    .entries_mut(workspace)?
                    .iter_mut()
                    .find(|entry| entry.id == *id)?;
                let was_empty = entry.is_empty();
                match cell {
                    Cell::Name => entry.key = value,
                    Cell::Value => entry.value = value,
                }
                entry.enabled |= was_empty && !entry.is_empty();
            }
        }
        Some(())
    }
}

pub(super) struct InputField {
    state: Entity<InputState>,
    _subscription: Subscription,
}

impl ClientView {
    pub(super) fn input_state(
        &mut self,
        field: Field,
        placeholder: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        if let Some(input) = self.inputs.get(&field) {
            return input.state.clone();
        }
        let value = field.value(&self.workspace).unwrap_or("").to_owned();
        let state = cx.new(|cx| {
            let state = InputState::new(window, cx).placeholder(placeholder);
            let state = match &field {
                Field::Body(id) => {
                    let json = self.workspace.request(id).is_some_and(|item| {
                        item.request.body_type == BodyType::Text
                            && item.request.text_subtype == TextFormat::Json
                    });
                    state
                        .code_editor(if json { "json" } else { "text" })
                        .line_number(false)
                }
                Field::Credential(
                    _,
                    "password" | "token" | "accessToken" | "apiKey" | "clientSecret",
                ) => state.masked(true),
                _ => state,
            };
            state.default_value(value)
        });
        let subscription = cx.subscribe_in(&state, window, {
            let field = field.clone();
            move |this, state, event, _, cx| match event {
                InputEvent::Change => {
                    if field
                        .set(&mut this.workspace, state.read(cx).value().to_string())
                        .is_some()
                    {
                        this.changed(cx);
                    }
                }
                InputEvent::PressEnter { .. } if matches!(field, Field::Url(_)) => this.send(cx),
                _ => {}
            }
        });
        self.inputs.insert(
            field,
            InputField {
                state: state.clone(),
                _subscription: subscription,
            },
        );
        state
    }

    pub(super) fn entries_panel(
        &mut self,
        rows: Rows,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let entries = rows
            .entries_mut(&mut self.workspace)
            .into_iter()
            .flat_map(|entries| {
                if entries.last().is_none_or(|entry| !entry.is_empty()) {
                    entries.push(Entry {
                        enabled: false,
                        ..Entry::new()
                    });
                }
                let last = entries.len() - 1;
                entries.iter().enumerate().map(move |(index, entry)| {
                    (
                        entry.id.clone(),
                        entry.enabled,
                        index == last && entry.is_empty(),
                    )
                })
            })
            .collect::<Vec<_>>();
        let theme = cx.theme().colors;
        let variables = matches!(rows, Rows::Variables(_));
        let font = cx.theme().mono_font_family.clone();
        let (name_hint, value_hint) = match rows {
            Rows::Headers(_) => ("Header name", "Header value"),
            Rows::Params(_) => ("Parameter name", "Parameter value"),
            Rows::Variables(_) => ("VAR_NAME", "value"),
        };
        let mut list = column()
            .id("entries-scroll")
            .flex_1()
            .overflow_y_scroll()
            .px_3();
        for (id, enabled, draft) in entries {
            let key = self.input_state(
                Field::Row(rows.clone(), id.clone(), Cell::Name),
                name_hint,
                window,
                cx,
            );
            let value = self.input_state(
                Field::Row(rows.clone(), id.clone(), Cell::Value),
                value_hint,
                window,
                cx,
            );
            let input = |state: &Entity<InputState>| {
                let focused = state.focus_handle(cx).is_focused(window);
                Input::new(state)
                    .small()
                    .appearance(false)
                    .h(px(27.))
                    .px_1()
                    .border_1()
                    .border_color(if focused {
                        theme.ring
                    } else {
                        transparent_black()
                    })
                    .when(!variables, |input| input.font_family(font.clone()))
            };
            list = list.child(
                row()
                    .id(SharedString::from(id.clone()))
                    .gap_1()
                    .h(px(40.))
                    .flex_shrink_0()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        row()
                            .w(px(27.))
                            .child(Checkbox::new("enabled").checked(enabled).on_click(
                                cx.listener({
                                    let (rows, id) = (rows.clone(), id.clone());
                                    move |this, checked: &bool, _, cx| {
                                        if let Some(entry) = rows
                                            .entries_mut(&mut this.workspace)
                                            .and_then(|entries| {
                                                entries.iter_mut().find(|entry| entry.id == id)
                                            })
                                        {
                                            entry.enabled = *checked;
                                            this.changed(cx);
                                        }
                                    }
                                }),
                            )),
                    )
                    .child(div().flex_1().min_w_0().child(input(&key)))
                    .when(!variables, |row| {
                        row.child(separator(":").text_color(theme.muted_foreground))
                    })
                    .child(div().flex_1().min_w_0().child(input(&value)))
                    .child(row().w(px(27.)).when(!draft, |row| {
                        row.child(
                            icon_button("remove", IconName::Close, "Remove row").on_click(
                                cx.listener({
                                    let rows = rows.clone();
                                    move |this, _, _, cx| {
                                        if let Some(entries) = rows.entries_mut(&mut this.workspace)
                                        {
                                            entries.retain(|entry| entry.id != id);
                                            this.inputs.remove(&Field::Row(
                                                rows.clone(),
                                                id.clone(),
                                                Cell::Name,
                                            ));
                                            this.inputs.remove(&Field::Row(
                                                rows.clone(),
                                                id.clone(),
                                                Cell::Value,
                                            ));
                                            this.changed(cx);
                                        }
                                    }
                                }),
                            ),
                        )
                    })),
            );
        }
        let preview = match &rows {
            Rows::Params(id) => self
                .workspace
                .request(id)
                .map(|item| generated_url(&item.request, cx)),
            _ => None,
        };
        column()
            .flex_1()
            .child(
                row()
                    .mx_3()
                    .h(px(33.))
                    .flex_shrink_0()
                    .gap_1()
                    .border_b_1()
                    .border_color(theme.border)
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .font_weight(FontWeight::MEDIUM)
                    .child(div().w(px(27.)))
                    .child(
                        div()
                            .flex_1()
                            .child(if variables { "Variable" } else { "Name" }),
                    )
                    .when(!variables, |row| row.child(separator("")))
                    .child(div().flex_1().child("Value"))
                    .child(div().w(px(27.))),
            )
            .child(list)
            .children(preview)
    }
}

fn separator(text: &'static str) -> Div {
    row()
        .w(px(20.))
        .flex_shrink_0()
        .justify_center()
        .child(text)
}

fn generated_url(request: &crate::workspace::Request, cx: &App) -> impl IntoElement + use<> {
    let url = http::url_with_params(request, str::to_owned);
    let theme = cx.theme().colors;
    let empty = url.is_empty();
    let label = if empty {
        "Enter a URL to see the query string".into()
    } else {
        url.clone()
    };
    column()
        .flex_shrink_0()
        .gap_2()
        .border_t_1()
        .border_color(theme.border)
        .px_4()
        .py_3()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.muted_foreground)
                .child("Generated URL"),
        )
        .child(
            row()
                .gap_2()
                .justify_between()
                .border_1()
                .border_color(theme.border)
                .rounded(px(6.))
                .px_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .font_family(cx.theme().mono_font_family.clone())
                        .when(empty, |label| label.text_color(theme.muted_foreground))
                        .child(label),
                )
                .child(
                    icon_button("copy-generated-url", IconName::Copy, "Copy generated URL")
                        .disabled(empty)
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(url.clone()))
                        }),
                ),
        )
}
