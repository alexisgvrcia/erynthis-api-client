mod appearance;
mod controls;
mod dialogs;
mod environments;
mod fields;
mod history;
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
mod html_preview;
mod request;
mod response;
mod settings;
mod sidebar;

use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use gpui::{prelude::*, *};
use gpui_component::{
    ActiveTheme, Disableable, Icon, IconName, Root, Sizable, Theme, ThemeMode, TitleBar, WindowExt,
    button::{Button, ButtonCustomVariant, ButtonVariants},
    input::InputState,
    menu::PopupMenuItem,
    tab::{Tab, TabBar},
};

use crate::{
    http,
    storage::Storage,
    workspace::{Appearance, HistoryItem, Workspace},
};
use appearance::apply_appearance;
use controls::{
    CopyButton, PreviewDropdown, column, delete_button, dropdown, dropdown_items, empty,
    icon_action, icon_button, outline_icon, panel_tabs, row, selector, text_button, toolbar,
};
use fields::{Field, InputField};
use response::BodyView;

actions!(
    erynthis,
    [
        NewRequest,
        SendRequest,
        OpenSettings,
        Quit,
        AcceptModal,
        DismissModal
    ]
);

pub fn init() {
    use gpui_component::highlighter::LanguageRegistry;

    let registry = LanguageRegistry::singleton();
    if let Some(mut json) = registry.language("json") {
        json.highlights = json
            .highlights
            .replace("(escape_sequence) @string.escape", "")
            .into();
        registry.register("json", &json);
    }
}

const RELEASES: &str = "https://github.com/alexisgvrcia/erynthis-api-client/releases/latest";
const GRIP_WIDTH: f32 = 8.0;
const WORKSPACE_MIN_WIDTH: f32 = 310.0;
const REQUEST_MIN: f32 = 328.0;
const RESPONSE_MIN: f32 = 280.0;
const SPLIT_MIN: f32 = 620.0;

#[derive(Clone, Copy, PartialEq)]
enum Divider {
    Sidebar,
    Editor,
}

impl Divider {
    fn grip(self, cx: &App) -> impl IntoElement {
        let theme = cx.theme().colors;
        let id = match self {
            Self::Sidebar => "sidebar-grip",
            Self::Editor => "editor-grip",
        };
        div()
            .id(id)
            .group(id)
            .flex()
            .justify_center()
            .w(px(GRIP_WIDTH))
            .h_full()
            .flex_shrink_0()
            .occlude()
            .cursor_col_resize()
            .on_drag(self, |divider, _, _, cx| cx.new(|_| *divider))
            .child(
                div()
                    .h_full()
                    .w(px(2.))
                    .when(self == Self::Editor, |line| {
                        line.bg(theme.border.opacity(0.55))
                    })
                    .group_hover(id, |line| line.bg(theme.primary.opacity(0.65)))
                    .group_drag_over::<Divider>(id, |line| line.bg(theme.primary)),
            )
    }
}

impl Render for Divider {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

#[derive(Default)]
enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    Current,
    Available(String),
    Failed,
}

pub struct ClientView {
    workspace: Workspace,
    storage: Option<Arc<Storage>>,
    storage_error: Option<String>,
    save_task: Option<Task<()>>,
    revision: u64,
    focus: FocusHandle,
    inputs: HashMap<Field, InputField>,
    pending: HashSet<String>,
    settings_window: Option<WindowHandle<Root>>,
    modals: Vec<dialogs::Modal>,
    edited_environment: Option<String>,
    body_view: BodyView,
    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
    html_preview: Option<html_preview::Session>,
    response_editor: Option<(String, BodyView, Entity<InputState>)>,
    narrow_response: bool,
    update_status: UpdateStatus,
    logo: Arc<Image>,
}

