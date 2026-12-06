use std::thread;

use amane::Service;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    pub id: u32,
    pub name: String,
    pub default: bool,
}

#[derive(Default)]
pub struct AudioDevices {
    pub sinks: Vec<AudioDevice>,
    pub sources: Vec<AudioDevice>,
}

impl Service for AudioDevices {
    fn new() -> Self {
        Self::default()
    }

    fn listen() {}
}

impl AudioDevices {
    /// Parses `wpctl status` off the UI thread and updates the device lists.
    pub fn refresh() {
        thread::spawn(|| {
            let output = amane::output("wpctl status");
            let (sinks, sources) = parse_wpctl_status(&output);

            let mut state = Self::write();
            if state.sinks != sinks || state.sources != sources {
                state.sinks = sinks;
                state.sources = sources;
            }
        });
    }

    pub fn set_default(id: u32) {
        thread::spawn(move || {
            let _ = amane::output(&format!("wpctl set-default {id}"));
            let output = amane::output("wpctl status");
            let (sinks, sources) = parse_wpctl_status(&output);

            let mut state = Self::write();
            state.sinks = sinks;
            state.sources = sources;
        });
    }
}

fn parse_wpctl_status(text: &str) -> (Vec<AudioDevice>, Vec<AudioDevice>) {
    let mut sinks = Vec::new();
    let mut sources = Vec::new();

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Section {
        None,
        Audio,
        AudioSinks,
        AudioSources,
    }

    let mut section = Section::None;

    for line in text.lines() {
        let trimmed = line.trim();

        if trimmed == "Audio" {
            section = Section::Audio;
            continue;
        }
        if trimmed == "Video" || trimmed == "Settings" {
            section = Section::None;
            continue;
        }

        if section == Section::None {
            continue;
        }

        if trimmed.contains("Sinks:") {
            section = Section::AudioSinks;
            continue;
        }
        if trimmed.contains("Sources:") {
            section = Section::AudioSources;
            continue;
        }
        if trimmed.contains("Devices:")
            || trimmed.contains("Filters:")
            || trimmed.contains("Streams:")
        {
            section = Section::Audio;
            continue;
        }

        if matches!(section, Section::AudioSinks | Section::AudioSources) {
            if let Some(device) = parse_device_line(trimmed) {
                match section {
                    Section::AudioSinks => sinks.push(device),
                    Section::AudioSources => sources.push(device),
                    _ => {}
                }
            }
        }
    }

    (sinks, sources)
}

fn parse_device_line(line: &str) -> Option<AudioDevice> {
    let stripped = line.trim_start_matches(['│', '├', '└', '─', ' ']);
    if stripped.is_empty() {
        return None;
    }

    let (default, rest) = if let Some(after) = stripped.strip_prefix('*') {
        (true, after.trim_start())
    } else {
        (false, stripped)
    };

    let (id_str, after_id) = rest.split_once('.')?;
    let id: u32 = id_str.trim().parse().ok()?;

    let raw_name = after_id.trim();
    // Strip trailing `[vol: 0.50]` or `[vol: 0.50 MUTED]`
    let name = match raw_name.rfind("[vol:") {
        Some(pos) => raw_name[..pos].trim(),
        None => raw_name,
    };

    if name.is_empty() {
        return None;
    }

    Some(AudioDevice {
        id,
        name: name.to_string(),
        default,
    })
}
