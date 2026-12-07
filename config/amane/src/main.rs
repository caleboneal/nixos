mod anim;
mod audio_devices;
mod bar;
mod clock;
mod icons;
mod launcher;
mod lock;
mod notifications;
mod popups;
mod theme;
mod wallpaper;

use amane::App;

fn main() {
    App::new()
        .font("Noto Sans")
        .ipc("lock", |_| {
            popups::Popups::close();
            launcher::close();
            lock::start();
            String::from("locked")
        })
        .ipc("toggle-launcher", launcher::toggle)
        .ipc("toggle-theme", popups::toggle_theme_ipc)
        .ipc("theme", theme::ipc_theme)
        .ipc("next-theme", theme::ipc_next_theme)
        .ipc("toggle-appearance", theme::ipc_toggle_appearance)
        .window_per_monitor(wallpaper::view)
        .window_per_monitor(bar::view)
        .window(notifications::view)
        .window_per_monitor(popups::view)
        .window_per_monitor(launcher::view)
        .lock(lock::view)
        .run();
}
