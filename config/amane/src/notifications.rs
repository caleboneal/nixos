use std::sync::LazyLock;
use std::time::{Duration, SystemTime};

use amane::{
    Center, Column, Horizontal, Image, Layer, LayerWindow, Margin, Notification, Notifications,
    Parent, Pointer, Rectangle, Row, Service, Shadow, Start, Text, Urgency, Vertical, Weight,
    Widget, children,
};

use crate::anim::{self, Track};
use crate::icons;
use crate::theme::{Palette, Theme};

const POPUP_SECS: u64 = 6;
const CARD_HEIGHT: f32 = 96.0;
const CARD_GAP: f32 = 8.0;

static CARD_ANIM: LazyLock<Track<u32, f32>> = LazyLock::new(|| Track::new(anim::OVERLAY));

/// Keeps notification popups redrawing so timed-out cards disappear.
struct Tick;

impl Service for Tick {
    fn new() -> Self {
        Self
    }

    fn interval() -> Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        true
    }
}

pub fn view() -> LayerWindow {
    let _tick = Tick::read();
    let notifications = Notifications::read();
    let colors = Theme::current().colors;
    let now = SystemTime::now();
    let list = notifications.list();

    CARD_ANIM.retain(|id| list.iter().any(|n| n.id() == *id));

    let mut cards: Vec<Box<dyn Widget>> = Vec::new();
    for notification in list {
        let id = notification.id();
        let age = now
            .duration_since(notification.received())
            .unwrap_or(Duration::ZERO);
        let expired = age >= Duration::from_secs(POPUP_SECS);
        let progress = if expired {
            match CARD_ANIM.step_if_present(&id, 0.0) {
                Some(v) if v > 0.0 => v,
                _ => {
                    CARD_ANIM.remove(&id);
                    continue;
                }
            }
        } else {
            CARD_ANIM.enter(id, 0.0, 1.0)
        };
        cards.push(Box::new(card(notification, colors, progress)));
    }

    let count = cards.len();
    let height = if count == 0 {
        1.0
    } else {
        count as f32 * (CARD_HEIGHT + CARD_GAP) - CARD_GAP
    };

    LayerWindow::new()
        .width(380.0)
        .height(height)
        .margin(Margin {
            top: 48,
            right: 10,
            bottom: 0,
            left: 0,
        })
        .anchor_vertical(Vertical::Top)
        .anchor_horizontal(Horizontal::Right)
        .layer(Layer::Overlay)
        .visible(count > 0)
        .child(Column::new(cards).gap(CARD_GAP).width(Parent))
}

fn card(notification: &Notification, colors: Palette, progress: f32) -> Rectangle {
    let border = match notification.urgency() {
        Urgency::Critical => colors.danger,
        _ => colors.border_focus,
    };

    let id = notification.id();
    let summary = notification.summary().to_string();
    let body = notification.body().to_string();
    let app = notification.app_name().to_string();

    let mut actions: Vec<Box<dyn Widget>> = Vec::new();
    for action in notification.actions() {
        let key = action.key().to_string();
        let label = action.label().to_string();
        actions.push(Box::new(
            Rectangle::new()
                .width(88.0)
                .height(26.0)
                .radius(6.0)
                .fill(colors.surface)
                .align_child(Center, Center)
                .cursor(Pointer)
                .on_click(move |_| Notifications::invoke(id, &key))
                .child(Text::new(label).size(12.0).color(colors.fg)),
        ));
    }

    let header = Row::new(children![
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .align_child(Start, Center)
            .child(
                Text::new(if app.is_empty() {
                    String::from("Notification")
                } else {
                    app
                })
                .size(11.0)
                .color(colors.fg_muted)
                .elide(),
            ),
        Rectangle::new()
            .width(24.0)
            .height(Parent)
            .radius(6.0)
            .align_child(Center, Center)
            .cursor(Pointer)
            .on_click(move |_| Notifications::dismiss(id))
            .child(icons::close(12.0, colors.fg_muted)),
    ])
    .height(18.0);

    let mut content: Vec<Box<dyn Widget>> = Vec::new();
    content.push(Box::new(header));
    content.push(Box::new(
        Text::new(summary)
            .size(13.5)
            .weight(Weight::Medium)
            .color(colors.fg)
            .elide(),
    ));
    if !body.is_empty() {
        content.push(Box::new(
            Text::new(body)
                .size(12.0)
                .color(colors.fg_muted)
                .wrap()
                .max_lines(2)
                .elide(),
        ));
    }
    if !actions.is_empty() {
        content.push(Box::new(Row::new(actions).gap(8.0)));
    }

    let text_column = Column::new(content).gap(4.0).width(Parent);

    let body_row = match image_path(notification) {
        Some(path) => Row::new(children![
            Rectangle::new()
                .width(48.0)
                .height(48.0)
                .radius(8.0)
                .fill(Image::contain(path)),
            text_column,
        ])
        .gap(10.0)
        .align(Start),
        None => Row::new(children![text_column]).align(Start),
    };

    Rectangle::new()
        .width(Parent)
        .height(CARD_HEIGHT)
        .radius(12.0)
        .fill(colors.bg)
        .border(1.5, border)
        .shadow(
            Shadow::drop(colors.shadow)
                .blur(18.0)
                .offset(0.0, 6.0),
        )
        .padding(10.0)
        .opacity(progress)
        .translate((1.0 - progress) * 24.0, 0.0)
        .cursor(Pointer)
        .on_click(move |_| Notifications::click(id))
        .child(body_row)
}

fn image_path(notification: &Notification) -> Option<String> {
    for raw in [notification.image(), notification.icon()] {
        if raw.is_empty() {
            continue;
        }
        let path = raw.strip_prefix("file://").unwrap_or(raw);
        if path.starts_with('/') {
            return Some(path.to_string());
        }
    }
    None
}
