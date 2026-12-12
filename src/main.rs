mod http;
mod models;
mod storage;
mod ui;
mod updates;
mod workspace;

use gpui::{
    Application, KeyBinding, Menu, MenuItem, WindowBounds, WindowOptions, prelude::*, px, size,
};
use gpui_component::{Root, TitleBar, input};

fn main() {
    Application::new()
        .with_assets(gpui_component_assets::Assets)
        .run(|cx| {
            gpui_component::init(cx);
            ui::init();
            cx.bind_keys([
                KeyBinding::new("escape", ui::DismissModal, Some("ErynthisModal")),
                KeyBinding::new("enter", ui::AcceptModal, Some("ErynthisModal")),
                KeyBinding::new("secondary-n", ui::NewRequest, None),
                KeyBinding::new("secondary-enter", ui::SendRequest, None),
                KeyBinding::new("secondary-enter", ui::SendRequest, Some("Erynthis > Input")),
                #[cfg(target_os = "macos")]
                KeyBinding::new("ctrl-enter", ui::SendRequest, None),
                KeyBinding::new("secondary-,", ui::OpenSettings, None),
                KeyBinding::new("secondary-q", ui::Quit, None),
            ]);
            cx.on_action(|_: &ui::Quit, cx| cx.quit());
            cx.set_menus(vec![
                Menu {
                    name: "Erynthis".into(),
                    items: vec![
                        MenuItem::action("Settings…", ui::OpenSettings),
                        MenuItem::separator(),
                        MenuItem::action("Quit Erynthis", ui::Quit),
                    ],
                },
                Menu {
                    name: "Request".into(),
                    items: vec![
                        MenuItem::action("New request", ui::NewRequest),
                        MenuItem::action("Send request", ui::SendRequest),
                    ],
                },
                Menu {
                    name: "Edit".into(),
                    items: vec![
                        MenuItem::action("Undo", input::Undo),
                        MenuItem::action("Redo", input::Redo),
                        MenuItem::separator(),
                        MenuItem::action("Cut", input::Cut),
                        MenuItem::action("Copy", input::Copy),
                        MenuItem::action("Paste", input::Paste),
                        MenuItem::action("Select all", input::SelectAll),
                    ],
                },
            ]);
            cx.on_window_closed(|cx| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let storage = storage::Storage::open();
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::centered(size(px(1200.), px(800.)), cx)),
                window_min_size: Some(size(px(760.), px(530.))),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Erynthis".into()),
                    ..TitleBar::title_bar_options()
                }),
                app_id: Some("com.api.erynthis".into()),
                ..Default::default()
            };
            if let Err(error) = cx.open_window(options, |window, cx| {
                let view = cx.new(|cx| ui::ClientView::new(storage, window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            }) {
                eprintln!("Could not open Erynthis: {error:#}");
                cx.quit();
                return;
            }
            cx.activate(true);
        });
}
