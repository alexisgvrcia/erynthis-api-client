use super::*;

pub(super) fn row() -> Div {
    div().flex().items_center()
}

pub(super) fn column() -> Div {
    div().flex().flex_col().min_w_0().min_h_0()
}

pub(super) fn icon_button(
    id: impl Into<ElementId>,
    icon: IconName,
    tooltip: &'static str,
) -> Button {
    Button::new(id).small().ghost().icon(icon).tooltip(tooltip)
}

pub(super) fn toolbar(cx: &App) -> Div {
    row()
        .flex_shrink_0()
        .px_4()
        .border_b_1()
        .border_color(cx.theme().border.opacity(0.4))
}

pub(super) fn panel_tabs(
    id: &'static str,
    labels: impl IntoIterator<Item = impl Into<SharedString>>,
    selected: usize,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let theme = cx.theme().colors;
    let on_click = Rc::new(on_click);
    let neutral = ButtonCustomVariant::new(cx);
    toolbar(cx).children(labels.into_iter().enumerate().map(|(index, label)| {
        let on_click = on_click.clone();
        let active = index == selected;
        Button::new((id, index))
            .xsmall()
            .custom(neutral)
            .group("panel-tab")
            .h_8()
            .px_4()
            .rounded(px(0.))
            .border_0()
            .border_b_2()
            .border_color(if active {
                theme.primary
            } else {
                Hsla::transparent_black()
            })
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .child(
                div()
                    .text_color(if active {
                        theme.foreground
                    } else {
                        theme.muted_foreground
                    })
                    .group_hover("panel-tab", move |style| style.text_color(theme.foreground))
                    .child(label.into()),
            )
            .on_click(move |_, window, cx| on_click(&index, window, cx))
    }))
}

pub(super) fn selector(
    id: impl Into<ElementId>,
    width: f32,
    label: impl IntoElement,
    cx: &App,
) -> Button {
    let padding = 10.0;
    Button::new(id)
        .xsmall()
        .outline()
        .h_8()
        .px(px(padding))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .child(
            row()
                .w(px(width - 2.0 - padding * 2.0))
                .gap_1p5()
                .child(div().flex_1().min_w_0().truncate().child(label))
                .child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(14.))
                        .text_color(cx.theme().muted_foreground),
                ),
        )
}

pub(super) fn outline_icon(path: &str, color: Hsla) -> impl IntoElement {
    let color = u32::from(Rgba::from(color)) >> 8;
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="28" height="28" viewBox="0 0 24 24"><path d="{path}" fill="none" stroke="#{color:06x}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></svg>"##
    );
    img(Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        svg.into_bytes(),
    )))
    .size(px(14.))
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
        Button::new(id)
            .xsmall()
            .outline()
            .h_8()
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

pub(super) fn empty(
    icon: IconName,
    title: &'static str,
    subtitle: &'static str,
    cx: &App,
) -> impl IntoElement {
    column()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_1()
        .px_4()
        .text_center()
        .text_xs()
        .text_color(cx.theme().muted_foreground)
        .child(
            Icon::new(icon)
                .size_6()
                .mb_1()
                .text_color(cx.theme().muted_foreground.opacity(0.6)),
        )
        .child(div().font_weight(FontWeight::MEDIUM).child(title))
        .when(!subtitle.is_empty(), |view| view.child(subtitle))
}
