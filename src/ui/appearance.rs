use super::*;
use crate::workspace::Settings;

pub(super) const LIGHT_SYNTAX: &[(&str, &str)] = &[
    ("erynthis-light", "Erynthis Light"),
    ("github-light", "GitHub Light"),
    ("one-light", "One Light"),
    ("vitesse-light", "Vitesse Light"),
];

pub(super) const DARK_SYNTAX: &[(&str, &str)] = &[
    ("erynthis-dark", "Erynthis Dark"),
    ("catppuccin-mocha", "Catppuccin Mocha"),
    ("github-dark", "GitHub Dark"),
    ("one-dark-pro", "One Dark Pro"),
    ("tokyo-night", "Tokyo Night"),
    ("vesper", "Vesper"),
    ("vitesse-dark", "Vitesse Dark"),
];

pub(super) fn apply_appearance(settings: &Settings, window: &mut Window, cx: &mut App) {
    let mode = match settings.theme {
        Appearance::Light => ThemeMode::Light,
        Appearance::Dark => ThemeMode::Dark,
        Appearance::System => window.appearance().into(),
    };
    Theme::change(mode, Some(window), cx);
    let theme = Theme::global_mut(cx);
    let (ground, surface, ink, muted, border, hover, selected) = if mode.is_dark() {
        (
            0x1c1c1c, 0x171717, 0xe4e4e7, 0xa3a3ab, 0x303036, 0x252528, 0x2c2c33,
        )
    } else {
        (
            0xeeeef0, 0xf7f7f8, 0x202124, 0x62626c, 0xdedee2, 0xe7e7ec, 0xffffff,
        )
    };
    theme.background = rgb(ground).into();
    theme.title_bar = theme.background;
    theme.popover = rgb(surface).into();
    theme.foreground = rgb(ink).into();
    theme.muted_foreground = rgb(muted).into();
    theme.border = rgb(border).into();
    theme.input = theme.border;
    theme.secondary = rgb(surface).into();
    theme.secondary_hover = rgb(hover).into();
    theme.accent = rgb(hover).into();
    theme.list_active = rgb(selected).into();
    theme.primary = rgb(0x3762e3).into();
    theme.primary_hover = rgb(0x2d52ca).into();
    theme.primary_active = rgb(0x2647ad).into();
    theme.primary_foreground = white();
    theme.ring = theme.primary;
    theme.tab_foreground = theme.muted_foreground;
    theme.tab_active_foreground = theme.foreground;

    let palette = if mode.is_dark() {
        &settings.dark_theme
    } else {
        &settings.light_theme
    };
    let [property, string, number, keyword] = match palette.as_str() {
        "catppuccin-mocha" => [0x89b4fa, 0xa6e3a1, 0xfab387, 0xfab387],
        "github-dark" => [0xffab70, 0x9ecbff, 0x79b8ff, 0xf97583],
        "one-dark-pro" => [0xe06c75, 0x98c379, 0xd19a66, 0xc678dd],
        "tokyo-night" => [0x73daca, 0x9ece6a, 0xff9e64, 0xff9e64],
        "vesper" => [0xffffff, 0x99ffe4, 0xffc799, 0xffc799],
        "vitesse-dark" => [0xb8a965, 0xc98a7d, 0x4c9a91, 0x4d9375],
        "github-light" => [0xa94d0c, 0x032f62, 0x005cc5, 0xb51f36],
        "one-light" => [0xac3432, 0x3c742e, 0x815700, 0xa626a4],
        "vitesse-light" => [0x765f16, 0x874739, 0x256574, 0x1e754f],
        _ if mode.is_dark() => [0xf4f4f5, 0xbebec6, 0xe4e4e7, 0xe4e4e7],
        _ => [0x202124, 0x50505a, 0x141417, 0x141417],
    };
    let token = |color| {
        serde_json::from_value(serde_json::json!({ "color": format!("#{color:06x}") })).ok()
    };
    let (background, foreground) = (theme.popover, theme.foreground);
    let highlight = &mut Arc::make_mut(&mut theme.highlight_theme).style;
    highlight.editor_background = Some(background);
    highlight.editor_foreground = Some(foreground);
    highlight.syntax.property = token(property);
    highlight.syntax.string = token(string);
    highlight.syntax.number = token(number);
    highlight.syntax.keyword = token(keyword);
    highlight.syntax.constant = token(keyword);
}
