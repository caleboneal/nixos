use std::time::Duration;

use amane::Service;

pub struct Clock {
    pub time: String,
}

impl Service for Clock {
    fn new() -> Self {
        Self {
            time: amane::output("date +%H:%M"),
        }
    }

    fn interval() -> Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        let time = amane::output("date +%l:%M");
        let changed = time != self.time;
        self.time = time;
        changed
    }
}
