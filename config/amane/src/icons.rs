use amane::{Arc, Canvas, Cap, Circle, Color, Line, Path, Shape, shapes};

use crate::theme::Appearance;

fn canvas(size: f32, list: Vec<Box<dyn Shape>>) -> Canvas {
    Canvas::new().width(size).height(size).shapes(list)
}

/// Wi-Fi icon with progressive signal strength arcs or slashed-off state.
pub fn wifi(
    size: f32,
    strength: u8,
    enabled: bool,
    connected: bool,
    fg: Color,
    muted: Color,
) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.9 * s).max(1.2);
    let cx = 12.0 * s;
    let cy = 19.2 * s;

    let active_1 = enabled && connected && strength > 15;
    let active_2 = enabled && connected && strength > 45;
    let active_3 = enabled && connected && strength > 75;

    let mut list: Vec<Box<dyn Shape>> = vec![
        Box::new(
            Circle::new()
                .center(cx, cy)
                .radius(1.35 * s)
                .fill(if enabled && connected { fg } else { muted }),
        ),
        Box::new(
            Arc::new()
                .center(cx, cy)
                .radius(4.8 * s)
                .start(-44.0)
                .sweep(88.0)
                .stroke(stroke, if active_1 { fg } else { muted })
                .cap(Cap::Round),
        ),
        Box::new(
            Arc::new()
                .center(cx, cy)
                .radius(9.0 * s)
                .start(-44.0)
                .sweep(88.0)
                .stroke(stroke, if active_2 { fg } else { muted })
                .cap(Cap::Round),
        ),
        Box::new(
            Arc::new()
                .center(cx, cy)
                .radius(13.2 * s)
                .start(-44.0)
                .sweep(88.0)
                .stroke(stroke, if active_3 { fg } else { muted })
                .cap(Cap::Round),
        ),
    ];

    if !enabled {
        list.push(Box::new(
            Line::new()
                .from(4.0 * s, 4.5 * s)
                .to(20.0 * s, 20.5 * s)
                .stroke(stroke, muted)
                .cap(Cap::Round),
        ));
    }

    canvas(size, list)
}

