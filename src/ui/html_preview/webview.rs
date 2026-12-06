use std::cell::Cell;

use wry::{
    NewWindowResponse, Rect, WebView, WebViewBuilder,
    dpi::{LogicalSize, Position, Size},
};

#[cfg(target_os = "linux")]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
#[cfg(target_os = "windows")]
use wry::dpi::LogicalPosition;
#[cfg(target_os = "linux")]
use wry::dpi::{PhysicalPosition, PhysicalSize};

use super::*;

#[cfg(target_os = "linux")]
use gtk::prelude::*;

pub(super) struct Preview {
    view: WebView,
    bounds: Cell<Option<(Position, Size)>>,
    visible: Cell<bool>,
    #[cfg(target_os = "linux")]
    _gtk_events: Rc<Task<()>>,
}

impl Preview {
    pub(super) fn new(response: &Response, window: &Window, _cx: &App) -> Option<Self> {
        #[cfg(target_os = "windows")]
        let view = build_windows(response, window);
        #[cfg(target_os = "linux")]
        let (view, gtk_events) = {
            let handle = HasWindowHandle::window_handle(window).ok()?;
            let RawWindowHandle::Xcb(handle) = handle.as_raw() else {
                return None;
            };
            let events = gtk_events("x11", _cx).ok()?;
            let xlib = raw_window_handle::XlibWindowHandle::new(handle.window.get().into());
            let view = builder(WebViewBuilder::new())
                .with_navigation_handler(linux_navigation)
                .with_html(document(response))
                .with_bounds(Rect {
                    size: LogicalSize::new(1, 1).into(),
                    ..Default::default()
                })
                .build_as_child(&X11Parent {
                    xlib,
                    _window: window,
                });
            (view, events)
        };
        match view {
            Ok(view) => Some(Self {
                view,
                bounds: Cell::new(None),
                visible: Cell::new(false),
                #[cfg(target_os = "linux")]
                _gtk_events: gtk_events,
            }),
            Err(error) => {
                eprintln!("Could not start HTML preview: {error}");
                None
            }
        }
    }

    pub(super) fn layout(
        &self,
        _: Bounds<Pixels>,
        bounds: Bounds<Pixels>,
        _: Option<Bounds<Pixels>>,
        _window: &Window,
    ) {
        let visible = bounds.size.width > px(0.) && bounds.size.height > px(0.);
        if visible {
            let x = f32::from(bounds.origin.x);
            let y = f32::from(bounds.origin.y);
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            #[cfg(target_os = "windows")]
            let rect = Rect {
                position: LogicalPosition::new(x, y).into(),
                size: LogicalSize::new(width, height).into(),
            };
            #[cfg(target_os = "linux")]
            let rect = {
                let scale = _window.scale_factor();
                Rect {
                    position: PhysicalPosition::new(x * scale, y * scale).into(),
                    size: PhysicalSize::new(width * scale, height * scale).into(),
                }
            };
            let geometry = (rect.position, rect.size);
            if self.bounds.get() != Some(geometry) && self.view.set_bounds(rect).is_ok() {
                self.bounds.set(Some(geometry));
            }
        }
        if self.visible.get() != visible && self.view.set_visible(visible).is_ok() {
            self.visible.set(visible);
        }
    }
}

fn builder(builder: WebViewBuilder<'_>) -> WebViewBuilder<'_> {
    builder
        .with_incognito(true)
        .with_visible(false)
        .with_focused(false)
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_download_started_handler(|_, _| false)
}

#[cfg(target_os = "windows")]
fn build_windows(response: &Response, window: &Window) -> wry::Result<WebView> {
    use std::borrow::Cow;
    use wry::WebViewBuilderExtWindows;

    const URL: &str = "erynthis-preview://localhost/";
    const WEBVIEW_URL: &str = "http://erynthis-preview.localhost/";
    let directory = directories::ProjectDirs::from("com", "api", "Erynthis")
        .map(|dirs| dirs.cache_dir().join("WebView2"));
    let mut context = wry::WebContext::new(directory);
    let html = document(response).into_bytes();
    builder(WebViewBuilder::new_with_web_context(&mut context))
        .with_browser_accelerator_keys(false)
        .with_navigation_handler(|url| matches!(url.as_str(), "about:blank" | WEBVIEW_URL))
        .with_custom_protocol("erynthis-preview".into(), move |_, request| {
            if request.method() == wry::http::Method::GET && request.uri() == URL {
                wry::http::Response::builder()
                    .header("Content-Type", "text/html; charset=utf-8")
                    .header("Cache-Control", "no-store")
                    .body(Cow::Owned(html.clone()))
                    .unwrap()
            } else {
                wry::http::Response::builder()
                    .status(404)
                    .body(Cow::Borrowed(&[][..]))
                    .unwrap()
            }
        })
        .with_url(URL)
        .build_as_child(window)
}

#[cfg(target_os = "linux")]
struct X11Parent<'a> {
    xlib: raw_window_handle::XlibWindowHandle,
    _window: &'a Window,
}

