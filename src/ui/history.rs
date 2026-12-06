use gpui_component::{Side, menu::PopupMenu};

use super::{sidebar::menu_item, *};
use crate::workspace::{HistoryItem, SavedRequest};

pub(super) fn response_history(
    item: &SavedRequest,
    cx: &Context<ClientView>,
) -> Option<AnyElement> {
    if item.responses.is_empty() {
        return None;
    }
    let records = item.responses.clone();
    let request_id = item.id.clone();
    let selected = item.selected_response().map(|item| item.id.clone());
    let view = cx.weak_entity();
    Some(
        Button::new("response-history")
            .small()
            .ghost()
            .size_6()
            .p_0()
            .tooltip("Response history")
            .child(outline_icon(
                "M3 12a9 9 0 1 1 2.6 6.4M3 12V5m0 7h7m2-4v5l3 2",
                cx.theme().muted_foreground,
            ))
            .dropdown_menu_with_anchor(Corner::TopRight, move |menu, _, cx| {
                let popup = cx.weak_entity();
                let mut menu = menu
                    .item(
                        menu_item(&view, "Delete all responses…", {
                            let id = request_id.clone();
                            move |this, window, cx| {
                                let id = id.clone();
                                this.confirm(
                                    "Clear response history?",
                                    "This deletes all responses for the request.",
                                    window,
                                    cx,
                                    move |this| {
                                        if let Some(item) = this.workspace.request_mut(&id) {
                                            item.responses.clear();
                                            item.selected_response_id = None;
                                        }
                                        this.response_editor = None;
                                        this.copied_response = None;
                                    },
                                );
                            }
                        })
                        .icon(IconName::Delete),
                    )
                    .separator()
                    .check_side(Side::Right);
                for record in &records {
                    menu = menu.item(history_entry(
                        &view,
                        &popup,
                        &request_id,
                        record,
                        selected.as_ref() == Some(&record.id),
                    ));
                }
                menu.scrollable(true).max_h(px(320.))
            })
            .into_any_element(),
    )
}

fn history_entry(
    view: &WeakEntity<ClientView>,
    popup: &WeakEntity<PopupMenu>,
    request_id: &str,
    record: &HistoryItem,
    selected: bool,
) -> PopupMenuItem {
    let label = record.response.as_ref().map_or_else(
        || "Request failed".into(),
        |response| format!("{} · {} ms", response.status, response.response_time),
    );
    let (request, response) = (request_id.to_owned(), record.id.clone());
    PopupMenuItem::element({
        let (view, popup, request, response) = (
            view.clone(),
            popup.clone(),
            request.clone(),
            response.clone(),
        );
        move |_, cx| {
            let (view, popup, request, response) = (
                view.clone(),
                popup.clone(),
                request.clone(),
                response.clone(),
            );
            row()
                .w(px(144.))
                .gap_2()
                .justify_between()
                .child(div().min_w_0().truncate().text_xs().child(label.clone()))
                .child(
                    icon_button("delete-history-entry", IconName::Delete, "Delete response")
                        .size_6()
                        .text_color(cx.theme().muted_foreground)
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            let _ = view.update(cx, |this, cx| {
                                this.remove_response(&request, &response, cx);
                                this.focus.focus(window);
                            });
                            let _ = popup.update(cx, |_, cx| cx.emit(DismissEvent));
                        }),
                )
        }
    })
    .checked(selected)
    .on_click({
        let view = view.clone();
        move |_, window, cx| {
            let _ = view.update(cx, |this, cx| {
                if let Some(item) = this.workspace.request_mut(&request) {
                    item.selected_response_id = Some(response.clone());
                    this.copied_response = None;
                    this.focus.focus(window);
                    this.changed(cx);
                }
            });
        }
    })
}
