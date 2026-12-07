use std::collections::HashMap;
use std::sync::LazyLock;
use std::time::Duration;

use amane::{
    AccessPoint, Align, Animation, Audio, Blend, Bluetooth, BluetoothDevice, Center, Color, Column,
    Full, Image, Key, Keyboard, Layer, LayerWindow, Link, Media, MediaPlayer, Monitor, Network,
    Padding, Parent, Point, Pointer, Rectangle, Row, ScrollArea, Service, Shadow, Stack, Start,
    Text, TextInput, Weight, Widget, Workspaces, Zone, children,
};

use crate::anim::{self, Track};
use crate::audio_devices::{AudioDevice, AudioDevices};
use crate::icons;
use crate::launcher;
use crate::lock;
use crate::theme::{Palette, Theme};

static TOGGLE_ANIM: LazyLock<Track<&'static str, f32>> =
    LazyLock::new(|| Track::new(anim::CONTROL));
static THEME_ROW_ANIM: LazyLock<Track<String, f32>> = LazyLock::new(|| Track::new(anim::CONTROL));

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PopupKind {
    Media,
    Network,
    Bluetooth,
    Audio,
    Theme,
    Power,
}

struct MonitorPopup {
    last_kind: Option<PopupKind>,
    visibility: Animation,
}

impl MonitorPopup {
    fn new() -> Self {
        Self {
            last_kind: None,
            visibility: Animation::new(0.0).duration(anim::OVERLAY),
        }
    }
}

pub struct Popups {
    active: Option<PopupKind>,
    monitor: Option<String>,
    wifi_prompt_ssid: Option<String>,
    monitors: HashMap<String, MonitorPopup>,
}

impl Service for Popups {
    fn new() -> Self {
        Self {
            active: None,
            monitor: None,
            wifi_prompt_ssid: None,
            monitors: HashMap::new(),
        }
    }

    fn listen() {}
}

impl Popups {
    pub fn is_open_on(kind: PopupKind, monitor: &str) -> bool {
        let state = Self::read();
        state.active == Some(kind) && state.monitor.as_deref() == Some(monitor)
    }

    pub fn toggle_on(kind: PopupKind, monitor: &str) {
        let opening = {
            let mut popups = Self::write();
            let same_popup =
                popups.active == Some(kind) && popups.monitor.as_deref() == Some(monitor);
            if same_popup {
                popups.active = None;
                popups.monitor = None;
                popups.wifi_prompt_ssid = None;
                for entry in popups.monitors.values_mut() {
                    entry.visibility.to(0.0);
                }
                false
            } else {
                for (name, entry) in &mut popups.monitors {
                    if name != monitor {
                        entry.visibility.to(0.0);
                    }
                }
                let entry = popups
                    .monitors
                    .entry(monitor.to_string())
                    .or_insert_with(MonitorPopup::new);
                entry.last_kind = Some(kind);
                entry.visibility.to(1.0);
                popups.active = Some(kind);
                popups.monitor = Some(monitor.to_string());
                popups.wifi_prompt_ssid = None;
                true
            }
        };

        TextInput::set_text("wifi-password", "");

        if opening {
            launcher::close();
            match kind {
                PopupKind::Network => Network::scan(),
                PopupKind::Audio => AudioDevices::refresh(),
                _ => {}
            }
        } else if kind == PopupKind::Bluetooth && Bluetooth::read().scanning() {
            Bluetooth::stop_scan();
        }
    }

    pub fn close() {
        if Self::read().active.is_none() {
            return;
        }

        let was_bluetooth = {
            let mut popups = Self::write();
            let prev = popups.active.take();
            popups.monitor = None;
            popups.wifi_prompt_ssid = None;
            for entry in popups.monitors.values_mut() {
                entry.visibility.to(0.0);
            }
            prev == Some(PopupKind::Bluetooth)
        };

        TextInput::set_text("wifi-password", "");

        if was_bluetooth && Bluetooth::read().scanning() {
            Bluetooth::stop_scan();
        }
    }

    fn prompt_wifi_password(ssid: String) {
        TextInput::set_text("wifi-password", "");
        Self::write().wifi_prompt_ssid = Some(ssid);
    }

    fn cancel_wifi_password() {
        TextInput::set_text("wifi-password", "");
        Self::write().wifi_prompt_ssid = None;
    }

    fn has_wifi_prompt() -> bool {
        Self::read().wifi_prompt_ssid.is_some()
    }
}

pub fn focused_monitor() -> Option<String> {
    let workspaces = Workspaces::read();
    let list = workspaces.list();
    list.iter()
        .find(|w| w.focused())
        .and_then(|w| w.output())
        .or_else(|| list.iter().find(|w| w.active()).and_then(|w| w.output()))
        .map(str::to_string)
}

pub fn toggle_theme_ipc(_: &[String]) -> String {
    let Some(monitor) = focused_monitor() else {
        Popups::close();
        return String::from("closed");
    };
    Popups::toggle_on(PopupKind::Theme, &monitor);
    if Popups::is_open_on(PopupKind::Theme, &monitor) {
        String::from("opened")
    } else {
        String::from("closed")
    }
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let (open, display_kind, wifi_prompt, progress) = {
        let state = Popups::read();
        let on_this_monitor = state.monitor.as_deref() == Some(monitor.name.as_str());
        let open = on_this_monitor && state.active.is_some();
        let (last_kind, progress) = state
            .monitors
            .get(&monitor.name)
            .map(|entry| (entry.last_kind, entry.visibility.value()))
            .unwrap_or((None, 0.0));
        let display_kind = if open { state.active } else { last_kind };
        let wifi_prompt = if open {
            state.wifi_prompt_ssid.clone()
        } else {
            None
        };
        (open, display_kind, wifi_prompt, progress)
    };
    let visible = open || progress > 0.0;
    if !visible {
        return LayerWindow::new()
            .width(Full)
            .height(Full)
            .layer(Layer::Overlay)
            .space(Zone::Respect)
            .keyboard(Keyboard::None)
            .visible(false)
            .click_through()
            .child(Rectangle::new().width(Parent).height(Parent));
    }

    let theme = Theme::current();
    let colors = theme.colors;

    let card: Rectangle = match display_kind {
        Some(PopupKind::Media) => media_popup(colors),
        Some(PopupKind::Power) => power_popup(colors),
        Some(PopupKind::Theme) => theme_popup(&theme),
        Some(PopupKind::Network) => network_popup(colors, wifi_prompt),
        Some(PopupKind::Bluetooth) => bluetooth_popup(colors),
        Some(PopupKind::Audio) => audio_popup(colors),
        None => Rectangle::new().width(1.0).height(1.0),
    }
    .opacity(progress)
    .translate(0.0, (1.0 - progress) * -8.0);

    let (align_x, right_pad) = match display_kind {
        Some(PopupKind::Media) => (Align::Center, 0.0),
        _ => (Align::End, 10.0),
    };

    let window = LayerWindow::new()
        .width(Full)
        .height(Full)
        .layer(Layer::Overlay)
        .space(Zone::Respect)
        .keyboard(if open {
            Keyboard::Exclusive
        } else {
            Keyboard::None
        })
        .visible(true)
        .on_key(|key| {
            if key == Key::Escape {
                if Popups::has_wifi_prompt() {
                    Popups::cancel_wifi_password();
                } else {
                    Popups::close();
                }
            }
        })
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .padding(Padding {
                    top: 8.0,
                    right: right_pad,
                    bottom: 0.0,
                    left: 0.0,
                })
                .align_child(align_x, Start)
                .on_click(|_| Popups::close())
                .child(card),
        );

    if open {
        window
    } else {
        window.click_through()
    }
}

