use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Mutex;
use std::time::Duration;

use amane::{Animation, Blend, Color, Easing};

/// Matches niri's default `workspace-switch` spring (`damping-ratio=1.0`, `stiffness=1000`),
/// which reaches ~50% at 53ms, ~95% at 150ms, and visually settles around ~240ms.
pub const WORKSPACE_SWITCH: Duration = Duration::from_millis(240);

/// Matches niri's default `window-open` / `window-close` duration (150ms).
pub const OVERLAY: Duration = Duration::from_millis(150);

/// Snappy rhythm for toggles, active button pills, and status highlights.
pub const CONTROL: Duration = Duration::from_millis(150);

/// Fast highlight tracking for keyboard navigation in lists.
pub const SELECTION: Duration = Duration::from_millis(100);

/// Scales a color's alpha channel while preserving its RGB channels, avoiding
/// dark interpolation artifacts when fading from `Color::TRANSPARENT` on light themes.
pub fn scale_alpha(color: Color, factor: f32) -> Color {
    let a = (f32::from(color.alpha()) * factor.clamp(0.0, 1.0)).round() as u8;
    Color::rgba(color.red(), color.green(), color.blue(), a)
}

/// Persistent keyed map of `Animation`s for values driven by external services
/// whose state changes are observed during `view()`.
pub struct Track<K, T: Blend = f32> {
    duration: Duration,
    easing: Easing,
    entries: Mutex<HashMap<K, Animation<T>>>,
}

impl<K: Eq + Hash, T: Blend> Track<K, T> {
    pub fn new(duration: Duration) -> Self {
        Self {
            duration,
            easing: Easing::Out,
            entries: Mutex::new(HashMap::new()),
        }
    }

    /// Starts at `target` on first sight (no startup jump) and smoothly animates
    /// whenever `target` changes.
    pub fn step(&self, key: K, target: T) -> T {
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let anim = map.entry(key).or_insert_with(|| {
            Animation::new(target)
                .duration(self.duration)
                .easing(self.easing)
        });
        anim.to(target);
        anim.value()
    }

    /// Starts at `initial` on first sight and immediately animates toward `target`.
    pub fn enter(&self, key: K, initial: T, target: T) -> T {
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let anim = map.entry(key).or_insert_with(|| {
            let mut a = Animation::new(initial)
                .duration(self.duration)
                .easing(self.easing);
            a.to(target);
            a
        });
        anim.to(target);
        anim.value()
    }

    /// Animates an existing entry toward `target`, returning `None` if absent.
    pub fn step_if_present(&self, key: &K, target: T) -> Option<T> {
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let anim = map.get_mut(key)?;
        anim.to(target);
        Some(anim.value())
    }

    pub fn remove(&self, key: &K) {
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        map.remove(key);
    }

    pub fn retain(&self, mut keep: impl FnMut(&K) -> bool) {
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        map.retain(|k, _| keep(k));
    }

    pub fn clear(&self) {
        let mut map = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        map.clear();
    }
}