impl ClientView {
    pub fn new(
        storage: anyhow::Result<(Storage, Workspace)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (storage, workspace, storage_error) = match storage {
            Ok((storage, workspace)) => (Some(Arc::new(storage)), workspace, None),
            Err(error) => (None, Workspace::default(), Some(format!("{error:#}"))),
        };
        let focus = cx.focus_handle();
        focus.focus(window);
        apply_appearance(&workspace.settings, window, cx);
        cx.observe_window_appearance(window, |this, window, cx| {
            if this.workspace.settings.theme == Appearance::System {
                apply_appearance(&this.workspace.settings, window, cx);
            }
        })
        .detach();

        let view = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            view.update(cx, |this, cx| this.can_close(window, cx))
                .unwrap_or(true)
        });
        cx.on_app_quit(|this, _| {
            if let Err(error) = this.flush() {
                eprintln!("{error:#}");
            }
            async {}
        })
        .detach();

        let mut view = Self {
            workspace,
            storage,
            storage_error,
            save_task: None,
            revision: 0,
            focus,
            inputs: HashMap::new(),
            pending: HashSet::new(),
            settings_window: None,
            modals: Vec::new(),
            edited_environment: None,
            body_view: BodyView::Pretty,
            #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
            html_preview: None,
            response_editor: None,
            narrow_response: false,
            update_status: UpdateStatus::default(),
            logo: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../../assets/icon.png").to_vec(),
            )),
        };
        if view.workspace.settings.check_for_updates {
            view.check_updates(cx);
        }
        view
    }

    fn flush(&self) -> anyhow::Result<()> {
        if let Some(storage) = &self.storage {
            storage.save(self.revision, &self.workspace)?;
        }
        Ok(())
    }

    fn check_updates(&mut self, cx: &mut Context<Self>) {
        if matches!(self.update_status, UpdateStatus::Checking) {
            return;
        }
        self.update_status = UpdateStatus::Checking;
        cx.notify();
        let task = cx
            .background_executor()
            .spawn(async { http::latest_release() });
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

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.revision += 1;
        if let Some(storage) = self.storage.clone() {
            let revision = self.revision;
            self.save_task = Some(cx.spawn(async move |view, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let Ok(workspace) = view.read_with(cx, |this, _| this.workspace.clone()) else {
                    return;
                };
                let error = cx
                    .background_executor()
                    .spawn(async move { storage.save(revision, &workspace).err() })
                    .await;
                let _ = view.update(cx, |this, cx| {
                    this.storage_error = error.map(|error| format!("{error:#}"));
                    cx.notify();
                });
            }));
        }
        cx.notify();
    }

    fn change_request(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut crate::workspace::Request),
    ) {
        if let Some(item) = self.workspace.request_mut(id) {
            change(&mut item.request);
            self.changed(cx);
        }
    }

    fn create_request(
        &mut self,
        folder: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = self.workspace.create_request(folder);
        self.inputs.clear();
        self.narrow_response = false;
        self.input_state(Field::Url(id), request::URL_HINT, window, cx)
            .focus_handle(cx)
            .focus(window);
        self.changed(cx);
    }

    fn select_request(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.workspace.active_request_id.as_deref() != Some(id) {
            self.workspace.active_request_id = Some(id.to_owned());
            self.inputs.clear();
            self.narrow_response = false;
            self.changed(cx);
        }
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        let Some(item) = self.workspace.active_request() else {
            return;
        };
        if item.request.url.trim().is_empty() {
            return;
        }
        let id = item.id.clone();
        if !self.pending.insert(id.clone()) {
            return;
        }
        let request = item.request.clone();
        let variables = self.workspace.variables();
        self.narrow_response = true;
        cx.notify();
        let job = cx
            .background_executor()
            .spawn(async move { HistoryItem::new(http::execute(request, variables)) });
        cx.spawn(async move |view, cx| {
            let result = job.await;
            let _ = view.update(cx, |this, cx| {
                this.pending.remove(&id);
                if let Some(item) = this.workspace.request_mut(&id) {
                    item.selected_response_id = Some(result.id.clone());
                    item.responses.insert(0, result);
                    this.changed(cx);
                }
            });
        })
        .detach();
    }

    fn workspace_panel(
        &mut self,
        width: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.workspace.active_request().is_none() {
            return self.welcome(cx).into_any_element();
        }
        if width < SPLIT_MIN {
            return column()
                .size_full()
                .child(
                    TabBar::new("compact-tabs")
                        .underline()
                        .px_3()
                        .selected_index(usize::from(self.narrow_response))
                        .child(Tab::new().label("Request"))
                        .child(Tab::new().label("Response"))
                        .on_click(cx.listener(|this, index: &usize, _, cx| {
                            this.narrow_response = *index == 1;
                            cx.notify();
                        })),
                )
                .child(if self.narrow_response {
                    self.response_panel(window, cx)
                } else {
                    self.request_panel(window, cx)
                })
                .into_any_element();
        }
        let available = width - GRIP_WIDTH;
        let request_width = (available * self.workspace.drag_scale / 100.0)
            .clamp(REQUEST_MIN, available - RESPONSE_MIN);
        let request = self.request_panel(window, cx);
        let response = self.response_panel(window, cx);
        row()
            .size_full()
            .child(
                div()
                    .w(px(request_width))
                    .h_full()
                    .flex_shrink_0()
                    .child(request),
            )
            .child(Divider::Editor.grip(cx))
            .child(column().flex_1().h_full().child(response))
            .on_drag_move(
                cx.listener(move |this, event: &DragMoveEvent<Divider>, _, cx| {
                    if *event.drag(cx) == Divider::Editor {
                        let x = f32::from(event.event.position.x - event.bounds.left())
                            - GRIP_WIDTH / 2.;
                        let width = x.clamp(REQUEST_MIN, available - RESPONSE_MIN);
                        if width != request_width {
                            this.workspace.drag_scale = width / available * 100.;
                            this.changed(cx);
                        }
                    }
                }),
            )
            .into_any_element()
    }

    fn welcome(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().colors;
        let shortcut = |key: &str| {
            div()
                .flex()
                .items_center()
                .h_6()
                .px_1p5()
                .rounded(px(4.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.muted_foreground.opacity(0.2))
                .font_family(cx.theme().mono_font_family.clone())
                .font_weight(FontWeight::SEMIBOLD)
                .child(if cfg!(target_os = "macos") {
                    format!("⌘ + {key}")
                } else {
                    format!("Ctrl + {key}")
                })
        };
        column().size_full().items_center().justify_center().child(
            column()
                .w_full()
                .max_w(px(384.))
                .items_center()
                .p_6()
                .text_center()
                .child(img(self.logo.clone()).size(px(56.)).mb_4())
                .child(
                    div()
                        .mb_1()
                        .text_xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Erynthis API Client"),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child("A focused workspace for building and testing HTTP requests."),
                )
                .child(
                    column()
                        .w_full()
                        .mt_8()
                        .pt_5()
                        .gap_2p5()
                        .border_t_1()
                        .border_color(theme.border.opacity(0.7))
                        .text_xs()
                        .text_color(theme.muted_foreground)
                        .child(
                            row()
                                .justify_between()
                                .child(
                                    Button::new("welcome-new")
                                        .xsmall()
                                        .ghost()
                                        .p_0()
                                        .border_0()
                                        .h_6()
                                        .cursor_pointer()
                                        .text_color(theme.muted_foreground)
                                        .label("New Request")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.create_request(None, window, cx)
                                        })),
                                )
                                .child(shortcut("N")),
                        )
                        .child(
                            row()
                                .justify_between()
                                .child("Send Request")
                                .child(shortcut("↵")),
                        ),
                ),
        )
    }
}

