use gpui_component::menu::{ContextMenuExt, PopupMenu};

use super::{dialogs::Edit, *};
use crate::workspace::{Folder, SavedRequest};

#[derive(Clone)]
struct DraggedRequest {
    id: String,
    label: String,
}

impl Render for DraggedRequest {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px_3()
            .py_2()
            .rounded(px(6.))
            .bg(cx.theme().popover)
            .border_1()
            .border_color(cx.theme().border)
            .shadow_sm()
            .child(self.label.clone())
    }
}

impl ClientView {
    pub(super) fn sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = cx.theme().colors;
        let view = cx.weak_entity();
        let env_name = self
            .workspace
            .active_environment_id
            .as_deref()
            .and_then(|id| self.workspace.environment(id))
            .map_or("No environment", |env| env.name.as_str());
        let environments: Vec<_> = self
            .workspace
            .environments
            .iter()
            .map(|item| (item.id.clone(), item.name.clone()))
            .collect();
        let environment_menu = Button::new("environment-selector")
            .small()
            .label(env_name.to_owned())
            .dropdown_caret(true)
            .max_w(px(220.))
            .overflow_hidden()
            .dropdown_menu({
                let view = view.clone();
                move |mut menu, _, _| {
                    menu = menu.item(menu_item(&view, "No environment", |this, _, cx| {
                        this.workspace.active_environment_id = None;
                        this.changed(cx);
                    }));
                    for (id, name) in &environments {
                        let id = id.clone();
                        menu = menu.item(menu_item(&view, name.clone(), move |this, _, cx| {
                            if this.workspace.environment(&id).is_some() {
                                this.workspace.active_environment_id = Some(id.clone());
                                this.changed(cx);
                            }
                        }));
                    }
                    menu.separator().item(menu_item(
                        &view,
                        "Manage environments…",
                        |this, window, cx| {
                            this.edited_environment = this.workspace.active_environment_id.clone();
                            this.show_page(Page::Environments, window, cx);
                        },
                    ))
                }
            });
        let add_menu = icon_button(
            "add-workspace-item",
            IconName::Plus,
            "Add request or folder",
        )
        .dropdown_menu_with_anchor(Corner::TopRight, {
            let view = view.clone();
            move |menu, _, _| {
                menu.item(menu_item(&view, "HTTP request", |this, window, cx| {
                    this.create_request(None, window, cx);
                }))
                .item(menu_item(&view, "Folder…", |this, window, cx| {
                    this.edit(Edit::Folder(None), window, cx);
                }))
            }
        });
        let folder_members: HashSet<_> = self
            .workspace
            .folders
            .iter()
            .flat_map(|folder| folder.requests.iter().map(String::as_str))
            .collect();
        let mut items = column()
            .id("sidebar-requests")
            .flex_1()
            .overflow_y_scroll()
            .gap_1()
            .px_1()
            .py_2();
        for folder in &self.workspace.folders {
            items = items.child(self.folder_row(folder, cx));
            if folder.expanded {
                for id in &folder.requests {
                    if let Some(item) = self.workspace.requests.iter().find(|item| item.id == *id) {
                        items = items.child(self.request_row(item, Some(&folder.id), cx));
                    }
                }
            }
        }
        items = items.child(
            row()
                .id("root-drop-target")
                .h(px(28.))
                .px_2()
                .rounded(px(4.))
                .text_xs()
                .text_color(theme.muted_foreground)
                .child("Requests")
                .drag_over::<DraggedRequest>(move |style, _, _, _| style.bg(theme.list_active))
                .on_drop(cx.listener(|this, item: &DraggedRequest, _, cx| {
                    this.workspace.move_request(&item.id, None, None);
                    this.changed(cx);
                })),
        );
        for item in &self.workspace.requests {
            if !folder_members.contains(item.id.as_str()) {
                items = items.child(self.request_row(item, None, cx));
            }
        }

