use std::sync::LazyLock;

use amane::{
    Animation, Apps, Center, Column, DesktopApp, Full, Image, Key, Keyboard, Layer, LayerWindow,
    Monitor, Padding, Parent, Pointer, Rectangle, Row, ScrollArea, Service, Shadow, Start, Text,
    TextInput, Weight, Widget, Zone, children,
};

use crate::anim::{self, Track};
use crate::icons;
use crate::popups::{self, Popups};
use crate::theme::{Palette, Theme};

const WIDTH: f32 = 540.0;
const ROW_HEIGHT: f32 = 46.0;
const ROW_GAP: f32 = 4.0;
const MAX_VISIBLE: usize = 8;

static ROW_SELECTED: LazyLock<Track<usize, f32>> =
    LazyLock::new(|| Track::new(anim::SELECTION));

pub struct Launcher {
    open: bool,
    monitor: Option<String>,
    selected: usize,
    query: String,
    visibility: Animation,
}

impl Service for Launcher {
    fn new() -> Self {
        Self {
            open: false,
            monitor: None,
            selected: 0,
            query: String::new(),
            visibility: Animation::new(0.0).duration(anim::OVERLAY),
        }
    }

    fn listen() {}
}

pub fn toggle(_: &[String]) -> String {
    // Resolve focused monitor before acquiring Launcher::write() to avoid overlapping locks.
    let target_monitor = popups::focused_monitor();

    let opened = {
        let mut launcher = Launcher::write();
        launcher.open = !launcher.open;
        if launcher.open {
            if launcher.monitor != target_monitor {
                launcher.visibility = Animation::new(0.0).duration(anim::OVERLAY);
            }
            launcher.monitor = target_monitor;
            launcher.selected = 0;
            launcher.query.clear();
            launcher.visibility.to(1.0);
        } else {
            launcher.visibility.to(0.0);
        }
        launcher.open
    };

    if opened {
        ROW_SELECTED.clear();
        TextInput::set_text("launcher-search", "");
        Popups::close();
        String::from("opened")
    } else {
        String::from("closed")
    }
}

pub fn close() {
    if !Launcher::read().open {
        return;
    }

    let mut launcher = Launcher::write();
    launcher.open = false;
    launcher.visibility.to(0.0);
}

pub fn view(monitor: &Monitor) -> LayerWindow {
    let (open, on_this_monitor, query, raw_selected, progress) = {
        let launcher = Launcher::read();
        let on_this_monitor = launcher
            .monitor
            .as_deref()
            .is_none_or(|name| name == monitor.name);
        (
            launcher.open && on_this_monitor,
            on_this_monitor,
            launcher.query.clone(),
            launcher.selected,
            if on_this_monitor {
                launcher.visibility.value()
            } else {
                0.0
            },
        )
    };
    let visible = on_this_monitor && (open || progress > 0.0);
    if !visible {
        return LayerWindow::new()
            .width(Full)
            .height(Full)
            .layer(Layer::Overlay)
            .space(Zone::Ignore)
            .keyboard(Keyboard::None)
            .visible(false)
            .click_through()
            .child(Rectangle::new().width(Parent).height(Parent));
    }

    let apps = Apps::read();
    let theme = Theme::current();
    let colors = theme.colors;

    let filtered = filtered_apps(&apps, &query);
    let selected = if filtered.is_empty() {
        0
    } else {
        raw_selected.min(filtered.len() - 1)
    };

    let visible_rows = filtered.len().clamp(1, MAX_VISIBLE);
    let list_height = visible_rows as f32 * ROW_HEIGHT + (visible_rows.saturating_sub(1) as f32) * ROW_GAP;
    let card_height = 14.0 + 46.0 + 10.0 + list_height + 14.0;

    let mut body: Vec<Box<dyn Widget>> = Vec::new();
    body.push(Box::new(search_field(filtered.len(), colors)));
    body.push(Box::new(results(&apps, &filtered, selected, list_height, colors)));

    let window = LayerWindow::new()
        .width(Full)
        .height(Full)
        .layer(Layer::Overlay)
        .space(Zone::Ignore)
        .keyboard(if open {
            Keyboard::Exclusive
        } else {
            Keyboard::None
        })
        .visible(true)
        .on_key(on_key)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(anim::scale_alpha(colors.scrim, progress))
                .align_child(Center, Center)
                .on_click(|_| close())
                .child(
                    Rectangle::new()
                        .width(WIDTH)
                        .height(card_height)
                        .radius(16.0)
                        .fill(colors.bg)
                        .border(1.5, colors.border)
                        .shadow(
                            Shadow::drop(colors.shadow)
                                .blur(28.0)
                                .offset(0.0, 12.0),
                        )
                        .padding(14.0)
                        .opacity(progress)
                        .translate(0.0, (1.0 - progress) * 8.0)
                        .scale(0.98 + 0.02 * progress)
                        .on_click(|_| {})
                        .child(Column::new(body).gap(10.0).width(Parent)),
                ),
        );

    if open {
        window
    } else {
        window.click_through()
    }
}

fn search_field(match_count: usize, colors: Palette) -> Rectangle {
    Rectangle::new()
        .width(Parent)
        .height(46.0)
        .radius(11.0)
        .fill(colors.field)
        .border(1.5, colors.border_focus)
        .padding(Padding {
            top: 0.0,
            right: 12.0,
            bottom: 0.0,
            left: 12.0,
        })
        .align_child(Start, Center)
        .child(
            Row::new(children![
                icons::search(17.0, colors.fg_muted),
                TextInput::new("launcher-search")
                    .size(15.5)
                    .color(colors.fg)
                    .placeholder("Search applications…")
                    .focused()
                    .on_change(|text| {
                        let mut launcher = Launcher::write();
                        launcher.query = text;
                        launcher.selected = 0;
                    })
                    .on_submit(|_| launch_selected()),
                Text::new(match_count.to_string())
                    .size(12.0)
                    .color(colors.fg_muted),
            ])
            .width(Parent)
            .gap(10.0)
            .align(Center),
        )
}

