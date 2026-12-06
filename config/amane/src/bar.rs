use std::sync::{LazyLock, Mutex};

use amane::{
    Audio, Battery, Blend, Bluetooth, Button, Center, Color, End, Full, Image, Layer, LayerWindow,
    Link, Margin, Media, Monitor, Network, Padding, Parent, Pointer, Rectangle, Row, Scroll,
    Service, Start, Text, Vertical, Weight, Widget, Workspace, Workspaces, Zone, children,
};

use crate::anim::{self, Track};
use crate::clock::Clock;
use crate::icons;
use crate::popups::{PopupKind, Popups};
use crate::theme::{Palette, Theme};

const MEDIA_PILL_WIDTH: f32 = 252.0;

#[derive(Default, Clone)]
struct LastMedia {
    label: String,
    playing: bool,
    art_path: Option<String>,
}

static WORKSPACE_WIDTH: LazyLock<Track<i64, f32>> =
    LazyLock::new(|| Track::new(anim::WORKSPACE_SWITCH));
static WORKSPACE_COLOR: LazyLock<Track<i64, Color>> =
    LazyLock::new(|| Track::new(anim::WORKSPACE_SWITCH));
static BAR_PILL_ACTIVE: LazyLock<Track<(String, PopupKind), f32>> =
    LazyLock::new(|| Track::new(anim::OVERLAY));
static MEDIA_VISIBLE: LazyLock<Track<String, f32>> = LazyLock::new(|| Track::new(anim::OVERLAY));
static LAST_MEDIA: LazyLock<Mutex<LastMedia>> = LazyLock::new(|| Mutex::new(LastMedia::default()));

pub fn view(monitor: &Monitor) -> LayerWindow {
    let clock = Clock::read();
    let theme = Theme::current();
    let colors = theme.colors;
    let battery = Battery::read();
    let monitor_name = monitor.name.as_str();

    let mut right_widgets: Vec<Box<dyn Widget>> = Vec::new();
    if battery.present() {
        right_widgets.push(Box::new(battery_icon(&battery, colors)));
    }
    right_widgets.push(Box::new(network_button(monitor_name, colors)));
    right_widgets.push(Box::new(bluetooth_button(monitor_name, colors)));
    right_widgets.push(Box::new(volume_button(monitor_name, colors)));
    right_widgets.push(Box::new(theme_button(monitor_name, theme)));
    right_widgets.push(Box::new(power_button(monitor_name, colors)));

    LayerWindow::new()
        .width(Full)
        .height(32.0)
        .margin(Margin {
            top: 6,
            right: 8,
            bottom: 0,
            left: 8,
        })
        .space(Zone::Reserve)
        .layer(Layer::Top)
        .anchor_vertical(Vertical::Top)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(colors.bar_bg)
                .border(1.0, colors.bar_border)
                .padding(Padding {
                    top: 0.0,
                    right: 8.0,
                    bottom: 0.0,
                    left: 10.0,
                })
                .radius(12.0)
                .child(Row::new(children![
                    section(workspaces(monitor, colors), Start),
                    section(center_content(&clock.time, monitor_name, colors), Center),
                    section(
                        Row::new(right_widgets).gap(4.0).align(Center),
                        End,
                    ),
                ])),
        )
}

fn center_content(time: &str, monitor_name: &str, colors: Palette) -> Row {
    let clock_widget = Text::new(time)
        .size(13.5)
        .weight(Weight::Medium)
        .color(colors.bar_fg);

    let mut items: Vec<Box<dyn Widget>> = vec![Box::new(clock_widget)];
    if let Some(pill) = media_widget(monitor_name, colors) {
        items.push(Box::new(pill));
    }

    Row::new(items).gap(10.0).height(Parent).align(Center)
}