/// Minimal wired/ethernet icon.
pub fn ethernet(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.8 * s).max(1.2);

    let box_outline = Path::new()
        .move_to(5.0 * s, 5.5 * s)
        .line_to(19.0 * s, 5.5 * s)
        .line_to(19.0 * s, 16.0 * s)
        .line_to(15.0 * s, 16.0 * s)
        .line_to(15.0 * s, 19.0 * s)
        .line_to(9.0 * s, 19.0 * s)
        .line_to(9.0 * s, 16.0 * s)
        .line_to(5.0 * s, 16.0 * s)
        .close()
        .stroke(stroke, color)
        .cap(Cap::Round);

    canvas(
        size,
        shapes![
            box_outline,
            Line::new()
                .from(9.0 * s, 5.5 * s)
                .to(9.0 * s, 9.5 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
            Line::new()
                .from(12.0 * s, 5.5 * s)
                .to(12.0 * s, 9.5 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
            Line::new()
                .from(15.0 * s, 5.5 * s)
                .to(15.0 * s, 9.5 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
        ],
    )
}

/// Bluetooth rune icon.
pub fn bluetooth(size: f32, powered: bool, connected: bool, fg: Color, muted: Color, accent: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.85 * s).max(1.2);
    let color = if !powered {
        muted
    } else if connected {
        accent
    } else {
        fg
    };

    let rune = Path::new()
        .move_to(7.2 * s, 7.2 * s)
        .line_to(16.8 * s, 16.5 * s)
        .line_to(12.0 * s, 21.0 * s)
        .line_to(12.0 * s, 3.0 * s)
        .line_to(16.8 * s, 7.5 * s)
        .line_to(7.2 * s, 16.8 * s)
        .stroke(stroke, color)
        .cap(Cap::Round);

    let mut list: Vec<Box<dyn Shape>> = vec![Box::new(rune)];

    if connected && powered {
        list.push(Box::new(
            Circle::new()
                .center(5.2 * s, 12.0 * s)
                .radius(1.15 * s)
                .fill(accent),
        ));
        list.push(Box::new(
            Circle::new()
                .center(18.8 * s, 12.0 * s)
                .radius(1.15 * s)
                .fill(accent),
        ));
    } else if !powered {
        list.push(Box::new(
            Line::new()
                .from(4.5 * s, 4.5 * s)
                .to(19.5 * s, 19.5 * s)
                .stroke(stroke, muted)
                .cap(Cap::Round),
        ));
    }

    canvas(size, list)
}

/// Speaker volume icon with dynamic waves or mute X.
pub fn volume(size: f32, level: u8, muted: bool, fg: Color, muted_color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.85 * s).max(1.2);
    let body_color = if muted { muted_color } else { fg };

    let speaker = Path::new()
        .move_to(3.5 * s, 9.2 * s)
        .line_to(7.2 * s, 9.2 * s)
        .line_to(11.8 * s, 5.2 * s)
        .line_to(11.8 * s, 18.8 * s)
        .line_to(7.2 * s, 14.8 * s)
        .line_to(3.5 * s, 14.8 * s)
        .close()
        .stroke(stroke, body_color)
        .cap(Cap::Round);

    let mut list: Vec<Box<dyn Shape>> = vec![Box::new(speaker)];

    if muted {
        list.push(Box::new(
            Line::new()
                .from(15.5 * s, 9.2 * s)
                .to(20.5 * s, 14.8 * s)
                .stroke(stroke, muted_color)
                .cap(Cap::Round),
        ));
        list.push(Box::new(
            Line::new()
                .from(20.5 * s, 9.2 * s)
                .to(15.5 * s, 14.8 * s)
                .stroke(stroke, muted_color)
                .cap(Cap::Round),
        ));
    } else {
        if level > 0 {
            list.push(Box::new(
                Arc::new()
                    .center(12.2 * s, 12.0 * s)
                    .radius(4.0 * s)
                    .start(45.0)
                    .sweep(90.0)
                    .stroke(stroke, fg)
                    .cap(Cap::Round),
            ));
        }
        if level > 48 {
            list.push(Box::new(
                Arc::new()
                    .center(12.2 * s, 12.0 * s)
                    .radius(7.6 * s)
                    .start(42.0)
                    .sweep(96.0)
                    .stroke(stroke, fg)
                    .cap(Cap::Round),
            ));
        }
    }

    canvas(size, list)
}

