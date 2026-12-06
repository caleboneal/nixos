use amane::{
    Center, Color, Column, Image, LayerWindow, Lock, Monitor, Padding, Parent, Pointer, Rectangle,
    Row, Service, Shadow, Start, Text, TextInput, Weight, Widget, children,
};

use crate::clock::Clock;
use crate::icons;
use crate::theme::{Palette, Theme};

pub fn view(_: &Monitor) -> LayerWindow {
    let lock = Lock::read();
    let clock = Clock::read();
    let theme = Theme::current();
    let colors = theme.colors;

    let status = if lock.checking() {
        "Unlocking…"
    } else if lock.failed() {
        "Wrong password"
    } else {
        "Enter password to unlock"
    };

    let status_color = if lock.failed() {
        colors.danger
    } else {
        colors.fg_muted
    };

    let border_color = if lock.failed() {
        colors.danger
    } else {
        colors.border_focus
    };

    LayerWindow::new().width(1.0).height(1.0).child(
        Rectangle::new()
            .width(Parent)
            .height(Parent)
            .fill(
                Image::cover(theme.wallpaper_path())
                    .thumbnail(64, 36)
                    .blurred(4),
            )
            .child(
                Rectangle::new()
                    .width(Parent)
                    .height(Parent)
                    .fill(colors.scrim)
                    .align_child(Center, Center)
                    .child(
                        Rectangle::new()
                            .width(420.0)
                            .height(372.0)
                            .radius(20.0)
                            .fill(colors.lock_card)
                            .border(1.0, colors.border)
                            .shadow(
                                Shadow::drop(colors.shadow)
                                    .blur(32.0)
                                    .offset(0.0, 14.0),
                            )
                            .padding(28.0)
                            .align_child(Center, Center)
                            .child(
                                Column::new(children![
                                    Column::new(children![
                                        Text::new(&clock.time)
                                            .size(64.0)
                                            .weight(Weight::SemiBold)
                                            .color(colors.fg),
                                        Text::new(&clock.date)
                                            .size(16.0)
                                            .color(colors.fg_muted),
                                    ])
                                    .gap(4.0)
                                    .align(Center),
                                    Column::new(children![
                                        Rectangle::new()
                                            .width(320.0)
                                            .height(46.0)
                                            .radius(11.0)
                                            .fill(colors.field)
                                            .border(1.5, border_color)
                                            .padding(Padding {
                                                top: 0.0,
                                                right: 14.0,
                                                bottom: 0.0,
                                                left: 12.0,
                                            })
                                            .align_child(Start, Center)
                                            .child(
                                                Row::new(children![
                                                    icons::lock(17.0, colors.fg_muted),
                                                    TextInput::new("password")
                                                        .size(15.5)
                                                        .color(colors.fg)
                                                        .placeholder("Password")
                                                        .password()
                                                        .focused()
                                                        .on_submit(|password| {
                                                            Lock::unlock(&password)
                                                        }),
                                                ])
                                                .width(Parent)
                                                .gap(10.0)
                                                .align(Center),
                                            ),
                                        Text::new(status).size(13.0).color(status_color),
                                    ])
                                    .gap(10.0)
                                    .align(Center),
                                    Row::new(children![
                                        power_button(
                                            "Hibernate",
                                            icons::hibernate(20.0, colors.accent_secondary),
                                            colors.fg,
                                            colors,
                                            "systemctl hibernate",
                                        ),
                                        power_button(
                                            "Reboot",
                                            icons::reboot(20.0, colors.accent),
                                            colors.fg,
                                            colors,
                                            "systemctl reboot",
                                        ),
                                        power_button(
                                            "Windows",
                                            icons::windows(18.0, colors.accent),
                                            colors.fg,
                                            colors,
                                            "sudo /run/current-system/sw/bin/reboot-to-windows",
                                        ),
                                        power_button(
                                            "Shut Down",
                                            icons::power(20.0, colors.danger),
                                            colors.fg,
                                            colors,
                                            "systemctl poweroff",
                                        ),
                                    ])
                                    .gap(12.0)
                                    .align(Center),
                                ])
                                .gap(22.0)
                                .align(Center),
                            ),
                    ),
            ),
    )
}

fn power_button(
    label: &str,
    icon: impl Widget + 'static,
    label_color: Color,
    colors: Palette,
    command: &'static str,
) -> Rectangle {
    Rectangle::new()
        .width(82.0)
        .height(68.0)
        .radius(12.0)
        .fill(colors.surface)
        .border(1.0, colors.border)
        .align_child(Center, Center)
        .cursor(Pointer)
        .on_click(move |_| amane::spawn(command))
        .child(
            Column::new(children![
                icon,
                Text::new(label)
                    .size(11.5)
                    .weight(Weight::Medium)
                    .color(label_color),
            ])
            .gap(6.0)
            .align(Center),
        )
}
