//! Android host for the same egui App and playback threads used on desktop.
use jni::{JavaVM, objects::{JObject, JString, JValue}};
use std::path::PathBuf;

pub mod rfd;
pub mod tray;

pub static ACTIVITY: std::sync::Mutex<Option<android_activity::AndroidApp>> = std::sync::Mutex::new(None);

// The activity is the global JNI reference owned by android-activity. Keep all
// argument/result locals in a frame since the egui thread lives for the whole run.
fn request(action: &str, value: &str) -> anyhow::Result<String> {
    let app = ACTIVITY.lock().unwrap().clone().ok_or_else(|| anyhow::anyhow!("Activity closed"))?;
    let context = ndk_context::android_context();
    // SAFETY: android-activity installs these handles before calling android_main.
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }?;
    let mut env = vm.attach_current_thread()?;
    env.with_local_frame(12, |env| {
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        let op = env.new_string(action)?;
        let arg = env.new_string(value)?;
        let result = env.call_method(&activity, "aeriRequest",
            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
            &[JValue::Object(&op), JValue::Object(&arg)])?.l()?;
        let text = JString::from(result);
        Ok(env.get_string(&text)?.into())
    })
}

pub fn accent() -> Option<[egui::Color32; 2]> {
    let colors = request("accent", "").ok()?;
    let (dark, light) = colors.split_once(',')?;
    let rgb = |s: &str| {
        let [_, r, g, b] = s.parse::<i32>().ok()?.to_be_bytes();
        Some(egui::Color32::from_rgb(r, g, b))
    };
    Some([rgb(dark)?, rgb(light)?])
}

pub fn message(action: &str, value: &str) {
    if let Err(e) = request(action, value) { log::warn!("Android {action}: {e}"); }
}

/// What's left of the window between the status and navigation bars, which stay in sight.
pub fn between_bars(window: egui::Rect) -> egui::Rect {
    let Some(app) = ACTIVITY.lock().unwrap().clone() else { return window };
    let inside = app.content_rect();
    let Some(px) = app.native_window().filter(|_| inside.bottom > inside.top) else { return window };
    let points = |x: i32, y: i32| egui::pos2(x as f32, y as f32) * (window.width() / px.width() as f32);
    egui::Rect::from_min_max(points(inside.left, inside.top), points(inside.right, inside.bottom)).intersect(window)
}

/// How it runs here, for the log: after every 3 seconds of movement, the frames a second and
/// what each cost this thread. Few frames that cost little were held back by the screen.
pub fn note_frame() {
    static SEEN: std::sync::Mutex<[f64; 6]> = std::sync::Mutex::new([0.0; 6]);
    let clock = |id| {
        let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        // SAFETY: it only writes the time.
        unsafe { libc::clock_gettime(id, &mut t) };
        t.tv_sec as f64 * 1e3 + t.tv_nsec as f64 / 1e6
    };
    let (now, cpu) = (clock(libc::CLOCK_MONOTONIC), clock(libc::CLOCK_THREAD_CPUTIME_ID));
    let [last, last_cpu, frames, ms, work, most] = &mut *SEEN.lock().unwrap();
    let (gap, took) = (now - *last, cpu - *last_cpu);
    (*last, *last_cpu) = (now, cpu);
    // Further apart, nothing moved.
    if gap < 90.0 {
        (*frames, *ms, *work, *most) = (*frames + 1.0, *ms + gap, *work + took, most.max(took));
    }
    if *ms > 3000.0 {
        log::info!("{:.0} frames a second, {:.1} ms of work each, {most:.0} at most", *frames * 1e3 / *ms, *work / *frames);
        (*frames, *ms, *work, *most) = (0.0, 0.0, 0.0, 0.0);
    }
}

mod layout;
pub use layout::{Layout, slider_touch};

pub mod login {
    use super::*;
    #[derive(Clone, Copy)]
    pub enum Site { Google, Spotify }
    pub enum Outcome { Cookie(String), Cancelled, Failed(String) }
    pub fn spawn(site: Site, _: PathBuf, done: impl FnOnce(Outcome) + Send + 'static) {
        std::thread::spawn(move || {
            let action = match site { Site::Google => "youtube", Site::Spotify => "spotify" };
            done(match request(action, "") {
                Ok(s) if s.is_empty() => Outcome::Cancelled,
                Ok(s) => Outcome::Cookie(s),
                Err(e) => Outcome::Failed(e.to_string()),
            });
        });
    }
    pub fn forget(_: &std::path::Path) { message("signout", ""); }
}

pub mod turnstile {
    pub fn obtain(_: std::path::PathBuf) -> anyhow::Result<String> {
        let token = super::request("lyrics", "")?;
        anyhow::ensure!(!token.is_empty(), "Lyrics verification canceled");
        Ok(token)
    }
}

static MOBILE_DATA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn on_mobile_data() -> bool {
    MOBILE_DATA.load(std::sync::atomic::Ordering::Relaxed)
}

use souvlaki::{MediaControlEvent, MediaPosition};
type Handler = Box<dyn Fn(MediaControlEvent) + Send + Sync>;
static CONTROLS: std::sync::Mutex<Option<Handler>> = std::sync::Mutex::new(None);

pub fn controls(handler: Option<Handler>) {
    *CONTROLS.lock().unwrap() = handler;
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_app_aerimusic_android_PlayerService_command(
    _: jni::JNIEnv, _: jni::objects::JClass, action: i32, pos: i64,
) {
    let ev = match action {
        0 => MediaControlEvent::Pause,
        1 => MediaControlEvent::Play,
        2 => MediaControlEvent::Next,
        3 => MediaControlEvent::Previous,
        4 => MediaControlEvent::SetPosition(MediaPosition(std::time::Duration::from_millis(pos.max(0) as u64))),
        5 => return MOBILE_DATA.store(pos == 1, std::sync::atomic::Ordering::Relaxed),
        _ => return,
    };
    if let Ok(guard) = CONTROLS.lock() && let Some(send) = &*guard { send(ev); }
}