/// Microphone icon with optional muted slash.
pub fn microphone(size: f32, muted: bool, fg: Color, muted_color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.8 * s).max(1.2);
    let color = if muted { muted_color } else { fg };

    let capsule = Path::new()
        .move_to(9.2 * s, 6.2 * s)
        .arc(12.0 * s, 6.2 * s, 2.8 * s, -90.0, 180.0)
        .line_to(14.8 * s, 12.0 * s)
        .arc(12.0 * s, 12.0 * s, 2.8 * s, 90.0, 180.0)
        .close()
        .stroke(stroke, color)
        .cap(Cap::Round);

    let cradle = Arc::new()
        .center(12.0 * s, 11.8 * s)
        .radius(5.8 * s)
        .start(90.0)
        .sweep(180.0)
        .stroke(stroke, color)
        .cap(Cap::Round);

    let mut list: Vec<Box<dyn Shape>> = vec![
        Box::new(capsule),
        Box::new(cradle),
        Box::new(
            Line::new()
                .from(12.0 * s, 17.6 * s)
                .to(12.0 * s, 20.8 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
        ),
        Box::new(
            Line::new()
                .from(8.8 * s, 20.8 * s)
                .to(15.2 * s, 20.8 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
        ),
    ];

    if muted {
        list.push(Box::new(
            Line::new()
                .from(4.5 * s, 4.5 * s)
                .to(19.5 * s, 19.5 * s)
                .stroke(stroke, muted_color)
                .cap(Cap::Round),
        ));
    }

    canvas(size, list)
}

/// Battery indicator icon (only rendered on hosts with a battery).
pub fn battery(size: f32, percent: u8, charging: bool, fg: Color, fill_color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.7 * s).max(1.2);

    let outline = Path::new()
        .move_to(2.8 * s, 7.2 * s)
        .line_to(18.6 * s, 7.2 * s)
        .line_to(18.6 * s, 16.8 * s)
        .line_to(2.8 * s, 16.8 * s)
        .close()
        .stroke(stroke, fg)
        .cap(Cap::Round);

    let tip = Line::new()
        .from(21.0 * s, 10.0 * s)
        .to(21.0 * s, 14.0 * s)
        .stroke(stroke * 1.1, fg)
        .cap(Cap::Round);

    let inner_max = 12.6 * s;
    let fill_w = (inner_max * (f32::from(percent.min(100)) / 100.0)).max(1.0 * s);
    let level = Path::new()
        .move_to(4.4 * s, 9.0 * s)
        .line_to(4.4 * s + fill_w, 9.0 * s)
        .line_to(4.4 * s + fill_w, 15.0 * s)
        .line_to(4.4 * s, 15.0 * s)
        .close()
        .fill(fill_color);

    let mut list: Vec<Box<dyn Shape>> = vec![Box::new(level), Box::new(outline), Box::new(tip)];

    if charging {
        let bolt = Path::new()
            .move_to(11.6 * s, 4.2 * s)
            .line_to(8.8 * s, 11.8 * s)
            .line_to(11.4 * s, 11.8 * s)
            .line_to(9.8 * s, 19.6 * s)
            .line_to(13.8 * s, 11.2 * s)
            .line_to(11.2 * s, 11.2 * s)
            .close()
            .fill(fg);
        list.push(Box::new(bolt));
    }

    canvas(size, list)
}

/// Sun (Light) or crescent moon (Dark) theme switcher icon.
pub fn theme(size: f32, appearance: Appearance, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.85 * s).max(1.2);

    match appearance {
        Appearance::Light => {
            let mut list: Vec<Box<dyn Shape>> = vec![Box::new(
                Circle::new()
                    .center(12.0 * s, 12.0 * s)
                    .radius(4.2 * s)
                    .stroke(stroke, color),
            )];

            for i in 0..8 {
                let angle = (i as f32) * 45.0_f32.to_radians();
                let x1 = 12.0 + 7.2 * angle.sin();
                let y1 = 12.0 - 7.2 * angle.cos();
                let x2 = 12.0 + 9.6 * angle.sin();
                let y2 = 12.0 - 9.6 * angle.cos();
                list.push(Box::new(
                    Line::new()
                        .from(x1 * s, y1 * s)
                        .to(x2 * s, y2 * s)
                        .stroke(stroke, color)
                        .cap(Cap::Round),
                ));
            }
            canvas(size, list)
        }
        Appearance::Dark => {
            let moon = Path::new()
                .move_to(19.2 * s, 14.2 * s)
                .cubic_to(17.8 * s, 17.8 * s, 14.0 * s, 20.0 * s, 10.0 * s, 19.3 * s)
                .cubic_to(5.8 * s, 18.6 * s, 3.2 * s, 14.5 * s, 4.1 * s, 10.3 * s)
                .cubic_to(4.8 * s, 6.7 * s, 7.8 * s, 4.2 * s, 11.4 * s, 4.0 * s)
                .cubic_to(9.5 * s, 7.0 * s, 9.8 * s, 11.0 * s, 12.3 * s, 13.4 * s)
                .cubic_to(14.3 * s, 15.2 * s, 16.9 * s, 15.4 * s, 19.2 * s, 14.2 * s)
                .close()
                .stroke(stroke, color)
                .cap(Cap::Round);
            canvas(size, shapes![moon])
        }
    }
}

