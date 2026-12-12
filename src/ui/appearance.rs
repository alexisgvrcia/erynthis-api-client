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
    let (ground, surface, ink, muted, border, danger) = if mode.is_dark() {
        (0x1c1c1c, 0x171717, 0xe4e4e7, 0x92929b, 0x29292e, 0xf87171)
    } else {
        (0xeeeef0, 0xf7f7f8, 0x202124, 0x71717a, 0xdedee2, 0xdc2626)
    };
    theme.background = rgb(surface).into();
    theme.secondary = rgb(ground).into();
    theme.title_bar = theme.secondary;
    theme.sidebar = theme.secondary;
    theme.popover = theme.background;
    theme.foreground = rgb(ink).into();
    theme.caret = theme.foreground;
    theme.popover_foreground = theme.foreground;
    theme.secondary_foreground = theme.foreground;
    theme.muted_foreground = rgb(muted).into();
    theme.border = rgb(border).into();
    theme.input = theme.border.opacity(0.6);
    theme.secondary_hover = theme.border;
    theme.secondary_active = theme.secondary.blend(theme.foreground.opacity(0.12));
    theme.accent = theme.secondary;
    theme.accent_foreground = theme.foreground;
    theme.list_active = theme.background;
    theme.list_hover = theme.secondary.blend(theme.foreground.opacity(0.055));
    theme.danger = rgb(danger).into();
    theme.danger_foreground = if mode.is_dark() {
        theme.background
    } else {
        white()
    };
    theme.danger_hover = rgb(if mode.is_dark() { 0xf98a8a } else { 0xc51e1e }).into();
    theme.danger_active = rgb(if mode.is_dark() { 0xf56565 } else { 0xa91616 }).into();
    theme.success = rgb(if mode.is_dark() { 0x86efac } else { 0x15803d }).into();
    theme.primary = rgb(0x3762e3).into();
    theme.primary_hover = rgb(0x4a72e5).into();
    theme.primary_active = rgb(0x2647ad).into();
    theme.primary_foreground = white();
    theme.ring = theme.primary;
    theme.drag_border = theme.primary;
    theme.selection = theme.primary.opacity(0.35);
    theme.scrollbar_thumb = theme.border;
    theme.scrollbar_thumb_hover = theme.muted_foreground;
    theme.tab_foreground = theme.muted_foreground;
    theme.tab_active_foreground = theme.foreground;
    theme.shadow = false;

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
        _ if mode.is_dark() => [0xffffff, 0xe0e0e0, 0xffffff, 0xa0a0a0],
        _ => [0x404040, 0x404040, 0x000000, 0x707070],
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
