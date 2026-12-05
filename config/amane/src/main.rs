mod bar;
mod clock;
mod lock;
mod notifications;
mod wallpaper;

use amane::{App, Lock};

fn main() {
    App::new()
        .font("Noto Sans")
        .ipc("lock", |_| {
            Lock::start();
            String::from("locked")
        })
        .window_per_monitor(wallpaper::view)
        .window_per_monitor(bar::view)
        .window(notifications::view)
        .lock(lock::view)
        .run();
}
