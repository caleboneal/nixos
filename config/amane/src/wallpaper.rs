use amane::{Full, Image, Layer, LayerWindow, Monitor, Parent, Rectangle, Zone};

fn wallpaper_path() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/home/caleb".into());
    format!("{home}/.local/share/wallpapers/spiderverse.jpg")
}

pub fn view(_monitor: &Monitor) -> LayerWindow {
    LayerWindow::new()
        .width(Full)
        .height(Full)
        .layer(Layer::Background)
        // Cover the bar's exclusive zone too (default Respect shrinks around Reserve).
        .space(Zone::Ignore)
        .child(
            Rectangle::new()
                .width(Parent)
                .height(Parent)
                .fill(Image::cover(wallpaper_path())),
        )
}