/// IEC power symbol.
pub fn power(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.95 * s).max(1.3);

    canvas(
        size,
        shapes![
            Arc::new()
                .center(12.0 * s, 13.0 * s)
                .radius(7.0 * s)
                .start(36.0)
                .sweep(288.0)
                .stroke(stroke, color)
                .cap(Cap::Round),
            Line::new()
                .from(12.0 * s, 4.0 * s)
                .to(12.0 * s, 11.8 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
        ],
    )
}

/// Circular reboot arrow.
pub fn reboot(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.95 * s).max(1.3);

    // Ends at 45° -> (12 + 6.8*0.707, 12 - 6.8*0.707) = (16.8, 7.2)
    let arrow_head = Path::new()
        .move_to(16.8 * s, 3.6 * s)
        .line_to(16.8 * s, 7.2 * s)
        .line_to(13.2 * s, 7.2 * s)
        .stroke(stroke, color)
        .cap(Cap::Round);

    canvas(
        size,
        shapes![
            Arc::new()
                .center(12.0 * s, 12.0 * s)
                .radius(6.8 * s)
                .start(110.0)
                .sweep(295.0)
                .stroke(stroke, color)
                .cap(Cap::Round),
            arrow_head,
        ],
    )
}

/// Crisp 4-pane Windows logo.
pub fn windows(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let pane = |x: f32, y: f32, w: f32, h: f32| {
        Path::new()
            .move_to(x * s, y * s)
            .line_to((x + w) * s, y * s)
            .line_to((x + w) * s, (y + h) * s)
            .line_to(x * s, (y + h) * s)
            .close()
            .fill(color)
    };

    canvas(
        size,
        shapes![
            pane(4.0, 4.0, 7.2, 7.2),
            pane(12.8, 4.0, 7.2, 7.2),
            pane(4.0, 12.8, 7.2, 7.2),
            pane(12.8, 12.8, 7.2, 7.2),
        ],
    )
}

/// Snowflake icon for hibernate (freeze-to-disk).
pub fn hibernate(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.75 * s).max(1.2);
    let cx = 12.0;
    let cy = 12.0;

    let mut list: Vec<Box<dyn Shape>> = Vec::new();
    for i in 0..6 {
        let deg = (i as f32) * 60.0;
        let rad = deg.to_radians();
        let dx = rad.sin();
        let dy = -rad.cos();

        let ex = cx + 8.6 * dx;
        let ey = cy + 8.6 * dy;

        list.push(Box::new(
            Line::new()
                .from(cx * s, cy * s)
                .to(ex * s, ey * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
        ));

        // Small V-branch near each tip
        let bx = cx + 5.6 * dx;
        let by = cy + 5.6 * dy;
        for branch_offset in [-42.0_f32, 42.0_f32] {
            let brad = (deg + branch_offset).to_radians();
            let tx = bx + 2.8 * brad.sin();
            let ty = by - 2.8 * brad.cos();
            list.push(Box::new(
                Line::new()
                    .from(bx * s, by * s)
                    .to(tx * s, ty * s)
                    .stroke(stroke * 0.85, color)
                    .cap(Cap::Round),
            ));
        }
    }

    canvas(size, list)
}

/// Padlock icon for lock / secured Wi-Fi.
pub fn lock(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.85 * s).max(1.2);

    let body = Path::new()
        .move_to(5.5 * s, 11.0 * s)
        .line_to(18.5 * s, 11.0 * s)
        .line_to(18.5 * s, 20.0 * s)
        .line_to(5.5 * s, 20.0 * s)
        .close()
        .stroke(stroke, color)
        .cap(Cap::Round);

    let shackle = Path::new()
        .move_to(8.0 * s, 11.0 * s)
        .line_to(8.0 * s, 8.2 * s)
        .arc(12.0 * s, 8.2 * s, 4.0 * s, -90.0, 180.0)
        .line_to(16.0 * s, 11.0 * s)
        .stroke(stroke, color)
        .cap(Cap::Round);

    canvas(
        size,
        shapes![
            body,
            shackle,
            Circle::new()
                .center(12.0 * s, 15.5 * s)
                .radius(1.2 * s)
                .fill(color),
        ],
    )
}