fn card_shell(width: f32, height: f32, colors: Palette, content: impl Widget + 'static) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(height)
        .radius(14.0)
        .fill(colors.bg)
        .border(1.0, colors.border)
        .shadow(
            Shadow::drop(colors.shadow)
                .blur(20.0)
                .offset(0.0, 8.0),
        )
        .padding(14.0)
        .on_click(|_| {})
        .child(content)
}

fn header_row(title: &str, colors: Palette, trailing: Vec<Box<dyn Widget>>) -> Row {
    let mut items: Vec<Box<dyn Widget>> = vec![Box::new(
        Rectangle::new()
            .width(Parent)
            .height(28.0)
            .align_child(Start, Center)
            .child(
                Text::new(title)
                    .size(15.0)
                    .weight(Weight::SemiBold)
                    .color(colors.fg),
            ),
    )];
    items.extend(trailing);

    Row::new(items)
        .width(Parent)
        .height(28.0)
        .gap(8.0)
        .align(Center)
}

fn toggle_switch(
    id: &'static str,
    on: bool,
    colors: Palette,
    on_click: impl Fn() + 'static,
) -> Rectangle {
    let t = TOGGLE_ANIM.step(id, if on { 1.0 } else { 0.0 });
    let track = Color::blend(colors.surface_active, colors.accent, t);
    let knob_x = 3.0 + 17.0 * t;

    Rectangle::new()
        .width(40.0)
        .height(22.0)
        .radius(Full)
        .fill(track)
        .cursor(Pointer)
        .on_click(move |_| on_click())
        .child(
            Rectangle::new()
                .width(16.0)
                .height(16.0)
                .radius(Full)
                .fill(colors.on_accent)
                .translate(knob_x, 3.0),
        )
}

fn pill_button(
    label: &str,
    bg: Color,
    fg: Color,
    width: f32,
    on_click: impl Fn() + 'static,
) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(26.0)
        .radius(7.0)
        .fill(bg)
        .align_child(Center, Center)
        .cursor(Pointer)
        .on_click(move |_| on_click())
        .child(
            Text::new(label)
                .size(12.0)
                .weight(Weight::Medium)
                .color(fg),
        )
}

fn icon_button(
    icon: impl Widget + 'static,
    bg: Color,
    on_click: impl Fn() + 'static,
) -> Rectangle {
    Rectangle::new()
        .width(28.0)
        .height(28.0)
        .radius(8.0)
        .fill(bg)
        .align_child(Center, Center)
        .cursor(Pointer)
        .on_click(move |_| on_click())
        .child(icon)
}

fn divider(colors: Palette) -> Rectangle {
    Rectangle::new()
        .width(Parent)
        .height(1.0)
        .fill(colors.border)
}

// ---------------------------------------------------------------------------
// Power Management Popup
// ---------------------------------------------------------------------------

fn power_popup(colors: Palette) -> Rectangle {
    let rows = Column::new(children![
        header_row("Power", colors, vec![]),
        divider(colors),
        power_action(
            "Lock",
            "Lock the current session",
            icons::lock(18.0, colors.fg),
            colors.fg,
            colors,
            || {
                Popups::close();
                lock::start();
            },
        ),
        power_action(
            "Hibernate",
            "Save session to disk and power off",
            icons::hibernate(18.0, colors.accent_secondary),
            colors.fg,
            colors,
            || {
                Popups::close();
                amane::spawn("systemctl hibernate");
            },
        ),
        power_action(
            "Reboot",
            "Restart into NixOS",
            icons::reboot(18.0, colors.accent),
            colors.fg,
            colors,
            || {
                Popups::close();
                amane::spawn("systemctl reboot");
            },
        ),
        power_action(
            "Windows",
            "Reboot directly into Windows",
            icons::windows(17.0, colors.accent),
            colors.fg,
            colors,
            || {
                Popups::close();
                amane::spawn("sudo /run/current-system/sw/bin/reboot-to-windows");
            },
        ),
        power_action(
            "Shut Down",
            "Power off the computer",
            icons::power(18.0, colors.danger),
            colors.danger,
            colors,
            || {
                Popups::close();
                amane::spawn("systemctl poweroff");
            },
        ),
    ])
    .width(Parent)
    .gap(8.0);

    // 28 padding + 28 header + 1 divider + 5*46 rows + 6*8 gaps = 335
    card_shell(270.0, 336.0, colors, rows)
}

