use amane::{Full, Image, Layer, LayerWindow, Monitor, Parent, Rectangle, Zone};

use crate::theme::Theme;

pub fn view(_monitor: &Monitor) -> LayerWindow {
    let theme = Theme::current();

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
                .fill(Image::cover(theme.wallpaper_path())),
        )
}