/// Magnifying glass search icon.
pub fn search(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.9 * s).max(1.2);

    canvas(
        size,
        shapes![
            Circle::new()
                .center(10.5 * s, 10.5 * s)
                .radius(6.2 * s)
                .stroke(stroke, color),
            Line::new()
                .from(15.2 * s, 15.2 * s)
                .to(20.0 * s, 20.0 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
        ],
    )
}

/// Checkmark icon.
pub fn check(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (2.1 * s).max(1.3);

    let tick = Path::new()
        .move_to(5.0 * s, 12.5 * s)
        .line_to(10.0 * s, 17.5 * s)
        .line_to(19.2 * s, 7.0 * s)
        .stroke(stroke, color)
        .cap(Cap::Round);

    canvas(size, shapes![tick])
}

/// Close (X) icon.
pub fn close(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.9 * s).max(1.2);

    canvas(
        size,
        shapes![
            Line::new()
                .from(6.0 * s, 6.0 * s)
                .to(18.0 * s, 18.0 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
            Line::new()
                .from(18.0 * s, 6.0 * s)
                .to(6.0 * s, 18.0 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
        ],
    )
}

/// Beamed eighth-note icon for media.
pub fn music_note(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (1.85 * s).max(1.2);

    let stems = Path::new()
        .move_to(9.6 * s, 17.6 * s)
        .line_to(9.6 * s, 6.6 * s)
        .line_to(19.4 * s, 4.6 * s)
        .line_to(19.4 * s, 15.6 * s)
        .stroke(stroke, color)
        .cap(Cap::Round);

    canvas(
        size,
        shapes![
            stems,
            Circle::new()
                .center(7.2 * s, 17.8 * s)
                .radius(2.5 * s)
                .fill(color),
            Circle::new()
                .center(17.0 * s, 15.8 * s)
                .radius(2.5 * s)
                .fill(color),
        ],
    )
}

/// Filled play triangle.
pub fn play(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let tri = Path::new()
        .move_to(7.5 * s, 5.2 * s)
        .line_to(19.2 * s, 12.0 * s)
        .line_to(7.5 * s, 18.8 * s)
        .close()
        .fill(color);

    canvas(size, shapes![tri])
}

/// Two rounded pause bars.
pub fn pause(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (3.1 * s).max(1.8);

    canvas(
        size,
        shapes![
            Line::new()
                .from(8.4 * s, 6.2 * s)
                .to(8.4 * s, 17.8 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
            Line::new()
                .from(15.6 * s, 6.2 * s)
                .to(15.6 * s, 17.8 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
        ],
    )
}

/// Skip-previous icon.
pub fn prev(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (2.1 * s).max(1.3);

    let tri = Path::new()
        .move_to(18.5 * s, 6.0 * s)
        .line_to(8.8 * s, 12.0 * s)
        .line_to(18.5 * s, 18.0 * s)
        .close()
        .fill(color);

    canvas(
        size,
        shapes![
            Line::new()
                .from(5.8 * s, 6.4 * s)
                .to(5.8 * s, 17.6 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
            tri,
        ],
    )
}

/// Skip-next icon.
pub fn next(size: f32, color: Color) -> Canvas {
    let s = size / 24.0;
    let stroke = (2.1 * s).max(1.3);

    let tri = Path::new()
        .move_to(5.5 * s, 6.0 * s)
        .line_to(15.2 * s, 12.0 * s)
        .line_to(5.5 * s, 18.0 * s)
        .close()
        .fill(color);

    canvas(
        size,
        shapes![
            tri,
            Line::new()
                .from(18.2 * s, 6.4 * s)
                .to(18.2 * s, 17.6 * s)
                .stroke(stroke, color)
                .cap(Cap::Round),
        ],
    )
}
