mod appearance;
mod dialogs;
mod fields;
mod request;
mod response;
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
    button::{Button, ButtonVariants},
    input::InputState,
    menu::{DropdownMenu, PopupMenuItem},
    resizable::{ResizableState, h_resizable, resizable_panel},
    tab::{Tab, TabBar},
};

use crate::{
    http,
    storage::Storage,
    workspace::{Appearance, HistoryItem, Workspace},
};
use appearance::apply_appearance;
use fields::{Field, InputField};
use response::BodyView;

actions!(erynthis, [NewRequest, SendRequest, OpenSettings, Quit]);

const RELEASES: &str = "https://github.com/alexisgvrcia/erynthis-api-client/releases/latest";

#[derive(Clone, Copy, Eq, PartialEq)]
enum Page {
    Requests,
    Environments,
    Settings,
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
    page: Page,
    edited_environment: Option<String>,
    body_view: BodyView,
    response_editor: Option<(String, BodyView, Entity<InputState>)>,
    copied_response: Option<(String, BodyView)>,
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
            view.update(cx, |this, cx| {
                let Err(error) = this.flush() else {
                    return true;
                };
                this.storage_error = Some(format!("{error:#}"));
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
            })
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
            page: Page::Requests,
            edited_environment: None,
            body_view: BodyView::Pretty,
            response_editor: None,
            copied_response: None,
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

    fn show_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        if page != self.page {
            self.inputs.clear();
            self.page = page;
            self.focus.focus(window);
        }
        cx.notify();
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
        self.show_page(Page::Requests, window, cx);
        self.input_state(Field::Url(id), request::URL_HINT, window, cx)
            .focus_handle(cx)
            .focus(window);
        self.changed(cx);
    }

    fn select_request(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.active_request_id.as_deref() != Some(id) {
            self.workspace.active_request_id = Some(id.to_owned());
            self.inputs.clear();
            self.narrow_response = false;
            self.changed(cx);
        }
        self.show_page(Page::Requests, window, cx);
    }

    fn send(&mut self, cx: &mut Context<Self>) {
        let Some(item) = self.workspace.active_request() else {
            return;
        };
        if self.page != Page::Requests || item.request.url.trim().is_empty() {
            return;
        }
        let id = item.id.clone();
        if !self.pending.insert(id.clone()) {
            return;
        }
        let request = item.request.clone();
        let variables = self.workspace.variables();
        self.narrow_response = true;
        self.copied_response = None;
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
        match self.page {
            Page::Environments => return self.environments(window, cx).into_any_element(),
            Page::Settings => return self.settings(cx).into_any_element(),
            Page::Requests => {}
        }
        if self.workspace.active_request().is_none() {
            return self.welcome(cx).into_any_element();
        }
        if width < 620.0 {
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
        let request_width = (width * self.workspace.drag_scale.clamp(30.0, 75.0) / 100.0)
            .clamp(328.0, width - 280.0);
        let request = self.request_panel(window, cx);
        let response = self.response_panel(window, cx);
        h_resizable("editor-split")
            .child(
                resizable_panel()
                    .size(px(request_width))
                    .size_range(px(328.)..Pixels::MAX)
                    .child(request),
            )
            .child(
                resizable_panel()
                    .size_range(px(280.)..Pixels::MAX)
                    .child(response),
            )
            .on_resize(cx.listener(|this, state: &Entity<ResizableState>, _, cx| {
                let sizes = state.read(cx).sizes();
                if let [request, response] = sizes.as_slice() {
                    let total = f32::from(*request + *response);
                    if total > 0.0 {
                        this.workspace.drag_scale = f32::from(*request) / total * 100.0;
                        this.changed(cx);
                    }
                }
            }))
            .into_any_element()
    }

    fn welcome(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let command = if cfg!(target_os = "macos") {
            "⌘"
        } else {
            "Ctrl+"
        };
        column()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .px_6()
            .child(img(self.logo.clone()).size(px(56.)).mb_2())
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Erynthis API Client"),
            )
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child("A focused workspace for building and testing HTTP requests."),
            )
            .child(
                Button::new("welcome-new")
                    .primary()
                    .mt_4()
                    .label("New request")
                    .on_click(
                        cx.listener(|this, _, window, cx| this.create_request(None, window, cx)),
                    ),
            )
            .child(
                div()
                    .mt_2()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(format!(
                        "{command}N  New request    ·    {command}Enter  Send request"
                    )),
            )
    }
}

