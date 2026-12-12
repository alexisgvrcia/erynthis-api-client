use super::*;
use crate::workspace::Response;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod webview;

#[cfg(target_os = "macos")]
use macos::Preview;
#[cfg(any(target_os = "linux", target_os = "windows"))]
use webview::Preview;

#[cfg(target_os = "linux")]
pub(super) use webview::{is_wayland, wayland_button};

enum PreviewState {
    Pending,
    Ready(Preview),
    Unavailable,
}

pub(super) struct Session {
    pub(super) id: String,
    pub(super) rendered: bool,
    view: Entity<PreviewState>,
}

impl Session {
    pub(super) fn hide(&self, cx: &App, window: &Window) {
        if let PreviewState::Ready(preview) = self.view.read(cx) {
            preview.layout(Bounds::default(), Bounds::default(), None, window);
        }
    }
}

pub(super) fn render(
    session: &mut Option<Session>,
    item: Arc<HistoryItem>,
    modal_open: bool,
    window: &mut Window,
    cx: &mut Context<ClientView>,
) -> Option<AnyElement> {
    #[cfg(target_os = "linux")]
    if webview::is_wayland(window) {
        return None;
    }
    let id = item.id.clone();
    if session.as_ref().is_none_or(|session| session.id != id) {
        let view = cx.new(|_| PreviewState::Pending);
        let preview = view.downgrade();
        let owner = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            if let Some(preview) = preview.upgrade() {
                let view = item
                    .response
                    .as_ref()
                    .and_then(|response| Preview::new(response, window, cx));
                preview.update(cx, |state, _| {
                    *state = view.map_or(PreviewState::Unavailable, PreviewState::Ready);
                });
                let _ = owner.update(cx, |_, cx| cx.notify());
            }
        });
        *session = Some(Session {
            id,
            rendered: false,
            view,
        });
    }
    let session = session.as_mut()?;
    session.rendered = true;
    if matches!(session.view.read(cx), PreviewState::Unavailable) {
        return None;
    }
    let preview = session.view.downgrade();
    Some(
        canvas(
            move |bounds, window, cx| {
                let bounds = bounds.intersect(&window.content_mask().bounds);
                window.defer(cx, move |window, cx| {
                    let Some(preview) = preview.upgrade() else {
                        return;
                    };
                    let menu = controls::active_menu_bounds(window, cx)
                        .map(|menu| bounds.intersect(&menu.dilate(px(4.))))
                        .filter(|menu| menu.size.width > px(0.) && menu.size.height > px(0.));
                    let visible = visible_bounds(
                        bounds,
                        menu,
                        modal_open,
                        cx.has_active_drag(),
                        cx.active_drag_cursor_style(),
                    );
                    if let PreviewState::Ready(preview) = preview.read(cx) {
                        preview.layout(bounds, visible, menu, window);
                    }
                });
            },
            |_, _, _, _| {},
        )
        .flex_1()
        .min_h_0()
        .w_full()
        .into_any_element(),
    )
}

fn visible_bounds(
    bounds: Bounds<Pixels>,
    menu: Option<Bounds<Pixels>>,
    dialog: bool,
    dragging: bool,
    cursor: Option<CursorStyle>,
) -> Bounds<Pixels> {
    if dialog || (dragging && cursor != Some(CursorStyle::ResizeColumn)) {
        return Bounds::default();
    }
    let Some(menu) = menu else {
        return bounds;
    };
    let cover = bounds.intersect(&menu);
    if cover.size.width <= px(0.) || cover.size.height <= px(0.) {
        return bounds;
    }
    [
        Bounds::from_corners(bounds.origin, point(bounds.right(), cover.top())),
        Bounds::from_corners(point(bounds.left(), cover.bottom()), bounds.bottom_right()),
        Bounds::from_corners(bounds.origin, point(cover.left(), bounds.bottom())),
        Bounds::from_corners(point(cover.right(), bounds.top()), bounds.bottom_right()),
    ]
    .into_iter()
    .max_by(|a, b| {
        let area =
            |bounds: &Bounds<Pixels>| f32::from(bounds.size.width) * f32::from(bounds.size.height);
        area(a).total_cmp(&area(b))
    })
    .unwrap_or_default()
}

fn escape_attribute(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
}

fn document(response: &Response) -> String {
    let base = response
        .browser_url
        .as_deref()
        .and_then(|url| url::Url::parse(url).ok())
        .filter(|url| matches!(url.scheme(), "http" | "https"))
        .map(|mut url| {
            let _ = url.set_username("");
            let _ = url.set_password(None);
            url.set_query(None);
            url.set_fragment(None);
            format!(r#"<base href="{}">"#, escape_attribute(url.as_str()))
        })
        .unwrap_or_default();
    let page = response.body.trim_start_matches('\u{feff}');
    let page =
        format!(r#"<!doctype html><meta name="referrer" content="no-referrer">{base}{page}"#);
    format!(
        r#"<!doctype html><meta charset="utf-8"><style>html,body,iframe{{margin:0;width:100%;height:100%;border:0;display:block}}</style><iframe title="HTML Preview" sandbox="allow-scripts" srcdoc="{}"></iframe>"#,
        escape_attribute(&page)
    )
}

#[cfg(test)]
mod tests {
    use super::visible_bounds;
    use gpui::{Bounds, CursorStyle, point, px};

    #[test]
    fn resizing_keeps_the_current_html_viewport_visible() {
        let resize = Some(CursorStyle::ResizeColumn);
        for left in [400., 580., 460.] {
            let bounds = Bounds::from_corners(point(px(left), px(140.)), point(px(900.), px(720.)));
            assert_eq!(visible_bounds(bounds, None, false, true, resize), bounds);
            assert_eq!(
                visible_bounds(bounds, None, false, true, None),
                Bounds::default()
            );
            assert_eq!(
                visible_bounds(bounds, None, true, true, resize),
                Bounds::default()
            );
        }
    }

    #[test]
    fn menu_beside_preview_does_not_change_its_bounds() {
        let preview = Bounds::from_corners(point(px(400.), px(140.)), point(px(800.), px(720.)));
        let request_menu =
            Bounds::from_corners(point(px(20.), px(160.)), point(px(220.), px(380.)));
        assert_eq!(
            visible_bounds(preview, Some(request_menu), false, false, None),
            preview
        );
    }

    #[test]
    fn menu_over_preview_reserves_only_the_needed_edge() {
        let preview = Bounds::from_corners(point(px(400.), px(140.)), point(px(800.), px(720.)));
        let mode_menu = Bounds::from_corners(point(px(416.), px(136.)), point(px(544.), px(202.)));
        let visible = visible_bounds(preview, Some(mode_menu), false, false, None);
        assert_eq!(visible.top(), mode_menu.bottom());
        assert_eq!(visible.bottom_right(), preview.bottom_right());
        assert!(!visible.intersects(&mode_menu));
    }
}