fn media_widget(monitor_name: &str, colors: Palette) -> Option<Rectangle> {
    let media = Media::read();
    let active = media.active();

    let has_media = active.is_some_and(|player| {
        !player.title().is_empty() || !player.artist().is_empty() || player.playing()
    });

    let snapshot = if let Some(player) = active.filter(|_| has_media) {
        let title = player.title();
        let artist = player.artist();
        let label = match (!title.is_empty(), !artist.is_empty()) {
            (true, true) => format!("{title} · {artist}"),
            (true, false) => title.to_string(),
            (false, true) => artist.to_string(),
            (false, false) => {
                if player.identity().is_empty() {
                    String::from("Playing")
                } else {
                    player.identity().to_string()
                }
            }
        };
        let art_path = player
            .art_url()
            .strip_prefix("file://")
            .filter(|p| p.starts_with('/'))
            .map(str::to_string);
        let next = LastMedia {
            label,
            playing: player.playing(),
            art_path,
        };
        *LAST_MEDIA.lock().unwrap_or_else(|e| e.into_inner()) = next.clone();
        next
    } else {
        LAST_MEDIA.lock().unwrap_or_else(|e| e.into_inner()).clone()
    };
    drop(media);

    let reveal = MEDIA_VISIBLE.step(monitor_name.to_string(), if has_media { 1.0 } else { 0.0 });
    if reveal <= 0.0 {
        return None;
    }

    let popup_open = Popups::is_open_on(PopupKind::Media, monitor_name);
    let active_t = BAR_PILL_ACTIVE.step(
        (monitor_name.to_string(), PopupKind::Media),
        if popup_open { 1.0 } else { 0.0 },
    );
    let idle_fill = anim::scale_alpha(colors.bar_fg, 0.08);
    let fill = Color::blend(idle_fill, colors.bar_pill_active, active_t);

    let art = match &snapshot.art_path {
        Some(path) => Rectangle::new()
            .width(16.0)
            .height(16.0)
            .radius(4.0)
            .fill(Image::cover(path).thumbnail(32, 32)),
        None => Rectangle::new()
            .width(16.0)
            .height(16.0)
            .align_child(Center, Center)
            .child(icons::music_note(
                13.5,
                if snapshot.playing {
                    colors.accent
                } else {
                    colors.bar_fg_muted
                },
            )),
    };

    let play_icon = if snapshot.playing {
        icons::pause(11.5, colors.bar_fg)
    } else {
        icons::play(11.5, colors.bar_fg)
    };

    let target = monitor_name.to_string();
    let inner = Rectangle::new()
        .width(MEDIA_PILL_WIDTH)
        .height(24.0)
        .radius(8.0)
        .fill(fill)
        .padding(Padding {
            top: 0.0,
            right: 6.0,
            bottom: 0.0,
            left: 8.0,
        })
        .align_child(Start, Center)
        .cursor(Pointer)
        .on_click(move |button| match button {
            Button::Right => Media::play_pause(),
            _ => Popups::toggle_on(PopupKind::Media, &target),
        })
        .child(
            Row::new(children![
                art,
                Rectangle::new()
                    .width(146.0)
                    .height(Parent)
                    .align_child(Start, Center)
                    .child(
                        Text::new(snapshot.label)
                            .size(12.0)
                            .weight(Weight::Medium)
                            .color(colors.bar_fg)
                            .elide(),
                    ),
                Row::new(children![
                    media_control_button(icons::prev(11.0, colors.bar_fg_muted), || {
                        Media::previous();
                    }),
                    media_control_button(play_icon, || Media::play_pause()),
                    media_control_button(icons::next(11.0, colors.bar_fg_muted), || {
                        Media::next();
                    }),
                ])
                .gap(2.0)
                .align(Center),
            ])
            .gap(6.0)
            .align(Center),
        );

    Some(
        Rectangle::new()
            .width(MEDIA_PILL_WIDTH * reveal)
            .height(24.0)
            .radius(8.0)
            .clip()
            .opacity(reveal)
            .align_child(Start, Center)
            .child(inner),
    )
}

fn media_control_button(icon: impl Widget + 'static, on_click: impl Fn() + 'static) -> Rectangle {
    Rectangle::new()
        .width(20.0)
        .height(20.0)
        .radius(6.0)
        .align_child(Center, Center)
        .cursor(Pointer)
        .on_click(move |_| on_click())
        .child(icon)
}

fn section(content: impl Widget + 'static, align: impl Into<amane::Align>) -> Rectangle {
    Rectangle::new()
        .width(Parent)
        .height(Parent)
        .align_child(align, Center)
        .child(content)
}

fn bar_icon_button(
    monitor_name: &str,
    kind: PopupKind,
    active: bool,
    colors: Palette,
    icon: impl Widget + 'static,
    on_click: impl Fn(Button) + 'static,
) -> Rectangle {
    let amount = BAR_PILL_ACTIVE.step((monitor_name.to_string(), kind), if active { 1.0 } else { 0.0 });
    let fill = anim::scale_alpha(colors.bar_pill_active, amount);

    Rectangle::new()
        .width(30.0)
        .height(24.0)
        .radius(8.0)
        .fill(fill)
        .align_child(Center, Center)
        .cursor(Pointer)
        .on_click(on_click)
        .child(icon)
}

fn battery_icon(battery: &Battery, colors: Palette) -> Rectangle {
    let percent = battery.percent();
    let charging = battery.charging();
    let fill_color = if charging {
        colors.success
    } else if percent <= 20 {
        colors.danger
    } else if percent <= 40 {
        colors.warning
    } else {
        colors.bar_fg
    };

    Rectangle::new()
        .width(28.0)
        .height(24.0)
        .align_child(Center, Center)
        .child(icons::battery(17.0, percent, charging, colors.bar_fg, fill_color))
}