fn power_action(
    title: &str,
    subtitle: &str,
    icon: impl Widget + 'static,
    title_color: Color,
    colors: Palette,
    on_click: impl Fn() + 'static,
) -> Rectangle {
    Rectangle::new()
        .width(Parent)
        .height(46.0)
        .radius(10.0)
        .fill(colors.surface)
        .padding(Padding {
            top: 6.0,
            right: 12.0,
            bottom: 6.0,
            left: 10.0,
        })
        .align_child(Start, Center)
        .cursor(Pointer)
        .on_click(move |_| on_click())
        .child(
            Row::new(children![
                Rectangle::new()
                    .width(30.0)
                    .height(30.0)
                    .radius(8.0)
                    .fill(colors.surface_active)
                    .align_child(Center, Center)
                    .child(icon),
                Column::new(children![
                    Text::new(title)
                        .size(13.5)
                        .weight(Weight::Medium)
                        .color(title_color)
                        .elide(),
                    Text::new(subtitle)
                        .size(11.0)
                        .color(colors.fg_muted)
                        .elide(),
                ])
                .width(Parent)
                .gap(1.0),
            ])
            .width(Parent)
            .gap(10.0)
            .align(Center),
        )
}

// ---------------------------------------------------------------------------
// Theme Switcher Popup
// ---------------------------------------------------------------------------

fn theme_popup(active: &Theme) -> Rectangle {
    let colors = active.colors;
    let themes = Theme::all();

    let badge = Rectangle::new()
        .width(68.0)
        .height(24.0)
        .radius(Full)
        .fill(colors.surface_active)
        .border(1.0, colors.border)
        .align_child(Center, Center)
        .cursor(Pointer)
        .on_click(|_| {
            Theme::toggle_appearance();
        })
        .child(
            Row::new(children![
                icons::theme(12.0, active.appearance, colors.fg),
                Text::new(active.appearance.label())
                    .size(11.0)
                    .weight(Weight::Medium)
                    .color(colors.fg),
            ])
            .gap(5.0)
            .align(Center),
        );

    THEME_ROW_ANIM.retain(|id| themes.iter().any(|t| &t.id == id));

    let mut rows: Vec<Box<dyn Widget>> = Vec::new();
    for item in &themes {
        rows.push(Box::new(theme_row(item, item.id == active.id, colors)));
    }

    let visible = themes.len().clamp(1, 6);
    let list_h = (visible as f32) * 58.0 + (visible.saturating_sub(1) as f32) * 8.0;
    let content = Column::new(children![
        header_row("Theme", colors, vec![Box::new(badge)]),
        divider(colors),
        Rectangle::new().width(Parent).height(list_h).child(
            ScrollArea::new("theme-list", Column::new(rows).width(Parent).gap(8.0))
                .width(Parent)
                .height(Parent),
        ),
    ])
    .width(Parent)
    .gap(10.0);

    // 28 padding + 28 header + 1 divider + list_h + 20 gaps
    card_shell(326.0, 78.0 + list_h, colors, content)
}

fn theme_row(item: &Theme, selected: bool, colors: Palette) -> Rectangle {
    let t = THEME_ROW_ANIM.step(item.id.clone(), if selected { 1.0 } else { 0.0 });
    let fill = Color::blend(colors.surface, colors.surface_active, t);
    let border = anim::scale_alpha(colors.accent, t);

    let thumb = Rectangle::new()
        .width(58.0)
        .height(38.0)
        .radius(7.0)
        .fill(Image::cover(item.wallpaper_path()).thumbnail(116, 76))
        .border(1.0, colors.border);

    let swatches = Row::new(children![
        swatch(item.colors.bg, colors.border),
        swatch(item.colors.accent, colors.border),
        swatch(item.colors.accent_secondary, colors.border),
        swatch(item.colors.fg, colors.border),
    ])
    .gap(4.0)
    .align(Center);

    let subtitle = if item.generated {
        format!("{} · Auto", item.appearance.label())
    } else {
        String::from(item.appearance.label())
    };

    let info = Column::new(children![
        Text::new(&item.name)
            .size(13.5)
            .weight(Weight::Medium)
            .color(colors.fg)
            .elide(),
        Row::new(children![
            Text::new(subtitle)
                .size(11.0)
                .color(colors.fg_muted),
            swatches,
        ])
        .gap(8.0)
        .align(Center),
    ])
    .width(Parent)
    .gap(4.0);

    let trailing: Rectangle = if t > 0.0 {
        Rectangle::new()
            .width(22.0)
            .height(22.0)
            .radius(Full)
            .fill(colors.accent)
            .opacity(t)
            .align_child(Center, Center)
            .child(icons::check(13.0, colors.on_accent))
    } else {
        Rectangle::new().width(22.0).height(22.0)
    };

    let id = item.id.clone();
    Rectangle::new()
        .width(Parent)
        .height(58.0)
        .radius(10.0)
        .fill(fill)
        .border(1.5, border)
        .padding(Padding {
            top: 8.0,
            right: 10.0,
            bottom: 8.0,
            left: 10.0,
        })
        .align_child(Start, Center)
        .cursor(Pointer)
        .on_click(move |_| {
            let _ = Theme::select_by_id(&id);
        })
        .child(
            Row::new(children![thumb, info, trailing])
                .width(Parent)
                .gap(10.0)
                .align(Center),
        )
}

fn swatch(color: Color, border: Color) -> Rectangle {
    Rectangle::new()
        .width(10.0)
        .height(10.0)
        .radius(Full)
        .fill(color)
        .border(0.75, border)
}

// ---------------------------------------------------------------------------
// Network / Internet Popup
// ---------------------------------------------------------------------------

