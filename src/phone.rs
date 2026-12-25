//! Phones (Android, Cheip OS and other Linux phone shells): one small window, always the whole
//! screen, no title bar, a finger instead of a pointer. The pages are the desktop's. What
//! changes is around them: tabs along the bottom instead of the sidebar, and a player bar
//! with room for a thumb.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// The smallest a phone's window may be (points): the shell decides its size, not the app.
pub const MIN_SIZE: [f32; 2] = [240.0, 160.0];
/// A window on first launch there, until the shell gives it its own size.
pub const SIZE: [f32; 2] = [360.0, 616.0];
/// Narrower than this, the phone layout; a wider one (a tablet) keeps the sidebar.
const NARROW: f32 = 700.0;

static IS_NARROW: AtomicBool = AtomicBool::new(false);

/// Whether this is a phone: Android always is, and Cheip OS says so in `XDG_CURRENT_DESKTOP`.
/// `YTM_PHONE` set to 1 or 0 decides it anywhere else.
pub fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    cfg!(target_os = "android") || *ON.get_or_init(|| decide(std::env::var("YTM_PHONE").ok().as_deref(), &std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()))
}

fn decide(forced: Option<&str>, desktop: &str) -> bool {
    match forced.map(str::trim) {
        Some("1") => true,
        Some("0") => false,
        _ => desktop.split(':').any(|d| d.trim().eq_ignore_ascii_case("cheip")),
    }
}

/// Once a frame, before anything is laid out: whether the window has the phone layout.
pub fn sync(ctx: &egui::Context) {
    IS_NARROW.store(on() && ctx.content_rect().width() < NARROW, Ordering::Relaxed);
    if on() && !cfg!(target_os = "android") {
        // The shell drops the picture of a window it hides, and nothing tells the app that
        // it's back on screen: with a frame due every second, it's drawn again at once.
        ctx.request_repaint_after(Duration::from_secs(1));
    }
}

/// Whether this frame has the phone layout.
pub fn narrow() -> bool {
    IS_NARROW.load(Ordering::Relaxed)
}

/// The time to the next frame of what only moves along with the music: the progress line,
/// the playing song's bars, the lyrics' words. `gap` on a computer, at least `phone` on a
/// phone. A frame lays the whole page out again, and 30 to 60 a second for as long as the
/// music plays kept a phone's processor busy and the phone warm. Android's are faster ones,
/// where fewer frames look like a slow app.
pub fn gap(gap: Duration, phone: Duration) -> Duration {
    if on() && !cfg!(target_os = "android") { gap.max(phone) } else { gap }
}

/// Back was pressed, and nothing open on the page took it.
static BACK: AtomicBool = AtomicBool::new(false);

/// Takes the phone's Back out of `events`: whether it was pressed. Cheip OS sends it as
/// browsers know it, Alt+←, all at one stroke. Alt is up again by the time a frame looks
/// at what's held, so each key's own modifiers tell it.
pub fn take_back(events: &mut Vec<egui::Event>) -> bool {
    let mut pressed = false;
    events.retain(|e| {
        let egui::Event::Key { key, pressed: down, repeat, modifiers, .. } = e else { return true };
        let back = *key == egui::Key::BrowserBack || (*key == egui::Key::ArrowLeft && modifiers.alt);
        pressed |= back && *down && !*repeat;
        !back
    });
    pressed
}

/// Back goes to the page, not to something open on it.
pub fn page_back() {
    BACK.store(true, Ordering::Relaxed);
}

/// Whether the page is to go back, said once.
pub fn goes_back() -> bool {
    BACK.swap(false, Ordering::Relaxed)
}

/// The full window's least size here.
pub fn min_size() -> [f32; 2] {
    if on() { MIN_SIZE } else { crate::MIN_SIZE }
}

#[cfg(test)]
mod tests {
    use super::{decide, take_back};
    use egui::{Event, Key, Modifiers};

    #[test]
    fn a_phone_is_known_by_its_desktop_or_the_override() {
        assert!(decide(None, "cheip"));
        assert!(decide(None, "Cheip:GNOME"));
        assert!(!decide(None, "GNOME"));
        assert!(!decide(None, ""));
        assert!(decide(Some("1"), "GNOME"));
        assert!(!decide(Some("0"), "cheip"));
        assert!(decide(Some(""), "cheip"));
    }

    fn key(key: Key, pressed: bool, modifiers: Modifiers) -> Event {
        Event::Key { key, physical_key: None, pressed, repeat: false, modifiers }
    }

    #[test]
    fn back_is_heard_though_alt_is_up_again() {
        // As it comes in one frame: the arrow down and up while Alt is held, then a letter.
        let mut events = vec![key(Key::ArrowLeft, true, Modifiers::ALT), key(Key::ArrowLeft, false, Modifiers::ALT), key(Key::A, true, Modifiers::NONE)];
        assert!(take_back(&mut events));
        assert_eq!(events, vec![key(Key::A, true, Modifiers::NONE)]);
        // An arrow by itself seeks, and stays.
        let mut events = vec![key(Key::ArrowLeft, true, Modifiers::NONE)];
        assert!(!take_back(&mut events));
        assert_eq!(events.len(), 1);
        assert!(take_back(&mut vec![key(Key::BrowserBack, true, Modifiers::NONE)]));
    }
}