fn results(
    apps: &Apps,
    filtered: &[DesktopApp],
    selected: usize,
    list_height: f32,
    colors: Palette,
) -> Rectangle {
    if filtered.is_empty() {
        let label = if apps.list().is_empty() {
            "Loading applications…"
        } else {
            "No matching applications"
        };

        return Rectangle::new()
            .width(Parent)
            .height(list_height)
            .align_child(Center, Center)
            .child(Text::new(label).size(14.0).color(colors.fg_muted));
    }

    ROW_SELECTED.retain(|&idx| idx < filtered.len());

    let mut rows: Vec<Box<dyn Widget>> = Vec::new();
    for (index, app) in filtered.iter().enumerate() {
        rows.push(Box::new(app_row(index, app, index == selected, colors)));
    }

    Rectangle::new().width(Parent).height(list_height).child(
        ScrollArea::new("launcher-apps", Column::new(rows).gap(ROW_GAP).width(Parent))
            .width(Parent)
            .height(Parent),
    )
}

fn app_row(index: usize, app: &DesktopApp, selected: bool, colors: Palette) -> Rectangle {
    let launched = app.clone();
    let select_t = ROW_SELECTED.step(index, if selected { 1.0 } else { 0.0 });
    let fill = anim::scale_alpha(colors.surface_active, select_t);

    let indicator = Rectangle::new()
        .width(3.0)
        .height(12.0 + 10.0 * select_t)
        .radius(Full)
        .fill(anim::scale_alpha(colors.accent, select_t));

    let icon = Rectangle::new().width(28.0).height(28.0).radius(7.0);
    let icon = match app.icon_path() {
        Some(path) => icon.fill(Image::contain(path)),
        None => icon.fill(colors.surface),
    };

    let description = app.description().map(str::to_string).unwrap_or_default();

    let text = if description.is_empty() {
        Column::new(children![
            Text::new(app.name())
                .size(14.5)
                .weight(if selected {
                    Weight::Medium
                } else {
                    Weight::Regular
                })
                .color(colors.fg)
                .elide(),
        ])
        .width(Parent)
        .gap(2.0)
    } else {
        Column::new(children![
            Text::new(app.name())
                .size(14.5)
                .weight(if selected {
                    Weight::Medium
                } else {
                    Weight::Regular
                })
                .color(colors.fg)
                .elide(),
            Text::new(description)
                .size(11.5)
                .color(colors.fg_muted)
                .elide(),
        ])
        .width(Parent)
        .gap(1.0)
    };

    Rectangle::new()
        .width(Parent)
        .height(ROW_HEIGHT)
        .radius(10.0)
        .fill(fill)
        .padding(Padding {
            top: 6.0,
            right: 12.0,
            bottom: 6.0,
            left: 8.0,
        })
        .cursor(Pointer)
        .align_child(Start, Center)
        .on_click(move |_| {
            close();
            launched.launch();
        })
        .child(
            Row::new(children![indicator, icon, text])
                .gap(10.0)
                .align(Center)
                .width(Parent),
        )
}

fn filtered_apps(apps: &Apps, query: &str) -> Vec<DesktopApp> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return apps.list().to_vec();
    }

    let mut scored: Vec<(u8, DesktopApp)> = apps
        .list()
        .iter()
        .filter_map(|app| {
            let name = app.name().to_lowercase();
            let desc = app.description().unwrap_or_default().to_lowercase();
            let rank = if name.starts_with(&query) {
                0
            } else if name.contains(&query) {
                1
            } else if desc.contains(&query) {
                2
            } else {
                return None;
            };
            Some((rank, app.clone()))
        })
        .collect();

    scored.sort_by(|(rank_a, app_a), (rank_b, app_b)| {
        rank_a
            .cmp(rank_b)
            .then_with(|| app_a.name().to_lowercase().cmp(&app_b.name().to_lowercase()))
    });

    scored.into_iter().map(|(_, app)| app).collect()
}

fn on_key(key: Key) {
    match key {
        Key::Escape => close(),
        Key::Up => move_selection(-1),
        Key::Down | Key::Tab => move_selection(1),
        Key::Enter => launch_selected(),
        _ => {}
    }
}

fn move_selection(delta: isize) {
    // Drop both read guards before acquiring Launcher::write() to avoid RwLock deadlock.
    let next = {
        let apps = Apps::read();
        let launcher = Launcher::read();
        let len = filtered_apps(&apps, &launcher.query).len();
        if len == 0 {
            return;
        }
        let current = launcher.selected.min(len - 1) as isize;
        (current + delta).rem_euclid(len as isize) as usize
    };

    Launcher::write().selected = next;
}

fn launch_selected() {
    // Drop both read guards before close() acquires Launcher::write().
    let app = {
        let apps = Apps::read();
        let launcher = Launcher::read();
        let filtered = filtered_apps(&apps, &launcher.query);
        if filtered.is_empty() {
            None
        } else {
            let index = launcher.selected.min(filtered.len() - 1);
            Some(filtered[index].clone())
        }
    };

    let Some(app) = app else {
        return;
    };

    close();
    app.launch();
}