fn network_popup(colors: Palette, wifi_prompt: Option<String>) -> Rectangle {
    let network = Network::read();
    let wifi_enabled = network.wifi_enabled();
    let link = network.link();
    let ssid = network.ssid().to_string();
    let strength = network.strength();
    let connecting = network.connecting();
    let aps = dedup_access_points(network.access_points());
    drop(network);

    let scan_btn = icon_button(
        icons::reboot(15.0, colors.fg),
        colors.surface,
        || Network::scan(),
    );
    let wifi_switch = toggle_switch("wifi-toggle", wifi_enabled, colors, move || {
        Network::set_wifi(!wifi_enabled);
    });

    let status_card = network_status_banner(link, &ssid, strength, wifi_enabled, connecting, colors);

    let mut body: Vec<Box<dyn Widget>> = vec![
        Box::new(header_row(
            "Network",
            colors,
            vec![Box::new(scan_btn), Box::new(wifi_switch)],
        )),
        Box::new(divider(colors)),
        Box::new(status_card),
    ];

    let mut extra_height = 0.0_f32;

    if let Some(prompt_ssid) = wifi_prompt {
        body.push(Box::new(wifi_password_card(&prompt_ssid, colors)));
        extra_height += 86.0 + 10.0;
    }

    let list_height = if !wifi_enabled {
        body.push(Box::new(
            Rectangle::new()
                .width(Parent)
                .height(64.0)
                .align_child(Center, Center)
                .child(
                    Text::new("Wi-Fi is turned off")
                        .size(13.0)
                        .color(colors.fg_muted),
                ),
        ));
        64.0
    } else if aps.is_empty() {
        body.push(Box::new(
            Rectangle::new()
                .width(Parent)
                .height(64.0)
                .align_child(Center, Center)
                .child(
                    Text::new("No Wi-Fi networks found")
                        .size(13.0)
                        .color(colors.fg_muted),
                ),
        ));
        64.0
    } else {
        let mut rows: Vec<Box<dyn Widget>> = Vec::new();
        for ap in &aps {
            rows.push(Box::new(access_point_row(ap, colors)));
        }
        let visible = aps.len().clamp(1, 6) as f32;
        let h = visible * 44.0 + (visible - 1.0) * 6.0;
        body.push(Box::new(
            Rectangle::new().width(Parent).height(h).child(
                ScrollArea::new("wifi-aps", Column::new(rows).width(Parent).gap(6.0))
                    .width(Parent)
                    .height(Parent),
            ),
        ));
        h
    };

    // 28 padding + 28 header + 1 divider + 48 status + list_height + extra_height + 3*10 gaps
    card_shell(
        348.0,
        136.0 + list_height + extra_height,
        colors,
        Column::new(body).width(Parent).gap(10.0),
    )
}

fn network_status_banner(
    link: Link,
    ssid: &str,
    strength: u8,
    wifi_enabled: bool,
    connecting: bool,
    colors: Palette,
) -> Rectangle {
    let (icon, title, subtitle, show_disconnect) = if connecting {
        (
            icons::wifi(18.0, strength, true, true, colors.warning, colors.fg_muted),
            String::from("Connecting…"),
            String::from("Negotiating Wi-Fi link"),
            false,
        )
    } else {
        match link {
            Link::Wired => (
                icons::ethernet(18.0, colors.success),
                String::from("Ethernet"),
                String::from("Connected via wired link"),
                false,
            ),
            Link::Wifi => (
                icons::wifi(18.0, strength, true, true, colors.success, colors.fg_muted),
                if ssid.is_empty() {
                    String::from("Wi-Fi")
                } else {
                    ssid.to_string()
                },
                format!("Connected · {strength}% signal"),
                true,
            ),
            Link::Other => (
                icons::ethernet(18.0, colors.accent),
                String::from("Connected"),
                String::from("Active network connection"),
                false,
            ),
            Link::Offline => (
                icons::wifi(18.0, 0, wifi_enabled, false, colors.fg, colors.fg_muted),
                String::from("Offline"),
                if wifi_enabled {
                    String::from("Select a Wi-Fi network below")
                } else {
                    String::from("Turn Wi-Fi on to connect")
                },
                false,
            ),
        }
    };

    let mut row_items: Vec<Box<dyn Widget>> = vec![
        Box::new(
            Rectangle::new()
                .width(32.0)
                .height(32.0)
                .radius(8.0)
                .fill(colors.surface_active)
                .align_child(Center, Center)
                .child(icon),
        ),
        Box::new(
            Column::new(children![
                Text::new(title)
                    .size(13.5)
                    .weight(Weight::Medium)
                    .color(colors.fg)
                    .elide(),
                Text::new(subtitle)
                    .size(11.5)
                    .color(colors.fg_muted)
                    .elide(),
            ])
            .width(Parent)
            .gap(1.0),
        ),
    ];

    if show_disconnect {
        row_items.push(Box::new(pill_button(
            "Disconnect",
            colors.surface_active,
            colors.fg,
            78.0,
            || Network::disconnect(),
        )));
    }

    Rectangle::new()
        .width(Parent)
        .height(48.0)
        .radius(10.0)
        .fill(colors.surface)
        .padding(Padding {
            top: 8.0,
            right: 10.0,
            bottom: 8.0,
            left: 10.0,
        })
        .align_child(Start, Center)
        .child(Row::new(row_items).width(Parent).gap(10.0).align(Center))
}

fn wifi_password_card(ssid: &str, colors: Palette) -> Rectangle {
    let target_ssid = ssid.to_string();

    Rectangle::new()
        .width(Parent)
        .height(86.0)
        .radius(10.0)
        .fill(colors.surface)
        .border(1.0, colors.border_focus)
        .padding(10.0)
        .child(
            Column::new(children![
                Row::new(children![
                    Rectangle::new()
                        .width(Parent)
                        .height(20.0)
                        .align_child(Start, Center)
                        .child(
                            Text::new(format!("Password for {ssid}"))
                                .size(12.0)
                                .weight(Weight::Medium)
                                .color(colors.fg)
                                .elide(),
                        ),
                    Rectangle::new()
                        .width(20.0)
                        .height(20.0)
                        .radius(6.0)
                        .align_child(Center, Center)
                        .cursor(Pointer)
                        .on_click(|_| Popups::cancel_wifi_password())
                        .child(icons::close(12.0, colors.fg_muted)),
                ])
                .width(Parent)
                .align(Center),
                Rectangle::new()
                    .width(Parent)
                    .height(36.0)
                    .radius(8.0)
                    .fill(colors.field)
                    .border(1.0, colors.border)
                    .padding(Padding {
                        top: 7.0,
                        right: 10.0,
                        bottom: 7.0,
                        left: 10.0,
                    })
                    .child(
                        TextInput::new("wifi-password")
                            .size(13.5)
                            .color(colors.fg)
                            .placeholder("Enter password and press Enter")
                            .password()
                            .focused()
                            .on_submit(move |password| {
                                if !password.is_empty() {
                                    Network::connect(&target_ssid, Some(&password));
                                }
                                Popups::cancel_wifi_password();
                            }),
                    ),
            ])
            .width(Parent)
            .gap(8.0),
        )
}

