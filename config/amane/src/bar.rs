use amane::{
    Audio, Bluetooth, Button, Center, Color, End, Full, Layer, LayerWindow, Link, Margin, Monitor,
    Network, Padding, Parent, Rectangle, Row, Scroll, Service, Start, Text, Vertical, Widget,
    Workspace, Workspaces, Zone, children,
};

use crate::clock::Clock;

// Ayu Dark
const BG: &str = "#00000000";
const FG: Color = Color::rgb(0x0f, 0x07, 0x17);
const ACCENT: &str = "#39bae6";
const MUTED: &str = "#1b1f29";
const URGENT: &str = "#d95757";
const MAGENTA: &str = "#d2a6ff";

pub fn view(monitor: &Monitor) -> LayerWindow {
    let clock = Clock::read();

    LayerWindow::new()
        .width(Full)
        .height(24.0)
        .margin(Margin {
            top: 5,
            right: 5,
            bottom: 0,
            left: 5,
        })
        .space(Zone::Reserve)
        .layer(Layer::Top)
        .anchor_vertical(Vertical::Top)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(BG)
                .padding(Padding {
                    top: 0.0,
                    right: 10.0,
                    bottom: 0.0,
                    left: 10.0,
                })
                .radius(12.0)
                .child(Row::new(children![
                    section(workspaces(monitor), Start),
                    section(Text::new(&clock.time).size(14.0).color(FG), Center),
                    section(
                        Row::new(children![
                            wifi_widget(),
                            bluetooth_widget(),
                            volume_widget(),
                        ])
                        .gap(14.0)
                        .align(Center),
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

fn status_chip(
    width: f32,
    label: String,
    on_click: impl Fn(Button) + Send + Sync + 'static,
) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(Parent)
        .align_child(Center, Center)
        .on_click(on_click)
        .child(Text::new(label).size(13.0).color(FG).elide())
}

fn wifi_widget() -> Rectangle {
    let network = Network::read();

    let label = if !network.wifi_enabled() {
        String::from("Wi‑Fi off")
    } else if network.connecting() {
        String::from("connecting…")
    } else {
        match network.link() {
            Link::Offline => String::from("offline"),
            Link::Wired => String::from("wired"),
            Link::Wifi => {
                let ssid = network.ssid();
                let short = if ssid.chars().count() > 12 {
                    format!("{}…", ssid.chars().take(11).collect::<String>())
                } else {
                    ssid.to_string()
                };
                format!("{short} {}%", network.strength())
            }
            Link::Other => String::from("net"),
        }
    };

    let enabled = network.wifi_enabled();
    status_chip(130.0, label, move |_| Network::set_wifi(!enabled))
}

fn bluetooth_widget() -> Rectangle {
    let bluetooth = Bluetooth::read();

    let label = if !bluetooth.available() {
        String::from("BT —")
    } else if !bluetooth.powered() {
        String::from("BT off")
    } else {
        let connected: Vec<_> = bluetooth
            .devices()
            .into_iter()
            .filter(|device| device.connected())
            .collect();
        match connected.as_slice() {
            [] => String::from("BT"),
            [device] => {
                let name = device.name();
                if name.chars().count() > 10 {
                    format!("BT {}…", name.chars().take(9).collect::<String>())
                } else {
                    format!("BT {name}")
                }
            }
            devices => format!("BT ×{}", devices.len()),
        }
    };

    let powered = bluetooth.powered();
    let available = bluetooth.available();
    status_chip(110.0, label, move |_| {
        if available {
            Bluetooth::set_powered(!powered);
        }
    })
}

fn volume_widget() -> Rectangle {
    let audio = Audio::read();
    let volume = if audio.muted() {
        String::from("muted")
    } else {
        format!("{}%", audio.volume())
    };

    Rectangle::new()
        .width(56.0)
        .height(Parent)
        .align_child(Center, Center)
        .on_click(toggle_mute)
        .on_scroll(scroll_volume)
        .child(Text::new(volume).size(13.0).color(FG).elide())
}

fn workspaces(monitor: &Monitor) -> Row {
    let workspaces = Workspaces::read();
    let mut buttons: Vec<Box<dyn Widget>> = Vec::new();

    for workspace in workspaces.list() {
        if workspace.output() != Some(monitor.name.as_str()) {
            continue;
        }
        buttons.push(Box::new(workspace_button(workspace)));
    }

    Row::new(buttons).gap(6.0).height(Parent).align(Center)
}

fn workspace_button(workspace: &Workspace) -> Rectangle {
    let fill = if workspace.focused() {
        MAGENTA
    } else if workspace.urgent() {
        URGENT
    } else {
        MUTED
    };

    let id = workspace.id();

    Rectangle::new()
        .width(28.0)
        .height(4.0)
        .radius(Full)
        .fill(fill)
        .align_child(Center, Center)
        .on_click(move |_| Workspaces::focus(id))
}

fn toggle_mute(_: Button) {
    Audio::toggle_mute();
}

fn scroll_volume(scroll: Scroll) {
    let volume = i32::from(Audio::read().volume());
    let step = if scroll.y < 0.0 { 5 } else { -5 };
    Audio::set_volume((volume + step).clamp(0, 100) as u8);
}
