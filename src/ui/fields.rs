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
    fn entries<'a>(&self, workspace: &'a Workspace) -> Option<&'a Vec<Entry>> {
        let request = |id: &str| workspace.requests.iter().find(|item| item.id == id);
        match self {
            Self::Headers(id) => Some(&request(id)?.request.headers),
            Self::Params(id) => Some(&request(id)?.request.params),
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

#[derive(Clone, Eq, Hash, PartialEq)]
pub(super) enum Field {
    Url(String),
    Body(String),
    Credential(String, &'static str),
    Row(Rows, String, bool),
}

impl Field {
    fn value<'a>(&self, workspace: &'a Workspace) -> Option<&'a str> {
        let request = |id: &str| workspace.requests.iter().find(|item| item.id == id);
        match self {
            Self::Url(id) => Some(&request(id)?.request.url),
            Self::Body(id) => Some(&request(id)?.request.body),
            Self::Credential(id, key) => Some(request(id)?.request.credential(key)),
            Self::Row(rows, id, is_value) => {
                let entry = rows
                    .entries(workspace)?
                    .iter()
                    .find(|entry| entry.id == *id)?;
                Some(if *is_value { &entry.value } else { &entry.key })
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
            Self::Row(rows, id, is_value) => {
                let entry = rows
                    .entries_mut(workspace)?
                    .iter_mut()
                    .find(|entry| entry.id == *id)?;
                if *is_value {
                    entry.value = value;
                } else {
                    entry.key = value;
                }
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
                    let json = self
                        .workspace
                        .requests
                        .iter()
                        .find(|item| item.id == *id)
                        .is_some_and(|item| {
                            item.request.body_type == BodyType::Text
                                && item.request.text_subtype == TextFormat::Json
                        });
                    state
                        .code_editor(if json { "json" } else { "text" })
                        .line_number(false)
                }
                Field::Credential(_, "password" | "token" | "accessToken" | "apiKey") => {
                    state.masked(true)
                }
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
        key_label: &'static str,
        help: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let entries = rows
            .entries(&self.workspace)
            .into_iter()
            .flatten()
            .map(|entry| (entry.id.clone(), entry.enabled))
            .collect::<Vec<_>>();
        let theme = cx.theme().colors;
        let add = Button::new("add-entry")
            .small()
            .icon(IconName::Plus)
            .label("Add")
            .on_click(cx.listener({
                let rows = rows.clone();
                move |this, _, window, cx| {
                    if let Some(entries) = rows.entries_mut(&mut this.workspace) {
                        let entry = Entry::new();
                        let key = Field::Row(rows.clone(), entry.id.clone(), false);
                        entries.push(entry);
                        this.input_state(key, key_label, window, cx)
                            .focus_handle(cx)
                            .focus(window);
                        this.changed(cx);
                    }
                }
            }));
        let mut list = column()
            .id("entries-scroll")
            .flex_1()
            .overflow_y_scroll()
            .gap_2()
            .p_3();
        for (id, enabled) in entries {
            let key = self.input_state(
                Field::Row(rows.clone(), id.clone(), false),
                key_label,
                window,
                cx,
            );
            let value = self.input_state(
                Field::Row(rows.clone(), id.clone(), true),
                "Value",
                window,
                cx,
            );
            list = list.child(
                row()
                    .id(SharedString::from(id.clone()))
                    .gap_2()
                    .child(
                        Checkbox::new("enabled")
                            .checked(enabled)
                            .on_click(cx.listener({
                                let (rows, id) = (rows.clone(), id.clone());
                                move |this, checked: &bool, _, cx| {
                                    if let Some(entry) =
                                        rows.entries_mut(&mut this.workspace).and_then(|entries| {
                                            entries.iter_mut().find(|entry| entry.id == id)
                                        })
                                    {
                                        entry.enabled = *checked;
                                        this.changed(cx);
                                    }
                                }
                            })),
                    )
                    .child(div().flex_1().min_w_0().child(Input::new(&key).small()))
                    .child(div().flex_1().min_w_0().child(Input::new(&value).small()))
                    .child(
                        icon_button("remove", IconName::Close, "Remove row").on_click(cx.listener(
                            {
                                let rows = rows.clone();
                                move |this, _, _, cx| {
                                    if let Some(entries) = rows.entries_mut(&mut this.workspace) {
                                        entries.retain(|entry| entry.id != id);
                                        this.inputs.remove(&Field::Row(
                                            rows.clone(),
                                            id.clone(),
                                            false,
                                        ));
                                        this.inputs.remove(&Field::Row(
                                            rows.clone(),
                                            id.clone(),
                                            true,
                                        ));
                                        this.changed(cx);
                                    }
                                }
                            },
                        )),
                    ),
            );
        }
        column()
            .flex_1()
            .child(
                row()
                    .justify_between()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(theme.border)
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.muted_foreground)
                            .child(help),
                    )
                    .child(add),
            )
            .child(list)
    }
}
