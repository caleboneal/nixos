use amane::{
    Center, Color, Column, Image, LayerWindow, Lock, Monitor, Parent, Rectangle, Row, Service, Text,
    TextInput, children,
};

use crate::clock::Clock;

// Ayu Dark
const FG: Color = Color::rgb(0xbf, 0xbd, 0xb6);
const ACCENT: Color = Color::rgb(0x39, 0xba, 0xe6);
const GREEN: Color = Color::rgb(0xaa, 0xd9, 0x4c);
const RED: Color = Color::rgb(0xd9, 0x57, 0x57);
const BLUE: Color = Color::rgb(0x59, 0xc2, 0xff);
const FIELD: &str = "#0d1017";

fn wallpaper_path() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/caleb".into());
    format!("{home}/.local/share/wallpapers/spiderverse.jpg")
}

pub fn view(_: &Monitor) -> LayerWindow {
    let lock = Lock::read();
    let clock = Clock::read();

    let status = if lock.checking() {
        "checking..."
    } else if lock.failed() {
        "wrong password"
    } else {
        "locked"
    };

    let status_color = if lock.failed() { RED } else { FG };

    LayerWindow::new().width(1.0).height(1.0).child(
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .fill(
                Image::cover(wallpaper_path())
                    .thumbnail(64, 36)
                    .blurred(4),
            )
            .align_child(Center, Center)
            .child(
                Column::new(children![
                    Text::new(&clock.time).size(64.0).color(FG),
                    Text::new(status).size(18.0).color(status_color),
                    Rectangle::new()
                        .width(320.0)
                        .height(44.0)
                        .radius(8.0)
                        .fill(FIELD)
                        .border(2.0, ACCENT)
                        .padding(10.0)
                        .child(
                            TextInput::new("password")
                                .color(FG)
                                .placeholder("password")
                                .password()
                                .focused()
                                .on_submit(|password| Lock::unlock(&password)),
                        ),
                    Row::new(children![
                        power_button("Restart", BLUE, "systemctl reboot"),
                        power_button("Shutdown", BLUE, "systemctl poweroff"),
                        power_button(
                            "Windows",
                            BLUE,
                            "sudo /run/current-system/sw/bin/reboot-to-windows",
                        ),
                    ])
                    .gap(24.0),
                ])
                .gap(16.0)
                .align(Center),
            ),
    )
}

fn power_button(label: &str, color: Color, command: &'static str) -> Rectangle {
    Rectangle::new()
        .width(100.0)
        .height(36.0)
        .align_child(Center, Center)
        .on_click(move |_| amane::spawn(command))
        .child(Text::new(label).size(16.0).color(color))
}