fn access_point_row(ap: &AccessPoint, colors: Palette) -> Rectangle {
    let ssid = ap.ssid().to_string();
    let active = ap.active();
    let saved = ap.saved();
    let secured = ap.secured();
    let strength = ap.strength();

    let status = if active {
        "Connected"
    } else if saved {
        "Saved"
    } else if secured {
        "Secured"
    } else {
        "Open"
    };

    let fill = if active {
        colors.surface_active
    } else {
        colors.surface
    };

    let mut trailing: Vec<Box<dyn Widget>> = Vec::new();
    if secured && !active {
        trailing.push(Box::new(icons::lock(13.0, colors.fg_muted)));
    }
    if active {
        trailing.push(Box::new(icons::check(15.0, colors.success)));
    } else {
        trailing.push(Box::new(
            Text::new(format!("{strength}%"))
                .size(11.5)
                .color(colors.fg_muted),
        ));
    }

    let mut row_items: Vec<Box<dyn Widget>> = vec![
        Box::new(icons::wifi(
            17.0,
            strength,
            true,
            true,
            if active { colors.accent } else { colors.fg },
            colors.fg_muted,
        )),
        Box::new(
            Column::new(children![
                Text::new(&ssid)
                    .size(13.0)
                    .weight(if active { Weight::SemiBold } else { Weight::Regular })
                    .color(colors.fg)
                    .elide(),
                Text::new(status).size(11.0).color(colors.fg_muted).elide(),
            ])
            .width(Parent)
            .gap(1.0),
        ),
    ];
    row_items.extend(trailing);

    Rectangle::new()
        .width(Parent)
        .height(44.0)
        .radius(9.0)
        .fill(fill)
        .padding(Padding {
            top: 6.0,
            right: 10.0,
            bottom: 6.0,
            left: 10.0,
        })
        .align_child(Start, Center)
        .cursor(Pointer)
        .on_click(move |_| {
            if active {
                Network::disconnect();
            } else if saved || !secured {
                Network::connect(&ssid, None);
            } else {
                Popups::prompt_wifi_password(ssid.clone());
            }
        })
        .child(Row::new(row_items).width(Parent).gap(10.0).align(Center))
}

fn dedup_access_points(list: &[AccessPoint]) -> Vec<AccessPoint> {
    let mut best: HashMap<String, AccessPoint> = HashMap::new();
    for ap in list {
        if ap.ssid().is_empty() {
            continue;
        }
        best.entry(ap.ssid().to_string())
            .and_modify(|existing| {
                if (ap.active() && !existing.active())
                    || (ap.active() == existing.active() && ap.strength() > existing.strength())
                {
                    *existing = ap.clone();
                }
            })
            .or_insert_with(|| ap.clone());
    }

    let mut out: Vec<AccessPoint> = best.into_values().collect();
    out.sort_by(|a, b| {
        b.active()
            .cmp(&a.active())
            .then_with(|| b.saved().cmp(&a.saved()))
            .then_with(|| b.strength().cmp(&a.strength()))
            .then_with(|| a.ssid().to_lowercase().cmp(&b.ssid().to_lowercase()))
    });
    out
}

// ---------------------------------------------------------------------------
// Bluetooth Popup
// ---------------------------------------------------------------------------

fn bluetooth_popup(colors: Palette) -> Rectangle {
    let bt = Bluetooth::read();
    let available = bt.available();
    let powered = bt.powered();
    let scanning = bt.scanning();
    let devices: Vec<BluetoothDevice> = bt.devices().to_vec();
    drop(bt);

    let mut header_trailing: Vec<Box<dyn Widget>> = Vec::new();
    if available && powered {
        let scan_t = TOGGLE_ANIM.step("bt-scan", if scanning { 1.0 } else { 0.0 });
        header_trailing.push(Box::new(pill_button(
            if scanning { "Scanning…" } else { "Scan" },
            Color::blend(colors.surface, colors.accent, scan_t),
            Color::blend(colors.fg, colors.on_accent, scan_t),
            52.0 + 24.0 * scan_t,
            move || {
                if scanning {
                    Bluetooth::stop_scan();
                } else {
                    Bluetooth::start_scan();
                }
            },
        )));
    }
    if available {
        header_trailing.push(Box::new(toggle_switch("bt-toggle", powered, colors, move || {
            Bluetooth::set_powered(!powered);
        })));
    }

    let mut body: Vec<Box<dyn Widget>> = vec![
        Box::new(header_row("Bluetooth", colors, header_trailing)),
        Box::new(divider(colors)),
    ];

    let list_height = if !available {
        body.push(Box::new(
            Rectangle::new()
                .width(Parent)
                .height(64.0)
                .align_child(Center, Center)
                .child(
                    Text::new("No Bluetooth adapter found")
                        .size(13.0)
                        .color(colors.fg_muted),
                ),
        ));
        64.0
    } else if !powered {
        body.push(Box::new(
            Rectangle::new()
                .width(Parent)
                .height(64.0)
                .align_child(Center, Center)
                .child(
                    Text::new("Bluetooth is turned off")
                        .size(13.0)
                        .color(colors.fg_muted),
                ),
        ));
        64.0
    } else if devices.is_empty() {
        body.push(Box::new(
            Rectangle::new()
                .width(Parent)
                .height(64.0)
                .align_child(Center, Center)
                .child(
                    Text::new(if scanning {
                        "Searching for nearby devices…"
                    } else {
                        "No devices found · press Scan"
                    })
                    .size(13.0)
                    .color(colors.fg_muted),
                ),
        ));
        64.0
    } else {
        let mut rows: Vec<Box<dyn Widget>> = Vec::new();
        for device in &devices {
            rows.push(Box::new(bluetooth_device_row(device, colors)));
        }
        let visible = devices.len().clamp(1, 6) as f32;
        let h = visible * 48.0 + (visible - 1.0) * 6.0;
        body.push(Box::new(
            Rectangle::new().width(Parent).height(h).child(
                ScrollArea::new("bt-devices", Column::new(rows).width(Parent).gap(6.0))
                    .width(Parent)
                    .height(Parent),
            ),
        ));
        h
    };

    // 28 padding + 28 header + 1 divider + list_height + 2*10 gaps
    card_shell(
        348.0,
        78.0 + list_height,
        colors,
        Column::new(body).width(Parent).gap(10.0),
    )
}