        column()
            .size_full()
            .pr_1()
            .child(
                row()
                    .h(px(44.))
                    .px_1()
                    .gap_1()
                    .justify_between()
                    .child(div().min_w_0().overflow_hidden().child(environment_menu))
                    .child(add_menu),
            )
            .child(items)
            .child(
                row()
                    .h(px(32.))
                    .px_2()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child(concat!("Erynthis  ", env!("CARGO_PKG_VERSION"))),
            )
            .into_any_element()
    }

    fn folder_row(&self, folder: &Folder, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let id = folder.id.clone();
        let theme = cx.theme().colors;
        let view = cx.weak_entity();
        let folder_menu = move |menu: PopupMenu, _: &mut Window, _: &mut Context<PopupMenu>| {
            menu.item(menu_item(&view, "New request", {
                let id = id.clone();
                move |this, window, cx| this.create_request(Some(&id), window, cx)
            }))
            .item(menu_item(&view, "Rename folder…", {
                let id = id.clone();
                move |this, window, cx| this.edit(Edit::Folder(Some(id.clone())), window, cx)
            }))
            .separator()
            .item(menu_item(&view, "Delete folder…", {
                let id = id.clone();
                move |this, window, cx| {
                    this.confirm(
                        "Delete folder?",
                        "Its requests will move to the sidebar.",
                        window,
                        cx,
                        {
                            let id = id.clone();
                            move |this| this.workspace.folders.retain(|folder| folder.id != id)
                        },
                    )
                }
            }))
        };
        row()
            .id(SharedString::from(folder.id.clone()))
            .w_full()
            .gap_1()
            .pr_1()
            .rounded(px(5.))
            .hover(move |style| style.bg(theme.accent))
            .drag_over::<DraggedRequest>(move |style, _, _, _| style.bg(theme.list_active))
            .on_drop(cx.listener({
                let id = folder.id.clone();
                move |this, item: &DraggedRequest, _, cx| {
                    this.workspace.move_request(&item.id, Some(&id), None);
                    this.changed(cx);
                }
            }))
            .child(
                Button::new("folder-toggle")
                    .small()
                    .ghost()
                    .flex_1()
                    .min_w_0()
                    .justify_start()
                    .child(
                        Icon::new(if folder.expanded {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        })
                        .size(px(13.)),
                    )
                    .child(
                        Icon::new(if folder.expanded {
                            IconName::FolderOpen
                        } else {
                            IconName::Folder
                        })
                        .size(px(14.)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(folder.name.clone()),
                    )
                    .on_click(cx.listener({
                        let id = folder.id.clone();
                        move |this, _, _, cx| {
                            if let Some(folder) = this
                                .workspace
                                .folders
                                .iter_mut()
                                .find(|folder| folder.id == id)
                            {
                                folder.expanded = !folder.expanded;
                                this.changed(cx);
                            }
                        }
                    })),
            )
            .child(
                icon_button("folder-menu", IconName::Ellipsis, "Folder actions")
                    .dropdown_menu_with_anchor(Corner::TopRight, folder_menu.clone()),
            )
            .context_menu(folder_menu)
    }

    fn request_row(
        &self,
        item: &SavedRequest,
        folder: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = item.id.clone();
        let folder = folder.map(str::to_owned);
        let theme = cx.theme().colors;
        let selected =
            self.workspace.active_request_id.as_ref() == Some(&id) && self.page == Page::Requests;
        let label = if item.name == "Request" && !item.request.url.is_empty() {
            item.request.url.clone()
        } else {
            item.name.clone()
        };
        let folders: Vec<_> = self
            .workspace
            .folders
            .iter()
            .map(|folder| (folder.id.clone(), folder.name.clone()))
            .collect();
        let view = cx.weak_entity();
        let request_menu = {
            let id = id.clone();
            move |menu: PopupMenu, window: &mut Window, cx: &mut Context<PopupMenu>| {
                let menu = menu
                    .item(menu_item(&view, "Rename request…", {
                        let id = id.clone();
                        move |this, window, cx| this.edit(Edit::Request(id.clone()), window, cx)
                    }))
                    .item(menu_item(&view, "Set timeout…", {
                        let id = id.clone();
                        move |this, window, cx| this.edit(Edit::Timeout(id.clone()), window, cx)
                    }));
                let menu = if folders.is_empty() {
                    menu
                } else {
                    let (view, id, folders) = (view.clone(), id.clone(), folders.clone());
                    menu.submenu("Move to", window, cx, move |mut menu, _, _| {
                        menu = menu.item(menu_item(&view, "Requests", {
                            let id = id.clone();
                            move |this, _, cx| {
                                this.workspace.move_request(&id, None, None);
                                this.changed(cx);
                            }
                        }));
                        for (folder_id, name) in &folders {
                            menu = menu.item(menu_item(&view, name.clone(), {
                                let (id, folder_id) = (id.clone(), folder_id.clone());
                                move |this, _, cx| {
                                    this.workspace.move_request(&id, Some(&folder_id), None);
                                    this.changed(cx);
                                }
                            }));
                        }
                        menu
                    })
                };
                menu.separator().item(menu_item(&view, "Delete request…", {
                    let id = id.clone();
                    move |this, window, cx| {
                        this.confirm(
                            "Delete request?",
                            "The request and its response history will be removed.",
                            window,
                            cx,
                            {
                                let id = id.clone();
                                move |this| {
                                    let was_active =
                                        this.workspace.active_request_id.as_deref() == Some(&id);
                                    this.workspace.delete_request(&id);
                                    if was_active {
                                        this.inputs.clear();
                                        this.narrow_response = false;
                                    }
                                }
                            },
                        )
                    }
                }))
            }
        };
        row()
            .id(SharedString::from(id.clone()))
            .w_full()
            .gap_1()
            .pr_1()
            .when(folder.is_some(), |row| row.pl_3())
            .rounded(px(5.))
            .when(selected, |row| row.bg(theme.list_active))
            .hover(move |style| style.bg(theme.accent))
            .drag_over::<DraggedRequest>(move |style, _, _, _| style.bg(theme.list_active))
            .on_drag(
                DraggedRequest {
                    id: id.clone(),
                    label: item.name.clone(),
                },
                |drag, _, _, cx| cx.new(|_| drag.clone()),
            )
            .on_drop(cx.listener({
                let id = id.clone();
                move |this, item: &DraggedRequest, _, cx| {
                    this.workspace
                        .move_request(&item.id, folder.as_deref(), Some(&id));
                    this.changed(cx);
                }
            }))
            .child(
                Button::new("request-select")
                    .small()
                    .ghost()
                    .flex_1()
                    .min_w_0()
                    .justify_start()
                    .child(
                        div()
                            .max_w(px(66.))
                            .truncate()
                            .px_1()
                            .rounded(px(3.))
                            .bg(theme.accent)
                            .text_color(theme.muted_foreground)
                            .font_family(cx.theme().mono_font_family.clone())
                            .text_size(px(10.))
                            .child(item.request.method.clone()),
                    )
                    .child(div().flex_1().min_w_0().truncate().child(label))
                    .on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.select_request(&id, window, cx)
                        }),
                    ),
            )
            .child(
                icon_button("request-menu", IconName::Ellipsis, "Request actions")
                    .dropdown_menu_with_anchor(Corner::TopRight, request_menu.clone()),
            )
            .context_menu(request_menu)
    }
}

pub(super) fn menu_item(
    view: &WeakEntity<ClientView>,
    label: impl Into<SharedString>,
    action: impl Fn(&mut ClientView, &mut Window, &mut Context<ClientView>) + 'static,
) -> PopupMenuItem {
    let view = view.clone();
    PopupMenuItem::new(label).on_click(move |_, window, cx| {
        let _ = view.update(cx, |this, cx| action(this, window, cx));
    })
}
