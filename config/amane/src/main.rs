mod bar;
mod clock;
mod lock;
mod wallpaper;

use amane::{App, Lock};

fn main() {
    App::new()
        .ipc("lock", |_| {
            Lock::start();
            String::from("locked")
        })
        .window_per_monitor(wallpaper::view)
        .window_per_monitor(bar::view)
        .lock(lock::view)
        .run();
}