fn bluetooth_device_row(device: &BluetoothDevice, colors: Palette) -> Rectangle {
    let path = device.path().to_string();
    let connected = device.connected();
    let paired = device.paired();

    let subtitle = match (connected, paired, device.battery()) {
        (true, _, Some(bat)) => format!("Connected · {bat}%"),
        (true, _, None) => String::from("Connected"),
        (false, true, _) => String::from("Paired"),
        (false, false, _) => String::from("Available"),
    };

    let fill = if connected {
        colors.surface_active
    } else {
        colors.surface
    };

    let action_path = path.clone();
    let action_btn = if connected {
        pill_button("Disconnect", colors.surface, colors.fg, 76.0, move || {
            Bluetooth::disconnect(&action_path);
        })
    } else if paired {
        pill_button("Connect", colors.accent, colors.on_accent, 66.0, move || {
            Bluetooth::connect(&action_path);
        })
    } else {
        pill_button("Pair", colors.accent, colors.on_accent, 52.0, move || {
            Bluetooth::pair(&action_path);
        })
    };

    let mut row_items: Vec<Box<dyn Widget>> = vec![
        Box::new(icons::bluetooth(
            17.0,
            true,
            connected,
            colors.fg,
            colors.fg_muted,
            colors.accent,
        )),
        Box::new(
            Column::new(children![
                Text::new(device.name())
                    .size(13.0)
                    .weight(if connected {
                        Weight::SemiBold
                    } else {
                        Weight::Regular
                    })
                    .color(colors.fg)
                    .elide(),
                Text::new(subtitle)
                    .size(11.0)
                    .color(if connected {
                        colors.success
                    } else {
                        colors.fg_muted
                    })
                    .elide(),
            ])
            .width(Parent)
            .gap(1.0),
        ),
        Box::new(action_btn),
    ];

    if paired && !connected {
        let forget_path = path;
        row_items.push(Box::new(
            Rectangle::new()
                .width(24.0)
                .height(24.0)
                .radius(6.0)
                .fill(colors.surface_active)
                .align_child(Center, Center)
                .cursor(Pointer)
                .on_click(move |_| Bluetooth::forget(&forget_path))
                .child(icons::close(11.0, colors.fg_muted)),
        ));
    }

    Rectangle::new()
        .width(Parent)
        .height(48.0)
        .radius(9.0)
        .fill(fill)
        .padding(Padding {
            top: 6.0,
            right: 10.0,
            bottom: 6.0,
            left: 10.0,
        })
        .align_child(Start, Center)
        .child(Row::new(row_items).width(Parent).gap(8.0).align(Center))
}

// ---------------------------------------------------------------------------
// Audio Popup
// ---------------------------------------------------------------------------

const SLIDER_WIDTH: f32 = 264.0;

fn audio_popup(colors: Palette) -> Rectangle {
    let (vol, muted, mic_vol, mic_muted) = {
        let audio = Audio::read();
        (
            audio.volume(),
            audio.muted(),
            audio.microphone_volume(),
            audio.microphone_muted(),
        )
    };
    let (sinks, sources) = {
        let devices = AudioDevices::read();
        (devices.sinks.clone(), devices.sources.clone())
    };

    let mixer_btn = pill_button("Mixer", colors.surface, colors.fg, 54.0, || {
        Popups::close();
        amane::spawn("pavucontrol");
    });

    let mut body: Vec<Box<dyn Widget>> = vec![
        Box::new(header_row("Audio", colors, vec![Box::new(mixer_btn)])),
        Box::new(divider(colors)),
        Box::new(volume_slider_block(
            "Output",
            vol,
            muted,
            icons::volume(17.0, vol, muted, colors.fg, colors.fg_muted),
            colors,
            || Audio::toggle_mute(),
            |v| Audio::set_volume(v),
        )),
        Box::new(volume_slider_block(
            "Microphone",
            mic_vol,
            mic_muted,
            icons::microphone(17.0, mic_muted, colors.fg, colors.fg_muted),
            colors,
            || Audio::toggle_microphone_mute(),
            |v| Audio::set_microphone_volume(v),
        )),
    ];

    let mut extra_h = 0.0_f32;

    if !sinks.is_empty() {
        let h = device_list_section("Output Devices", "audio-sinks", &sinks, colors, &mut body);
        extra_h += h + 10.0;
    }

    if !sources.is_empty() {
        let h = device_list_section("Input Devices", "audio-sources", &sources, colors, &mut body);
        extra_h += h + 10.0;
    }

    // 28 padding + 28 header + 1 divider + 2*56 sliders + 3*10 gaps + extra_h
    card_shell(
        348.0,
        200.0 + extra_h,
        colors,
        Column::new(body).width(Parent).gap(10.0),
    )
}

fn volume_slider_block(
    label: &str,
    percent: u8,
    muted: bool,
    icon: impl Widget + 'static,
    colors: Palette,
    on_toggle_mute: impl Fn() + 'static,
    on_set_volume: impl Fn(u8) + Copy + 'static,
) -> Rectangle {
    let readout = if muted {
        String::from("Muted")
    } else {
        format!("{percent}%")
    };

    Rectangle::new()
        .width(Parent)
        .height(56.0)
        .radius(10.0)
        .fill(colors.surface)
        .padding(Padding {
            top: 7.0,
            right: 10.0,
            bottom: 7.0,
            left: 10.0,
        })
        .child(
            Column::new(children![
                Row::new(children![
                    Rectangle::new()
                        .width(Parent)
                        .height(16.0)
                        .align_child(Start, Center)
                        .child(Text::new(label).size(11.5).color(colors.fg_muted)),
                    Text::new(readout)
                        .size(11.5)
                        .weight(Weight::Medium)
                        .color(if muted { colors.fg_muted } else { colors.fg }),
                ])
                .width(Parent)
                .align(Center),
                Row::new(children![
                    Rectangle::new()
                        .width(26.0)
                        .height(24.0)
                        .radius(6.0)
                        .fill(colors.surface_active)
                        .align_child(Center, Center)
                        .cursor(Pointer)
                        .on_click(move |_| on_toggle_mute())
                        .child(icon),
                    slider(SLIDER_WIDTH, percent, muted, colors, on_set_volume),
                ])
                .width(Parent)
                .gap(10.0)
                .align(Center),
            ])
            .width(Parent)
            .gap(4.0),
        )
}

