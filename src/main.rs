use std::path::PathBuf;

use gpui_kit::component::{Theme, ThemeRegistry, TitleBar};
use gpui_kit::{
    App, AppContext, SharedString, WindowBounds, WindowDecorations,
    WindowOptions, px, size,
};
use gpui_kit::{application, assets, init, open_window};

use crate::backend::Backend;

use crate::root::Root;
mod backend;
mod dialog;
mod entity;
mod main_content;
mod root;
mod side_bar;
mod title_bar;

pub fn init_theme(cx: &mut App) {
    let theme_name = SharedString::from("Ayu Dark");
    // Load and watch themes from ./themes directory
    ThemeRegistry::watch_dir(
        PathBuf::from("/usr/share/ralendar/theme"),
        cx,
        move |cx| {
            if let Some(theme) = ThemeRegistry::global(cx)
                .themes()
                .get(&theme_name)
                .cloned()
            {
                Theme::update(cx, |current| {
                    current.apply_config(&theme)
                });
            }
        },
    )
    .unwrap()
}

fn init_global(cx: &mut App) {
    cx.set_global(Backend::new());
}

fn main() {
    std::env::var("WAYLAND_DISPLAY")
        .expect("$WAYLAND_DISPLAY not exist!");

    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        init_theme(cx);
        init_global(cx);

        gpui_kit::component::set_locale("zh-CN");

        open_window(
            WindowOptions {
                window_decorations: Some(WindowDecorations::Client),
                window_bounds: Some(WindowBounds::centered(
                    size(px(1200.), px(700.)),
                    cx,
                )),
                ..TitleBar::window_options()
            },
            cx,
            |window, cx| cx.new(|cx| Root::new(window, cx)),
        )
        .expect("Failed to open window");
    });
}
