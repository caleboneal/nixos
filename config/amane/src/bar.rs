use std::sync::LazyLock;

use amane::{
    Audio, Battery, Bluetooth, Button, Center, Color, End, Full, Layer, LayerWindow, Link, Margin,
    Monitor, Network, Padding, Parent, Pointer, Rectangle, Row, Scroll, Service, Start, Text,
    Vertical, Weight, Widget, Workspace, Workspaces, Zone, children,
};

use crate::anim::{self, Track};
use crate::clock::Clock;
use crate::icons;
use crate::popups::{PopupKind, Popups};
use crate::theme::{Palette, Theme};

static WORKSPACE_WIDTH: LazyLock<Track<i64, f32>> =
    LazyLock::new(|| Track::new(anim::WORKSPACE_SWITCH));
static WORKSPACE_COLOR: LazyLock<Track<i64, Color>> =
    LazyLock::new(|| Track::new(anim::WORKSPACE_SWITCH));
static BAR_PILL_ACTIVE: LazyLock<Track<PopupKind, f32>> =
    LazyLock::new(|| Track::new(anim::OVERLAY));

pub fn view(monitor: &Monitor) -> LayerWindow {
    let clock = Clock::read();
    let theme = Theme::current();
    let colors = theme.colors;
    let battery = Battery::read();

    let mut right_widgets: Vec<Box<dyn Widget>> = Vec::new();
    if battery.present() {
        right_widgets.push(Box::new(battery_icon(&battery, colors)));
    }
    right_widgets.push(Box::new(network_button(colors)));
    right_widgets.push(Box::new(bluetooth_button(colors)));
    right_widgets.push(Box::new(volume_button(colors)));
    right_widgets.push(Box::new(theme_button(theme)));
    right_widgets.push(Box::new(power_button(colors)));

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
                    section(
                        Text::new(&clock.time)
                            .size(13.5)
                            .weight(Weight::Medium)
                            .color(colors.bar_fg),
                        Center,
                    ),
                    section(
                        Row::new(right_widgets).gap(4.0).align(Center),
                        End,
                    ),
                ])),
        )
}

fn section(content: impl Widget + 'static, align: impl Into<amane::Align>) -> Rectangle {
    Rectangle::new()
        .width(Parent)
        .height(Parent)
        .align_child(align, Center)
        .child(content)
}

fn bar_icon_button(
    kind: PopupKind,
    active: bool,
    colors: Palette,
    icon: impl Widget + 'static,
    on_click: impl Fn(Button) + 'static,
) -> Rectangle {
    let amount = BAR_PILL_ACTIVE.step(kind, if active { 1.0 } else { 0.0 });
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

fn network_button(colors: Palette) -> Rectangle {
    let network = Network::read();
    let enabled = network.wifi_enabled();
    let link = network.link();
    let strength = network.strength();
    let active = Popups::is_open(PopupKind::Network);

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

    bar_icon_button(PopupKind::Network, active, colors, icon, move |button| match button {
        Button::Right => Network::set_wifi(!enabled),
        _ => Popups::toggle(PopupKind::Network),
    })
}

fn bluetooth_button(colors: Palette) -> Rectangle {
    let bluetooth = Bluetooth::read();
    let available = bluetooth.available();
    let powered = bluetooth.powered();
    let connected = bluetooth.devices().iter().any(|d| d.connected());
    let active = Popups::is_open(PopupKind::Bluetooth);

    let icon = icons::bluetooth(
        16.0,
        available && powered,
        connected,
        colors.bar_fg,
        colors.bar_fg_muted,
        colors.accent,
    );

    bar_icon_button(PopupKind::Bluetooth, active, colors, icon, move |button| match button {
        Button::Right if available => Bluetooth::set_powered(!powered),
        _ => Popups::toggle(PopupKind::Bluetooth),
    })
}

fn volume_button(colors: Palette) -> Rectangle {
    let audio = Audio::read();
    let level = audio.volume();
    let muted = audio.muted();
    let active = Popups::is_open(PopupKind::Audio);

    let icon = icons::volume(16.0, level, muted, colors.bar_fg, colors.bar_fg_muted);

    bar_icon_button(PopupKind::Audio, active, colors, icon, move |button| match button {
        Button::Right | Button::Middle => Audio::toggle_mute(),
        Button::Left => Popups::toggle(PopupKind::Audio),
    })
    .on_scroll(scroll_volume)
}

fn theme_button(theme: &'static Theme) -> Rectangle {
    let colors = theme.colors;
    let active = Popups::is_open(PopupKind::Theme);
    let icon = icons::theme(15.5, theme.appearance, colors.bar_fg);

    bar_icon_button(PopupKind::Theme, active, colors, icon, |button| match button {
        Button::Right => {
            Theme::next();
        }
        _ => Popups::toggle(PopupKind::Theme),
    })
}

fn power_button(colors: Palette) -> Rectangle {
    let active = Popups::is_open(PopupKind::Power);
    let icon = icons::power(15.5, colors.bar_fg);

    bar_icon_button(PopupKind::Power, active, colors, icon, |_| {
        Popups::toggle(PopupKind::Power);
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