fn slider(
    width: f32,
    percent: u8,
    muted: bool,
    colors: Palette,
    on_change: impl Fn(u8) + Copy + 'static,
) -> Rectangle {
    let ratio = f32::from(percent.min(100)) / 100.0;
    let fill_w = (width * ratio).clamp(0.0, width);
    let knob_size = 14.0;
    let knob_x = (fill_w - knob_size / 2.0).clamp(0.0, width - knob_size);
    let active_color = if muted { colors.fg_muted } else { colors.accent };

    Rectangle::new()
        .width(width)
        .height(24.0)
        .cursor(Pointer)
        .on_drag(move |point: Point| {
            let pct = ((point.x / width).clamp(0.0, 1.0) * 100.0).round() as u8;
            on_change(pct);
        })
        .on_scroll(move |scroll| {
            let step: i32 = if scroll.y < 0.0 { 5 } else { -5 };
            let next = (i32::from(percent) + step).clamp(0, 100) as u8;
            on_change(next);
        })
        .child(
            Stack::new(children![
                Rectangle::new()
                    .width(width)
                    .height(24.0)
                    .align_child(Start, Center)
                    .child(
                        Rectangle::new()
                            .width(width)
                            .height(6.0)
                            .radius(Full)
                            .fill(colors.surface_active),
                    ),
                Rectangle::new()
                    .width(width)
                    .height(24.0)
                    .align_child(Start, Center)
                    .child(
                        Rectangle::new()
                            .width(if fill_w > 0.0 { fill_w.max(6.0) } else { 0.0 })
                            .height(6.0)
                            .radius(Full)
                            .fill(active_color),
                    ),
                Rectangle::new()
                    .width(knob_size)
                    .height(knob_size)
                    .radius(Full)
                    .fill(colors.fg)
                    .border(2.0, active_color)
                    .translate(knob_x, (24.0 - knob_size) / 2.0),
            ])
            .width(width)
            .height(24.0),
        )
}

fn device_list_section(
    title: &str,
    scroll_id: &'static str,
    devices: &[AudioDevice],
    colors: Palette,
    body: &mut Vec<Box<dyn Widget>>,
) -> f32 {
    let mut rows: Vec<Box<dyn Widget>> = Vec::new();
    for dev in devices {
        let id = dev.id;
        let is_default = dev.default;
        let check: Rectangle = if is_default {
            Rectangle::new()
                .width(14.0)
                .height(14.0)
                .align_child(Center, Center)
                .child(icons::check(14.0, colors.accent))
        } else {
            Rectangle::new().width(14.0).height(14.0)
        };

        rows.push(Box::new(
            Rectangle::new()
                .width(Parent)
                .height(34.0)
                .radius(8.0)
                .fill(if is_default {
                    colors.surface_active
                } else {
                    colors.surface
                })
                .padding(Padding {
                    top: 6.0,
                    right: 10.0,
                    bottom: 6.0,
                    left: 10.0,
                })
                .align_child(Start, Center)
                .cursor(Pointer)
                .on_click(move |_| AudioDevices::set_default(id))
                .child(
                    Row::new(children![
                        Text::new(&dev.name)
                            .size(12.5)
                            .weight(if is_default {
                                Weight::Medium
                            } else {
                                Weight::Regular
                            })
                            .color(colors.fg)
                            .elide(),
                        check,
                    ])
                    .width(Parent)
                    .gap(8.0)
                    .align(Center),
                ),
        ));
    }

    let visible = devices.len().clamp(1, 3) as f32;
    let list_h = visible * 34.0 + (visible - 1.0) * 5.0;
    let section_h = 18.0 + 6.0 + list_h;

    body.push(Box::new(
        Column::new(children![
            Text::new(title)
                .size(11.5)
                .weight(Weight::Medium)
                .color(colors.fg_muted),
            Rectangle::new().width(Parent).height(list_h).child(
                ScrollArea::new(scroll_id, Column::new(rows).width(Parent).gap(5.0))
                    .width(Parent)
                    .height(Parent),
            ),
        ])
        .width(Parent)
        .gap(6.0),
    ));

    section_h
}

// ---------------------------------------------------------------------------
// Media Popup
// ---------------------------------------------------------------------------