#[cfg(target_os = "linux")]
impl HasWindowHandle for X11Parent<'_> {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        // Wry accepts Xlib handles; the XID is the same and the GPUI window is still borrowed.
        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(self.xlib.into()) })
    }
}

#[cfg(target_os = "linux")]
fn gtk_events(backend: &str, cx: &App) -> anyhow::Result<Rc<Task<()>>> {
    thread_local! {
        static EVENTS: std::cell::RefCell<std::rc::Weak<Task<()>>> =
            const { std::cell::RefCell::new(std::rc::Weak::new()) };
    }
    if !gtk::is_initialized() {
        gtk::gdk::set_allowed_backends(backend);
        gtk::init()?;
    }
    Ok(EVENTS.with_borrow_mut(|events| {
        if let Some(task) = events.upgrade() {
            return task;
        }
        let executor = cx.background_executor().clone();
        let task = Rc::new(cx.spawn(async move |_| {
            loop {
                for _ in 0..32 {
                    if !gtk::events_pending() {
                        break;
                    }
                    gtk::main_iteration_do(false);
                }
                executor.timer(Duration::from_millis(16)).await;
            }
        }));
        *events = Rc::downgrade(&task);
        task
    }))
}

#[cfg(target_os = "linux")]
fn linux_navigation(url: String) -> bool {
    matches!(url.as_str(), "about:blank" | "about:srcdoc")
        || url.starts_with("https://")
        || url.starts_with("http://")
}

#[cfg(target_os = "linux")]
pub(in crate::ui) fn is_wayland(window: &Window) -> bool {
    HasWindowHandle::window_handle(window)
        .is_ok_and(|handle| matches!(handle.as_raw(), RawWindowHandle::Wayland(_)))
}

#[cfg(target_os = "linux")]
pub(in crate::ui) fn wayland_button(item: Arc<HistoryItem>, cx: &App) -> Button {
    text_button("open-html-preview")
        .label("Open HTML preview")
        .text_color(cx.theme().foreground)
        .on_click(move |_, window, cx| {
            let item = item.clone();
            window.defer(cx, move |window, cx| {
                if let Some(response) = item.response.as_ref()
                    && let Err(error) = open_wayland(response, cx)
                {
                    eprintln!("Could not open HTML preview: {error:#}");
                    let _ = window.prompt(
                        PromptLevel::Warning,
                        "Could not open HTML preview",
                        Some("The captured response is still available in Pretty and Raw."),
                        &["OK"],
                        cx,
                    );
                }
            });
        })
}

#[cfg(target_os = "linux")]
fn open_wayland(response: &Response, cx: &App) -> anyhow::Result<()> {
    use wry::WebViewBuilderExtUnix;

    let events = gtk_events("wayland", cx)?;
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("Erynthis — HTML Preview");
    window.set_default_size(900, 700);
    let view = builder(WebViewBuilder::new())
        .with_visible(true)
        .with_navigation_handler(linux_navigation)
        .with_html(document(response))
        .build_gtk(&window)?;
    let state = std::cell::RefCell::new(Some((view, events)));
    window.connect_destroy(move |_| {
        let state = state.borrow_mut().take();
        gtk::glib::idle_add_local_once(move || drop(state));
    });
    window.show_all();
    Ok(())
}