fn network_button(monitor_name: &str, colors: Palette) -> Rectangle {
    let network = Network::read();
    let enabled = network.wifi_enabled();
    let link = network.link();
    let strength = network.strength();
    let active = Popups::is_open_on(PopupKind::Network, monitor_name);

    let icon = match link {
        Link::Wired => icons::ethernet(16.0, colors.bar_fg),
        Link::Wifi => icons::wifi(
            16.0,
            strength,
            enabled,
            true,
            colors.bar_fg,
            colors.bar_fg_muted,
        ),
        Link::Other => icons::ethernet(16.0, colors.accent),
        Link::Offline => icons::wifi(
            16.0,
            0,
            enabled,
            false,
            colors.bar_fg,
            colors.bar_fg_muted,
        ),
    };

    let target = monitor_name.to_string();
    bar_icon_button(monitor_name, PopupKind::Network, active, colors, icon, move |button| match button {
        Button::Right => Network::set_wifi(!enabled),
        _ => Popups::toggle_on(PopupKind::Network, &target),
    })
}

fn bluetooth_button(monitor_name: &str, colors: Palette) -> Rectangle {
    let bluetooth = Bluetooth::read();
    let available = bluetooth.available();
    let powered = bluetooth.powered();
    let connected = bluetooth.devices().iter().any(|d| d.connected());
    let active = Popups::is_open_on(PopupKind::Bluetooth, monitor_name);

    let icon = icons::bluetooth(
        16.0,
        available && powered,
        connected,
        colors.bar_fg,
        colors.bar_fg_muted,
        colors.accent,
    );

    let target = monitor_name.to_string();
    bar_icon_button(monitor_name, PopupKind::Bluetooth, active, colors, icon, move |button| match button {
        Button::Right if available => Bluetooth::set_powered(!powered),
        _ => Popups::toggle_on(PopupKind::Bluetooth, &target),
    })
}

fn volume_button(monitor_name: &str, colors: Palette) -> Rectangle {
    let audio = Audio::read();
    let level = audio.volume();
    let muted = audio.muted();
    let active = Popups::is_open_on(PopupKind::Audio, monitor_name);

    let icon = icons::volume(16.0, level, muted, colors.bar_fg, colors.bar_fg_muted);

    let target = monitor_name.to_string();
    bar_icon_button(monitor_name, PopupKind::Audio, active, colors, icon, move |button| match button {
        Button::Right | Button::Middle => Audio::toggle_mute(),
        Button::Left => Popups::toggle_on(PopupKind::Audio, &target),
    })
    .on_scroll(scroll_volume)
}

fn theme_button(monitor_name: &str, theme: &'static Theme) -> Rectangle {
    let colors = theme.colors;
    let active = Popups::is_open_on(PopupKind::Theme, monitor_name);
    let icon = icons::theme(15.5, theme.appearance, colors.bar_fg);

    let target = monitor_name.to_string();
    bar_icon_button(monitor_name, PopupKind::Theme, active, colors, icon, move |button| match button {
        Button::Right => {
            Theme::next();
        }
        _ => Popups::toggle_on(PopupKind::Theme, &target),
    })
}

fn power_button(monitor_name: &str, colors: Palette) -> Rectangle {
    let active = Popups::is_open_on(PopupKind::Power, monitor_name);
    let icon = icons::power(15.5, colors.bar_fg);

    let target = monitor_name.to_string();
    bar_icon_button(monitor_name, PopupKind::Power, active, colors, icon, move |_| {
        Popups::toggle_on(PopupKind::Power, &target);
    })
}

fn workspaces(monitor: &Monitor, colors: Palette) -> Row {
    let workspaces = Workspaces::read();
    let all = workspaces.list();

    WORKSPACE_WIDTH.retain(|id| all.iter().any(|w| w.id() == *id));
    WORKSPACE_COLOR.retain(|id| all.iter().any(|w| w.id() == *id));

    let mut buttons: Vec<Box<dyn Widget>> = Vec::new();

    for workspace in all {
        if workspace.output() != Some(monitor.name.as_str()) {
            continue;
        }
        buttons.push(Box::new(workspace_button(workspace, colors)));
    }

    Row::new(buttons).gap(6.0).height(Parent).align(Center)
}

fn workspace_button(workspace: &Workspace, colors: Palette) -> Rectangle {
    let focused = workspace.focused();
    let target_fill = if focused {
        colors.workspace_active
    } else if workspace.urgent() {
        colors.workspace_urgent
    } else {
        colors.workspace_inactive
    };

    let id = workspace.id();
    let pill_width = WORKSPACE_WIDTH.step(id, if focused { 24.0 } else { 8.0 });
    let fill = WORKSPACE_COLOR.step(id, target_fill);

    Rectangle::new()
        .width(pill_width)
        .height(20.0)
        .align_child(Center, Center)
        .cursor(Pointer)
        .on_click(move |_| Workspaces::focus(id))
        .child(
            Rectangle::new()
                .width(pill_width)
                .height(6.0)
                .radius(Full)
                .fill(fill),
        )
}

fn scroll_volume(scroll: Scroll) {
    let volume = i32::from(Audio::read().volume());
    let step = if scroll.y < 0.0 { 5 } else { -5 };
    Audio::set_volume((volume + step).clamp(0, 100) as u8);
}
