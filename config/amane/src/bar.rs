use amane::{
    Audio, Button, Center, Color, End, Full, Layer, LayerWindow, Margin, Monitor, Padding, Parent,
    Rectangle, Row, Scroll, Service, Start, Text, Vertical, Widget, Workspace, Workspaces, Zone,
    children,
};

use crate::clock::Clock;

// Ayu Dark
const BG: &str = "#0d1017FF";
const FG: Color = Color::rgb(0xbf, 0xbd, 0xb6);
const ACCENT: &str = "#39bae6";
const MUTED: &str = "#1b1f29";
const URGENT: &str = "#d95757";

pub fn view(monitor: &Monitor) -> LayerWindow {
    let clock = Clock::read();
    let audio = Audio::read();
 
    let volume = if audio.muted() {
        String::from("muted")
    } else {
        format!("{}%", audio.volume())
    };

    LayerWindow::new()
        .width(Full)
        .height(36.0)
        .margin(Margin {top: 5, right: 5, bottom: 0, left: 5})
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
                        Rectangle::new()
                            .width(72.0)
                            .height(Parent)
                            .align_child(End, Center)
                            .on_click(toggle_mute)
                            .on_scroll(scroll_volume)
                            .child(Text::new(volume).size(13.0).color(FG)),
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
        ACCENT
    } else if workspace.urgent() {
        URGENT
    } else {
        MUTED
    };

    let id = workspace.id();

    Rectangle::new()
        .width(28.0)
        .height(Parent)
        .radius(6.0)
        .fill(fill)
        .align_child(Center, Center)
        .on_click(move |_| Workspaces::focus(id))
        .child(
            Text::new(workspace.index().to_string())
                .size(13.0)
                .color(Color::WHITE),
        )
}

fn toggle_mute(_: Button) {
    Audio::toggle_mute();
}

fn scroll_volume(scroll: Scroll) {
    let volume = i32::from(Audio::read().volume());
    let step = if scroll.y < 0.0 { 5 } else { -5 };
    Audio::set_volume((volume + step).clamp(0, 100) as u8);
}
