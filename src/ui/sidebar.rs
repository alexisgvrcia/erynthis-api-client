use std::cell::Cell;

use gpui_component::menu::PopupMenu;

use super::{dialogs::Edit, *};
use crate::workspace::{Folder, Insertion, SavedRequest};

#[derive(Clone)]
struct DraggedRequest {
    id: String,
    label: String,
    method: String,
}

impl Render for DraggedRequest {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().colors;
        row()
            .max_w(px(280.))
            .h_9()
            .gap_2()
            .px_2()
            .rounded(px(6.))
            .bg(theme.popover)
            .border_1()
            .border_color(theme.border)
            .shadow_sm()
            .text_xs()
            .text_color(theme.popover_foreground)
            .child(method_badge(self.method.clone(), theme.muted_foreground))
            .child(div().min_w_0().truncate().child(self.label.clone()))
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
        let environment_menu = selector("environment-selector", 140., env_name.to_owned(), cx)
            .h_7()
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
                            this.open_environment_manager(window, cx);
                        },
                    ))
                }
            });
        let add_menu = icon_button(
            "add-workspace-item",
            IconName::Plus,
            "Add request or folder",
        )
        .text_color(theme.primary)
        .dropdown_menu_with_anchor(Corner::TopRight, {
            let view = view.clone();
            move |menu, _, _| {
                menu.item(
                    menu_item(&view, "HTTP Request", |this, window, cx| {
                        this.create_request(None, window, cx);
                    })
                    .icon(IconName::Globe),
                )
                .separator()
                .item(
                    menu_item(&view, "Folder", |this, window, cx| {
                        this.edit(Edit::Folder(None), window, cx);
                    })
                    .icon(IconName::Folder),
                )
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
            .gap_2()
            .p_2();
        for folder in &self.workspace.folders {
            let mut group = column().child(self.folder_row(folder, cx));
            if folder.expanded && !folder.requests.is_empty() {
                let mut nested = column()
                    .mt(px(2.))
                    .ml_2()
                    .pl_3()
                    .gap(px(2.))
                    .border_l_1()
                    .border_color(theme.border.opacity(0.5));
                for id in &folder.requests {
                    if let Some(item) = self.workspace.requests.iter().find(|item| item.id == *id) {
                        nested = nested.child(self.request_row(item, Some(&folder.id), cx));
                    }
                }
                group = group.child(nested);
            }
            items = items.child(group);
        }
        if self.workspace.requests.is_empty() && self.workspace.folders.is_empty() {
            items = items.child(
                column()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .px_6()
                    .text_center()
                    .text_color(theme.muted_foreground)
                    .child(div().text_sm().child("No requests yet"))
                    .child(
                        div()
                            .text_xs()
                            .child("Create your first HTTP request or folder"),
                    ),
            );
        } else {
            items = items
                .child(
                    column().gap_1().children(
                        self.workspace
                            .requests
                            .iter()
                            .filter(|item| !folder_members.contains(item.id.as_str()))
                            .map(|item| self.request_row(item, None, cx)),
                    ),
                )
                .child(
                    div()
                        .id("root-drop-target")
                        .flex_1()
                        .min_h(px(28.))
                        .rounded(px(6.))
                        .drag_over::<DraggedRequest>(move |style, _, _, _| {
                            style.bg(theme.primary.opacity(0.1))
                        })
                        .on_drop(cx.listener(|this, item: &DraggedRequest, _, cx| {
                            this.workspace.move_request(&item.id, None, Insertion::End);
                            this.changed(cx);
                        })),
                );
        }

        column()
            .size_full()
            .child(
                row()
                    .h(px(45.))
                    .flex_shrink_0()
                    .px_2()
                    .gap_1()
                    .justify_between()
                    .border_b_1()
                    .border_color(theme.border.opacity(0.6))
                    .child(environment_menu)
                    .child(add_menu),
            )
            .child(items)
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
            .item(delete_menu_item(&view, "Delete folder…", {
                let id = id.clone();
                move |this, window, cx| {
                    this.confirm(
                        "Delete folder?",
                        "Its requests will move to the sidebar.",
                        "Folder deleted",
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
        let row = row()
            .id(SharedString::from(folder.id.clone()))
            .group("sidebar-item")
            .w_full()
            .h_9()
            .flex_shrink_0()
            .pr_2()
            .rounded(px(6.))
            .hover(move |style| style.bg(theme.list_hover))
            .drag_over::<DraggedRequest>(move |style, _, _, _| {
                style.bg(theme.primary.opacity(0.15))
            })
            .on_drop(cx.listener({
                let id = folder.id.clone();
                move |this, item: &DraggedRequest, _, cx| {
                    this.workspace
                        .move_request(&item.id, Some(&id), Insertion::End);
                    this.changed(cx);
                }
            }))
            .child(
                Button::new("folder-toggle")
                    .xsmall()
                    .custom(ButtonCustomVariant::new(cx))
                    .h_full()
                    .flex_auto()
                    .min_w_0()
                    .overflow_hidden()
                    .border_0()
                    .px_2()
                    .justify_start()
                    .cursor_pointer()
                    .child(
                        row().w_6().flex_shrink_0().justify_center().child(
                            Icon::new(if folder.expanded {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronRight
                            })
                            .size_3()
                            .text_color(theme.muted_foreground),
                        ),
                    )
                    .child(
                        Icon::new(IconName::Folder)
                            .size(px(14.))
                            .text_color(theme.muted_foreground),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .ml(px(2.))
                            .text_color(theme.foreground)
                            .font_weight(FontWeight::MEDIUM)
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
                sidebar_actions("folder-menu", "Folder actions", cx)
                    .dropdown_menu_with_anchor(Corner::TopRight, folder_menu.clone()),
            );
        controls::ContextMenuRow::new(row, folder_menu)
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
        let selected = self.workspace.active_request_id.as_ref() == Some(&id);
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
                                this.workspace.move_request(&id, None, Insertion::End);
                                this.changed(cx);
                            }
                        }));
                        for (folder_id, name) in &folders {
                            menu = menu.item(menu_item(&view, name.clone(), {
                                let (id, folder_id) = (id.clone(), folder_id.clone());
                                move |this, _, cx| {
                                    this.workspace.move_request(
                                        &id,
                                        Some(&folder_id),
                                        Insertion::End,
                                    );
                                    this.changed(cx);
                                }
                            }));
                        }
                        menu
                    })
                };
                menu.separator()
                    .item(delete_menu_item(&view, "Delete request…", {
                        let id = id.clone();
                        move |this, window, cx| {
                            this.confirm(
                                "Delete request?",
                                "The request and its response history will be removed.",
                                "Request deleted",
                                window,
                                cx,
                                {
                                    let id = id.clone();
                                    move |this| {
                                        let was_active =
                                            this.workspace.active_request_id.as_deref()
                                                == Some(&id);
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
        let midpoint = Rc::new(Cell::new(px(0.)));
        let method = item.request.method.to_ascii_uppercase();
        let row = row()
            .id(SharedString::from(id.clone()))
            .group("sidebar-item")
            .relative()
            .w_full()
            .h_9()
            .flex_shrink_0()
            .pr_2()
            .rounded(px(6.))
            .when(selected, |row| row.bg(theme.list_active))
            .hover(move |style| style.bg(theme.list_hover))
            .drag_over::<DraggedRequest>({
                let midpoint = midpoint.clone();
                let id = id.clone();
                move |style, item, window, _| {
                    if item.id == id {
                        return style;
                    }
                    let style = style.border_color(theme.primary);
                    if window.mouse_position().y < midpoint.get() {
                        style.border_t_2()
                    } else {
                        style.border_b_2()
                    }
                }
            })
            .on_drag(
                DraggedRequest {
                    id: id.clone(),
                    label: label.clone(),
                    method: method.clone(),
                },
                |drag, _, _, cx| cx.new(|_| drag.clone()),
            )
            .on_drop(cx.listener({
                let id = id.clone();
                let midpoint = midpoint.clone();
                move |this, item: &DraggedRequest, window, cx| {
                    if item.id == id {
                        return;
                    }
                    let insertion = if window.mouse_position().y < midpoint.get() {
                        Insertion::Before(&id)
                    } else {
                        Insertion::After(&id)
                    };
                    this.workspace
                        .move_request(&item.id, folder.as_deref(), insertion);
                    this.changed(cx);
                }
            }))
            .child(
                canvas(
                    move |bounds, _, _| midpoint.set(bounds.center().y),
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(
                Button::new("request-select")
                    .xsmall()
                    .custom(ButtonCustomVariant::new(cx))
                    .h_full()
                    .flex_auto()
                    .min_w_0()
                    .overflow_hidden()
                    .border_0()
                    .px_2()
                    .justify_start()
                    .cursor_pointer()
                    .child(method_badge(method, theme.muted_foreground))
                    .child(
                        div()
                            .min_w_0()
                            .ml_1()
                            .truncate()
                            .text_color(if selected {
                                theme.foreground
                            } else {
                                theme.muted_foreground
                            })
                            .group_hover("sidebar-item", move |style| {
                                style.text_color(theme.foreground)
                            })
                            .child(label),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.select_request(&id, cx))),
            )
            .child(
                div()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        sidebar_actions("request-menu", "Request actions", cx)
                            .dropdown_menu_with_anchor(Corner::TopRight, request_menu.clone()),
                    ),
            );
        controls::ContextMenuRow::new(row, request_menu)
    }
}

fn method_badge(method: String, color: Hsla) -> Div {
    div()
        .max_w(px(66.))
        .flex_shrink_0()
        .truncate()
        .px_1p5()
        .py_0p5()
        .rounded(px(3.))
        .bg(color.opacity(0.1))
        .text_color(color)
        .font_weight(FontWeight::SEMIBOLD)
        .line_height(px(16.))
        .child(method)
}

fn sidebar_actions(id: &'static str, tooltip: &'static str, cx: &App) -> Button {
    icon_action(id, tooltip).child(
        div()
            .opacity(0.)
            .group_hover("sidebar-item", |style| style.opacity(1.))
            .child(
                Icon::new(IconName::Menu)
                    .size_3()
                    .text_color(cx.theme().muted_foreground),
            ),
    )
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

pub(super) fn delete_menu_item(
    view: &WeakEntity<ClientView>,
    label: &'static str,
    action: impl Fn(&mut ClientView, &mut Window, &mut Context<ClientView>) + 'static,
) -> PopupMenuItem {
    let view = view.clone();
    PopupMenuItem::element(move |_, cx| {
        let danger = cx.theme().danger;
        row()
            .id("delete-action")
            .flex_1()
            .rounded(px(4.))
            .gap_2()
            .text_color(danger)
            .hover(move |style| style.bg(danger.opacity(0.12)))
            .child(controls::trash_icon(danger))
            .child(label)
    })
    .on_click(move |_, window, cx| {
        let _ = view.update(cx, |this, cx| action(this, window, cx));
    })
}