impl Render for ClientView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().colors;
        let width = f32::from(window.viewport_size().width);
        let sidebar_width = self.workspace.sidebar_width.clamp(190.0, 440.0);
        let sidebar = self.sidebar(cx);
        let workspace = self.workspace_panel(width - sidebar_width - 16.0, window, cx);
        let title = TitleBar::new().bg(theme.background).border_0().child(
            row()
                .relative()
                .size_full()
                .child(
                    row()
                        .absolute()
                        .inset_0()
                        .justify_center()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Erynthis"),
                )
                .child(
                    icon_button("settings", IconName::Settings, "Settings")
                        .ml_auto()
                        .mr_2()
                        .on_click(cx.listener(|this, _, window, cx| {
                            let page = if this.page == Page::Settings {
                                Page::Requests
                            } else {
                                Page::Settings
                            };
                            this.show_page(page, window, cx);
                        })),
                ),
        );
        column()
            .id("erynthis")
            .key_context("Erynthis")
            .track_focus(&self.focus)
            .text_size(px(13.))
            .bg(theme.background)
            .size_full()
            .on_action(cx.listener(|this, _: &NewRequest, window, cx| {
                if !window.has_active_dialog(cx) {
                    this.create_request(None, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SendRequest, window, cx| {
                if !window.has_active_dialog(cx) {
                    this.send(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenSettings, window, cx| {
                if !window.has_active_dialog(cx) {
                    this.show_page(Page::Settings, window, cx);
                }
            }))
            .child(title)
            .child(
                div().flex_1().min_h_0().px_2().pb_2().child(
                    h_resizable("sidebar-split")
                        .child(
                            resizable_panel()
                                .size(px(sidebar_width))
                                .size_range(px(190.)..px(440.))
                                .child(sidebar),
                        )
                        .child(
                            resizable_panel().size_range(px(310.)..Pixels::MAX).child(
                                column()
                                    .size_full()
                                    .overflow_hidden()
                                    .border_1()
                                    .border_color(theme.border)
                                    .rounded(px(10.))
                                    .bg(theme.popover)
                                    .child(workspace),
                            ),
                        )
                        .on_resize(cx.listener(|this, state: &Entity<ResizableState>, _, cx| {
                            if let Some(width) = state.read(cx).sizes().first() {
                                this.workspace.sidebar_width = f32::from(*width);
                                this.changed(cx);
                            }
                        })),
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
            .children(Root::render_dialog_layer(window, cx))
    }
}

fn row() -> Div {
    div().flex().items_center()
}

fn column() -> Div {
    div().flex().flex_col().min_w_0().min_h_0()
}

fn icon_button(id: impl Into<ElementId>, icon: IconName, tooltip: &'static str) -> Button {
    Button::new(id).small().ghost().icon(icon).tooltip(tooltip)
}

fn dropdown<T: Copy + PartialEq + 'static>(
    id: impl Into<ElementId>,
    selected: T,
    items: &'static [(T, &'static str)],
    change: impl Fn(T, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let change = Rc::new(change);
    let label = items
        .iter()
        .find(|(value, _)| *value == selected)
        .map_or("", |(_, label)| *label);
    Button::new(id)
        .small()
        .label(label)
        .dropdown_caret(true)
        .dropdown_menu(move |menu, _, _| {
            items.iter().fold(menu, |menu, &(value, name)| {
                let change = change.clone();
                menu.item(
                    PopupMenuItem::new(name)
                        .on_click(move |_, window, cx| change(value, window, cx)),
                )
            })
        })
}

fn empty(
    icon: IconName,
    title: &'static str,
    subtitle: &'static str,
    cx: &App,
) -> impl IntoElement {
    column()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_1()
        .px_4()
        .text_center()
        .child(
            Icon::new(icon)
                .mb_2()
                .text_color(cx.theme().muted_foreground),
        )
        .child(div().font_weight(FontWeight::MEDIUM).child(title))
        .when(!subtitle.is_empty(), |view| {
            view.child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(subtitle),
            )
        })
}
