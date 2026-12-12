use std::{collections::HashMap, rc::Rc};

use gpui::{prelude::*, *};
use gpui_component::{
    ActiveTheme,
    button::Button,
    menu::{PopupMenu, PopupMenuItem},
    popover::Popover,
};

use super::{
    ClientView,
    controls::{row, text_button, trash_icon},
};

#[derive(Default)]
struct MenuBounds(HashMap<AnyWindowHandle, (WeakEntity<PopupMenu>, Bounds<Pixels>)>);

impl Global for MenuBounds {}

pub(super) fn active_menu_bounds(window: &Window, cx: &App) -> Option<Bounds<Pixels>> {
    let (menu, bounds) = cx
        .try_global::<MenuBounds>()?
        .0
        .get(&window.window_handle())?;
    let menu = menu.upgrade()?;
    menu.read(cx)
        .focus_handle(cx)
        .contains_focused(window, cx)
        .then_some(*bounds)
}

fn measure_popup(menu: Entity<PopupMenu>) -> Div {
    let weak = menu.downgrade();
    div().relative().child(menu).child(
        canvas(
            move |bounds, window, cx| {
                let menus = &mut cx.default_global::<MenuBounds>().0;
                menus.retain(|_, (menu, _)| menu.is_upgradable());
                menus.insert(window.window_handle(), (weak, bounds));
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
        .size_full(),
    )
}

type MenuBuilder = dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu;

#[derive(IntoElement)]
pub(super) struct ContextMenuRow {
    row: Stateful<Div>,
    build: Rc<MenuBuilder>,
}

impl ContextMenuRow {
    pub(super) fn new(
        row: Stateful<Div>,
        build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> Self {
        Self {
            row,
            build: Rc::new(build),
        }
    }
}

impl RenderOnce for ContextMenuRow {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = SharedString::from(format!("context:{:?}", self.row.interactivity().element_id));
        let state =
            window.use_keyed_state(key, cx, |_, _| None::<(Point<Pixels>, Entity<PopupMenu>)>);
        let open = state.read(cx).clone();
        self.row
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                let previous = window.focused(cx);
                let menu = PopupMenu::build(window, cx, |menu, window, cx| {
                    let menu = (self.build)(menu, window, cx);
                    match previous {
                        Some(previous) => menu.action_context(previous),
                        None => menu,
                    }
                });
                menu.read(cx).focus_handle(cx).focus(window);
                let weak = state.downgrade();
                window
                    .subscribe(&menu, cx, move |_, _: &DismissEvent, window, cx| {
                        let _ = weak.update(cx, |menu, _| *menu = None);
                        window.refresh();
                    })
                    .detach();
                state.update(cx, |state, _| *state = Some((event.position, menu)));
                cx.stop_propagation();
                window.refresh();
            })
            .when_some(open, |row, (position, menu)| {
                row.child(
                    deferred(
                        anchored()
                            .position(position)
                            .snap_to_window_with_margin(px(8.))
                            .child(div().occlude().child(measure_popup(menu))),
                    )
                    .with_priority(1),
                )
            })
    }
}

pub(super) trait PreviewDropdown: Sized {
    fn dropdown_menu(
        self,
        build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> Popover {
        self.dropdown_menu_with_anchor(Corner::TopLeft, build)
    }

    fn dropdown_menu_with_anchor(
        self,
        anchor: Corner,
        build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> Popover;
}

impl PreviewDropdown for Button {
    fn dropdown_menu_with_anchor(
        mut self,
        anchor: Corner,
        build: impl Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu + 'static,
    ) -> Popover {
        let key = SharedString::from(format!("menu:{:?}", self.interactivity().element_id));
        let style = self.style().clone();
        Popover::new(key.clone())
            .appearance(false)
            .overlay_closable(false)
            .anchor(anchor)
            .trigger(self)
            .trigger_style(style)
            .on_open_change(|_, window, _| window.refresh())
            .content(move |_, window, cx| {
                let saved =
                    window.use_keyed_state(key.clone(), cx, |_, _| None::<Entity<PopupMenu>>);
                let existing = saved.read(cx).clone();
                let menu = existing.unwrap_or_else(|| {
                    let menu =
                        PopupMenu::build(window, cx, |menu, window, cx| build(menu, window, cx));
                    menu.read(cx).focus_handle(cx).focus(window);
                    saved.update(cx, |value, _| *value = Some(menu.clone()));
                    let popover = cx.weak_entity();
                    window
                        .subscribe(&menu, cx, move |_, _: &DismissEvent, window, cx| {
                            let _ = popover.update(cx, |state, cx| state.dismiss(window, cx));
                            saved.update(cx, |value, _| *value = None);
                        })
                        .detach();
                    menu
                });
                measure_popup(menu)
            })
    }
}

pub(super) fn dropdown<T: Copy + PartialEq + 'static>(
    id: impl Into<ElementId>,
    selected: T,
    items: &'static [(T, &'static str)],
    change: impl Fn(T, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let label = items
        .iter()
        .find(|(value, _)| *value == selected)
        .map_or("", |(_, label)| *label);
    dropdown_items(
        text_button(id)
            .outline()
            .px(px(10.))
            .label(label)
            .dropdown_caret(true),
        selected,
        items,
        change,
    )
}

pub(super) fn dropdown_items<T: Copy + PartialEq + 'static>(
    button: Button,
    selected: T,
    items: &'static [(T, &'static str)],
    change: impl Fn(T, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let change = Rc::new(change);
    button.dropdown_menu(move |menu, _, _| {
        items.iter().fold(menu, |menu, &(value, name)| {
            let change = change.clone();
            menu.item(
                PopupMenuItem::new(name)
                    .checked(value == selected)
                    .on_click(move |_, window, cx| change(value, window, cx)),
            )
        })
    })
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
            .child(trash_icon(danger))
            .child(label)
    })
    .on_click(move |_, window, cx| {
        let _ = view.update(cx, |this, cx| action(this, window, cx));
    })
}
