use super::*;
use std::time::Instant;

pub(super) fn row() -> Div {
    div().flex().items_center()
}

pub(super) fn column() -> Div {
    div().flex().flex_col().min_w_0().min_h_0()
}

pub(super) fn navigation_row(
    id: impl Into<ElementId>,
    active: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let focus = window
        .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let theme = cx.theme().colors;
    row()
        .id(id)
        .track_focus(&focus)
        .w_full()
        .min_w_0()
        .gap_2()
        .px_3()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .border_l_2()
        .border_color(Hsla::transparent_black())
        .text_color(theme.muted_foreground)
        .when(active, |tab| {
            tab.bg(theme.list_active)
                .text_color(theme.foreground)
                .border_color(theme.primary)
        })
        .when(!active, |tab| {
            tab.hover(|style| style.bg(theme.list_hover).text_color(theme.foreground))
        })
        .focus(|style| style.border_b_1().border_color(theme.primary))
        .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
}

pub(super) fn icon_button(
    id: impl Into<ElementId>,
    icon: IconName,
    tooltip: &'static str,
) -> Button {
    icon_action(id, tooltip).icon(icon)
}

pub(super) fn icon_action(id: impl Into<ElementId>, tooltip: &'static str) -> Button {
    Button::new(id)
        .small()
        .ghost()
        .size_7()
        .cursor_pointer()
        .p_0()
        .tooltip(tooltip)
}

pub(super) fn trash_icon(color: Hsla) -> impl IntoElement {
    outline_icon(
        "M3 6h18M8 6V4a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2M5 6l1 14h12l1-14M10 10v6m4-6v6",
        color,
    )
}

pub(super) fn delete_button(id: impl Into<ElementId>, tooltip: &'static str, cx: &App) -> Button {
    let danger = cx.theme().danger;
    icon_action(id, tooltip)
        .custom(
            ButtonCustomVariant::new(cx)
                .hover(danger.opacity(0.12))
                .active(danger.opacity(0.20)),
        )
        .child(trash_icon(danger))
}

#[derive(IntoElement)]
pub(super) struct CopyButton {
    id: ElementId,
    tooltip: &'static str,
    value: Option<Box<dyn Fn() -> String>>,
    show_label: bool,
}

impl CopyButton {
    pub(super) fn new(
        id: impl Into<ElementId>,
        tooltip: &'static str,
        enabled: bool,
        value: impl Fn() -> String + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            tooltip,
            value: enabled.then(|| Box::new(value) as Box<dyn Fn() -> String>),
            show_label: false,
        }
    }

    pub(super) fn with_label(mut self) -> Self {
        self.show_label = true;
        self
    }
}

impl RenderOnce for CopyButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(self.id.clone(), cx, |_, _| None::<Instant>);
        let copied = self.value.is_some()
            && state
                .read(cx)
                .is_some_and(|deadline| deadline > cx.background_executor().now());
        let theme = cx.theme().colors;
        let tooltip = if copied { "Copied" } else { self.tooltip };
        let button = if self.show_label {
            text_button(self.id).ghost().tooltip(tooltip)
        } else {
            icon_action(self.id, tooltip)
        };
        button
            .when(self.value.is_none(), |button| {
                button.disabled(true).cursor_default().opacity(0.55)
            })
            .child(
                Icon::new(if copied {
                    IconName::Check
                } else {
                    IconName::Copy
                })
                .size(px(14.))
                .text_color(if copied {
                    theme.success
                } else {
                    theme.muted_foreground
                }),
            )
            .children(self.show_label.then(|| {
                div()
                    .text_color(if self.value.is_some() {
                        theme.foreground
                    } else {
                        theme.muted_foreground
                    })
                    .child(self.tooltip)
            }))
            .on_click(move |_, window, cx| {
                let Some(value) = &self.value else {
                    return;
                };
                cx.write_to_clipboard(ClipboardItem::new_string(value()));
                let delay = Duration::from_secs(2);
                let expires = cx.background_executor().now() + delay;
                let timer = cx.background_executor().timer(delay);
                state.update(cx, |deadline, cx| {
                    *deadline = Some(expires);
                    cx.notify();
                });
                let state = state.downgrade();
                window
                    .spawn(cx, async move |cx| {
                        timer.await;
                        let _ = cx.update(|window, cx| {
                            if let Some(state) = state.upgrade()
                                && *state.read(cx) == Some(expires)
                            {
                                state.update(cx, |deadline, cx| {
                                    *deadline = None;
                                    cx.notify();
                                });
                                window.refresh();
                            }
                        });
                    })
                    .detach();
            })
    }
}

pub(super) fn text_button(id: impl Into<ElementId>) -> Button {
    Button::new(id)
        .xsmall()
        .h_7()
        .rounded(px(7.))
        .px_3()
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
}

#[derive(IntoElement)]
pub(super) struct ActionButton {
    pub id: &'static str,
    pub button: Button,
    pub danger: bool,
    pub disabled: bool,
    pub reduced: bool,
}

#[derive(Default)]
struct Hover {
    from: f32,
    target: f32,
    start: Option<Instant>,
}

impl Hover {
    fn value(&self) -> f32 {
        let Some(start) = self.start else {
            return self.target;
        };
        let remaining = (1. - start.elapsed().as_secs_f32() / 0.12).max(0.);
        self.target + (self.from - self.target) * remaining.powi(3)
    }
}

impl RenderOnce for ActionButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().colors;
        if self.disabled {
            return self
                .button
                .disabled(true)
                .cursor_default()
                .bg(theme.border.opacity(0.72))
                .border_color(theme.border)
                .text_color(theme.muted_foreground);
        }
        let (base, hover, active, ink) = if self.danger {
            (
                theme.danger,
                theme.danger_hover,
                theme.danger_active,
                theme.danger_foreground,
            )
        } else {
            (
                theme.primary,
                theme.primary_hover,
                theme.primary_active,
                theme.primary_foreground,
            )
        };
        let state = window.use_keyed_state(self.id, cx, |_, _| Hover::default());
        let amount = state.read(cx).value();
        if amount != state.read(cx).target {
            window.request_animation_frame();
        }
        let color = base.blend(hover.opacity(amount));
        self.button
            .cursor_pointer()
            .custom(
                ButtonCustomVariant::new(cx)
                    .color(color)
                    .border(color)
                    .foreground(ink)
                    .hover(color)
                    .active(active),
            )
            .on_hover(move |over, window, cx| {
                state.update(cx, |state, _| {
                    state.from = state.value();
                    state.target = if *over { 1. } else { 0. };
                    state.start = (!self.reduced).then(Instant::now);
                });
                window.refresh();
            })
    }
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
            .custom(neutral.border(if active {
                theme.primary
            } else {
                Hsla::transparent_black()
            }))
            .group("panel-tab")
            .h_8()
            .px_4()
            .rounded(px(0.))
            .border_0()
            .border_b_2()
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
    text_button(id).outline().px(px(padding)).child(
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
