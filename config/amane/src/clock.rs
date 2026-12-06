use std::time::Duration;

use amane::Service;

pub struct Clock {
    pub time: String,
    pub date: String,
}

fn read_time() -> String {
    amane::output("date +%-I:%M")
}

fn read_date() -> String {
    amane::output("date '+%A, %B %-d'")
}

impl Service for Clock {
    fn new() -> Self {
        Self {
            time: read_time(),
            date: read_date(),
        }
    }

    fn interval() -> Duration {
        Duration::from_secs(1)
    }

    fn update(&mut self) -> bool {
        let time = read_time();
        let date = read_date();
        let changed = time != self.time || date != self.date;
        self.time = time;
        self.date = date;
        changed
    }
}