fn media_popup(colors: Palette) -> Rectangle {
    let media = Media::read();
    let active = media.active().cloned();
    let players: Vec<MediaPlayer> = media.players().to_vec();
    drop(media);

    let badge_label = active
        .as_ref()
        .map(|p| p.identity())
        .filter(|s| !s.is_empty())
        .unwrap_or("Idle");

    let badge = Rectangle::new()
        .width(88.0)
        .height(22.0)
        .radius(Full)
        .fill(colors.surface_active)
        .padding(Padding {
            top: 0.0,
            right: 8.0,
            bottom: 0.0,
            left: 8.0,
        })
        .align_child(Center, Center)
        .child(
            Text::new(badge_label)
                .size(11.0)
                .weight(Weight::Medium)
                .color(colors.fg_muted)
                .elide(),
        );

    let mut body: Vec<Box<dyn Widget>> = vec![
        Box::new(header_row("Media", colors, vec![Box::new(badge)])),
        Box::new(divider(colors)),
    ];

    let Some(player) = active else {
        body.push(Box::new(
            Rectangle::new()
                .width(Parent)
                .height(64.0)
                .align_child(Center, Center)
                .child(
                    Text::new("Nothing playing")
                        .size(13.0)
                        .color(colors.fg_muted),
                ),
        ));
        return card_shell(348.0, 142.0, colors, Column::new(body).width(Parent).gap(10.0));
    };

    let title = if player.title().is_empty() {
        if player.identity().is_empty() {
            "Unknown Track"
        } else {
            player.identity()
        }
    } else {
        player.title()
    };
    let artist = player.artist();
    let playing = player.playing();
    let position = player.position();
    let length = player.length();

    let art = match local_art_path(player.art_url()) {
        Some(path) => Rectangle::new()
            .width(56.0)
            .height(56.0)
            .radius(9.0)
            .fill(Image::cover(path).thumbnail(112, 112))
            .border(1.0, colors.border),
        None => Rectangle::new()
            .width(56.0)
            .height(56.0)
            .radius(9.0)
            .fill(colors.surface_active)
            .border(1.0, colors.border)
            .align_child(Center, Center)
            .child(icons::music_note(24.0, colors.accent)),
    };

    let mut meta: Vec<Box<dyn Widget>> = vec![Box::new(
        Text::new(title)
            .size(14.0)
            .weight(Weight::SemiBold)
            .color(colors.fg)
            .elide(),
    )];
    if !artist.is_empty() {
        meta.push(Box::new(
            Text::new(artist)
                .size(12.0)
                .color(colors.fg_muted)
                .elide(),
        ));
    }

    let now_playing = Rectangle::new()
        .width(Parent)
        .height(76.0)
        .radius(10.0)
        .fill(colors.surface)
        .padding(10.0)
        .align_child(Start, Center)
        .child(
            Row::new(children![
                art,
                Column::new(meta).width(Parent).gap(3.0),
            ])
            .width(Parent)
            .gap(10.0)
            .align(Center),
        );
    body.push(Box::new(now_playing));

    let mut extra_h = 0.0_f32;

    if !length.is_zero() {
        let ratio = (position.as_secs_f32() / length.as_secs_f32()).clamp(0.0, 1.0);
        let track_w = 300.0;
        let fill_w = track_w * ratio;

        let progress_block = Rectangle::new()
            .width(Parent)
            .height(38.0)
            .radius(9.0)
            .fill(colors.surface)
            .padding(Padding {
                top: 7.0,
                right: 10.0,
                bottom: 7.0,
                left: 10.0,
            })
            .child(
                Column::new(children![
                    Stack::new(children![
                        Rectangle::new()
                            .width(track_w)
                            .height(5.0)
                            .radius(Full)
                            .fill(colors.surface_active),
                        Rectangle::new()
                            .width(if fill_w > 0.0 { fill_w.max(5.0) } else { 0.0 })
                            .height(5.0)
                            .radius(Full)
                            .fill(colors.accent),
                    ])
                    .width(track_w)
                    .height(5.0),
                    Row::new(children![
                        Rectangle::new()
                            .width(Parent)
                            .height(14.0)
                            .align_child(Start, Center)
                            .child(
                                Text::new(format_duration(position))
                                    .size(11.0)
                                    .color(colors.fg_muted),
                            ),
                        Text::new(format_duration(length))
                            .size(11.0)
                            .color(colors.fg_muted),
                    ])
                    .width(Parent)
                    .align(Center),
                ])
                .width(Parent)
                .gap(5.0),
            );
        body.push(Box::new(progress_block));
        extra_h += 38.0 + 10.0;
    }

    let play_icon = if playing {
        icons::pause(16.0, colors.on_accent)
    } else {
        icons::play(16.0, colors.on_accent)
    };

    let controls_row = Rectangle::new()
        .width(Parent)
        .height(32.0)
        .align_child(Center, Center)
        .child(
            Row::new(children![
                icon_button(icons::prev(15.0, colors.fg), colors.surface, || {
                    Media::previous();
                }),
                Rectangle::new()
                    .width(42.0)
                    .height(32.0)
                    .radius(9.0)
                    .fill(colors.accent)
                    .align_child(Center, Center)
                    .cursor(Pointer)
                    .on_click(|_| Media::play_pause())
                    .child(play_icon),
                icon_button(icons::next(15.0, colors.fg), colors.surface, || {
                    Media::next();
                }),
            ])
            .gap(10.0)
            .align(Center),
        );
    body.push(Box::new(controls_row));
    extra_h += 32.0 + 10.0;

    if players.len() > 1 {
        let mut rows: Vec<Box<dyn Widget>> = Vec::new();
        for p in &players {
            let is_active = p.name() == player.name();
            let toggle_player = p.clone();
            let label = if p.title().is_empty() {
                p.identity().to_string()
            } else if p.identity().is_empty() {
                p.title().to_string()
            } else {
                format!("{} · {}", p.identity(), p.title())
            };
            let btn_icon = if p.playing() {
                icons::pause(12.0, colors.fg)
            } else {
                icons::play(12.0, colors.fg)
            };

            rows.push(Box::new(
                Rectangle::new()
                    .width(Parent)
                    .height(34.0)
                    .radius(8.0)
                    .fill(if is_active {
                        colors.surface_active
                    } else {
                        colors.surface
                    })
                    .padding(Padding {
                        top: 5.0,
                        right: 8.0,
                        bottom: 5.0,
                        left: 10.0,
                    })
                    .align_child(Start, Center)
                    .child(
                        Row::new(children![
                            Text::new(label)
                                .size(12.0)
                                .weight(if is_active {
                                    Weight::Medium
                                } else {
                                    Weight::Regular
                                })
                                .color(colors.fg)
                                .elide(),
                            Rectangle::new()
                                .width(24.0)
                                .height(24.0)
                                .radius(6.0)
                                .fill(colors.surface)
                                .align_child(Center, Center)
                                .cursor(Pointer)
                                .on_click(move |_| toggle_player.play_pause())
                                .child(btn_icon),
                        ])
                        .width(Parent)
                        .gap(8.0)
                        .align(Center),
                    ),
            ));
        }

        let visible = players.len().clamp(1, 3) as f32;
        let list_h = visible * 34.0 + (visible - 1.0) * 5.0;
        let section_h = 18.0 + 6.0 + list_h;

        body.push(Box::new(
            Column::new(children![
                Text::new("Players")
                    .size(11.5)
                    .weight(Weight::Medium)
                    .color(colors.fg_muted),
                Rectangle::new().width(Parent).height(list_h).child(
                    ScrollArea::new("media-players", Column::new(rows).width(Parent).gap(5.0))
                        .width(Parent)
                        .height(Parent),
                ),
            ])
            .width(Parent)
            .gap(6.0),
        ));
        extra_h += section_h + 10.0;
    }

    // 28 padding + 28 header + 1 divider + 76 now_playing + 2*10 gaps + extra_h
    card_shell(
        348.0,
        154.0 + extra_h,
        colors,
        Column::new(body).width(Parent).gap(10.0),
    )
}

fn local_art_path(url: &str) -> Option<&str> {
    let path = url.strip_prefix("file://")?;
    if path.starts_with('/') {
        Some(path)
    } else {
        None
    }
}

fn format_duration(d: Duration) -> String {
    let secs = d.as_secs();
    format!("{}:{:02}", secs / 60, secs % 60)
}
