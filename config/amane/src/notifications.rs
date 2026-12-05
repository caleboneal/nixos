use std::time::{Duration, SystemTime};

use amane::{
    Center, Color, Column, Horizontal, Image, Layer, LayerWindow, Margin, Notification,
    Notifications, Padding, Parent, Rectangle, Row, Service, Start, Text, Urgency, Vertical, Widget,
    children,
};

// Ayu Dark
const BG: &str = "#0d1017";
const FG: Color = Color::rgb(0xbf, 0xbd, 0xb6);
const MUTED_FG: Color = Color::rgb(0x8a, 0x91, 0x99);
const SURFACE: &str = "#151a23";
const CRITICAL: &str = "#d95757";
const ACCENT: &str = "#39bae6";

const POPUP_SECS: u64 = 6;
const CARD_HEIGHT: f32 = 96.0;
const CARD_GAP: f32 = 8.0;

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
    let now = SystemTime::now();

    let mut cards: Vec<Box<dyn Widget>> = Vec::new();
    for notification in notifications.list() {
        let age = now
            .duration_since(notification.received())
            .unwrap_or(Duration::ZERO);
        if age > Duration::from_secs(POPUP_SECS) {
            continue;
        }
        cards.push(Box::new(card(notification)));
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
            top: 50,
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

fn card(notification: &Notification) -> Rectangle {
    let border = match notification.urgency() {
        Urgency::Critical => CRITICAL,
        _ => ACCENT,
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
                .fill(SURFACE)
                .align_child(Center, Center)
                .on_click(move |_| Notifications::invoke(id, &key))
                .child(Text::new(label).size(12.0).color(FG)),
        ));
    }

    let header = Row::new(children![
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .align_child(Start, Center)
            .child(
                Text::new(if app.is_empty() {
                    String::from("notification")
                } else {
                    app
                })
                .size(11.0)
                .color(MUTED_FG)
                .elide(),
            ),
        Rectangle::new()
            .width(28.0)
            .height(Parent)
            .align_child(Center, Center)
            .on_click(move |_| Notifications::dismiss(id))
            .child(Text::new("✕").size(12.0).color(MUTED_FG)),
    ])
    .height(18.0);

    let mut content: Vec<Box<dyn Widget>> = Vec::new();
    content.push(Box::new(header));
    content.push(Box::new(
        Text::new(summary).size(14.0).color(FG).elide(),
    ));
    if !body.is_empty() {
        content.push(Box::new(
            Text::new(body).size(12.0).color(MUTED_FG).wrap().max_lines(2).elide(),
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
        .fill(BG)
        .border(2.0, border)
        .padding(Padding {
            top: 10.0,
            right: 10.0,
            bottom: 10.0,
            left: 10.0,
        })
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