impl Render for ClientView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().colors;
        let width = f32::from(window.viewport_size().width);
        let modals = self.modal_layers(window, cx);
        let gutters = 16.0 + GRIP_WIDTH;
        let sidebar_max = (width - gutters - WORKSPACE_MIN_WIDTH).clamp(200.0, 500.0);
        let sidebar_width = self.workspace.sidebar_width.clamp(200.0, sidebar_max);
        let workspace_width = width - sidebar_width - gutters - 2.0;
        let sidebar = self.sidebar(cx);
        #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
        if let Some(preview) = &mut self.html_preview {
            preview.rendered = false;
        }
        let workspace = self.workspace_panel(workspace_width, window, cx);
        #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
        if let Some(preview) = &self.html_preview {
            let selected = self
                .workspace
                .active_request()
                .and_then(|request| request.selected_response());
            if selected.is_none_or(|item| item.id != preview.id) {
                self.html_preview = None;
            } else if !preview.rendered {
                preview.hide(cx, window);
            } else if workspace_width >= SPLIT_MIN {
                self.narrow_response = true;
            }
        }
        let title = div()
            .relative()
            .flex_shrink_0()
            .child(
                TitleBar::new().h_9().border_0().child(
                    row().size_full().justify_end().pr_3().child(
                        icon_button("settings", IconName::Settings, "Settings")
                            .text_color(theme.muted_foreground)
                            .on_click(cx.listener(|this, _, _, cx| this.open_settings(cx))),
                    ),
                ),
            )
            .child(
                row()
                    .absolute()
                    .inset_0()
                    .justify_center()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Erynthis"),
            );
        column()
            .id("erynthis")
            .key_context("Erynthis")
            .track_focus(&self.focus)
            .text_size(px(13.))
            .bg(theme.secondary)
            .size_full()
            .on_action(cx.listener(|this, _: &NewRequest, window, cx| {
                if this.modals.is_empty() {
                    this.create_request(None, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SendRequest, _, cx| {
                if this.modals.is_empty() {
                    this.send(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| {
                if this.modals.is_empty() {
                    this.open_settings(cx);
                }
            }))
            .child(title)
            .child(
                div().flex_1().min_h_0().px_2().pb_2().child(
                    div()
                        .id("sidebar-split")
                        .flex()
                        .size_full()
                        .child(div().w(px(sidebar_width)).flex_shrink_0().child(sidebar))
                        .child(Divider::Sidebar.grip(cx))
                        .child(
                            column()
                                .flex_1()
                                .min_w(px(WORKSPACE_MIN_WIDTH))
                                .overflow_hidden()
                                .border_1()
                                .border_color(theme.border)
                                .rounded(px(12.))
                                .bg(theme.background)
                                .shadow_xs()
                                .child(workspace),
                        )
                        .on_drag_move(cx.listener(
                            move |this, event: &DragMoveEvent<Divider>, _, cx| {
                                if *event.drag(cx) != Divider::Sidebar {
                                    return;
                                }
                                let width =
                                    f32::from(event.event.position.x - event.bounds.origin.x)
                                        - GRIP_WIDTH / 2.0;
                                let width = width.clamp(200., sidebar_max);
                                if width != this.workspace.sidebar_width {
                                    this.workspace.sidebar_width = width;
                                    this.changed(cx);
                                }
                            },
                        )),
                ),
            )
            .when_some(self.storage_error.clone(), |root, error| {
                root.child(
                    div()
                        .px_4()
                        .pb_2()
                        .text_xs()
                        .text_color(theme.danger)
                        .child(format!("Workspace storage: {error}")),
                )
            })
            .children(modals)
    }
}
