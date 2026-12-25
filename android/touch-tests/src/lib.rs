//! Headless egui regression tests. Exercise the app's Android input adapter
//! against a small playlist fixture without a device or a network account.
#![cfg(test)]
use egui::{
    Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Sense, TouchPhase, pos2, vec2,
};
#[path = "../../../src/android/layout.rs"]
mod layout;
const MIN_SIZE: [f32; 2] = [760., 480.];
fn touch(phase: TouchPhase, y: f32) -> Vec<Event> {
    touch_at(phase, pos2(172., y))
}

fn touch_at(phase: TouchPhase, p: Pos2) -> Vec<Event> {
    let touch = Event::Touch {
        device_id: egui::TouchDeviceId(1),
        id: egui::TouchId(1),
        phase,
        pos: p,
        force: None,
    };
    let press = |pressed| Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    match phase {
        TouchPhase::Start => vec![touch, Event::PointerMoved(p), press(true)],
        TouchPhase::Move => vec![touch, Event::PointerMoved(p)],
        _ => vec![touch, press(false), Event::PointerGone],
    }
}

fn test(w: f32, batched: bool) {
    let ctx = Context::default();
    let mut layout = layout::Layout::default();
    let mut t = 0.;
    let mut count = 0;
    let mut frame = |events: Vec<Event>| {
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(w, 740.))),
            time: Some(t),
            events,
            ..Default::default()
        };
        t += 1. / 60.;
        layout.adapt_input(&ctx, &mut raw);
        let mut scroll = 0.;
        let mut output = ctx.run_ui(raw, |ui| {
            let out = egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    let available = ui.available_width();
                    for _ in 0..50 {
                        let (r, _) = ui.allocate_exact_size(vec2(available, 74.), Sense::hover());
                        let res = ui.interact(
                            r.with_max_x(r.right() - 48.),
                            ui.next_auto_id().with("tap"),
                            Sense::click(),
                        );
                        if res.clicked() {
                            count += 1;
                        }
                    }
                });
            scroll = out.state.clamped_offset().y;
        });
        output.textures_delta.clear();
        (count, scroll)
    };
    for _ in 0..3 {
        frame(vec![]);
    }
    use TouchPhase::*;
    let batch = [touch(Start, 600.), touch(Move, 607.), touch(End, 607.)].concat();
    frame(batch);
    let tap = frame(vec![]);
    assert_eq!(tap.0, 1, "tap {w}: {tap:?}");
    for _ in 0..10 {
        frame([touch(Start, 600.), touch(End, 600.)].concat());
        frame(vec![]);
    }
    assert_eq!(frame(vec![]).0, 11);
    let swipe = if batched {
        frame(
            [
                touch(Start, 600.),
                touch(Move, 510.),
                touch(Move, 420.),
                touch(End, 420.),
            ]
            .concat(),
        );
        frame(vec![]);
        frame(vec![])
    } else {
        frame(touch(Start, 600.));
        for n in 1..11 {
            frame(touch(Move, 600. - 18. * n as f32));
        }
        frame(touch(End, 420.))
    };
    assert!(swipe.0 == 11 && swipe.1 > 100., "swipe {w}: {swipe:?}");
}

#[test]
fn one_tap_one_action_and_swipes_scroll() {
    for w in [360., 390., 412., 480.] {
        for batched in [true, false] {
            test(w, batched);
        }
    }
}

#[test]
fn the_first_swipe_scrolls() {
    let ctx = Context::default();
    let mut layout = layout::Layout::default();
    let mut frame = |events| {
        let screen_rect = Some(Rect::from_min_size(Pos2::ZERO, vec2(360., 740.)));
        let mut raw = RawInput { screen_rect, events, ..Default::default() };
        layout.adapt_input(&ctx, &mut raw);
        let mut offset = 0.;
        let mut output = ctx.run_ui(raw, |ui| {
            let out = egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| ui.add_space(3000.));
            offset = out.state.clamped_offset().y;
        });
        output.textures_delta.clear();
        offset
    };
    frame(vec![]);
    frame(vec![]);
    frame(touch(TouchPhase::Start, 600.));
    frame(touch(TouchPhase::Move, 500.));
    assert!(frame(touch(TouchPhase::Move, 400.)) > 100.);
}

#[test]
fn rotation_preserves_zoom() {
    let ctx = Context::default();
    let mut layout = layout::Layout::default();
    for (width, height, portrait) in [(360., 740., true), (960., 540., false), (360., 740., true)] {
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, height))),
            ..Default::default()
        };
        layout.adapt_input(&ctx, &mut raw);
        assert_eq!(layout.portrait, portrait);
        assert_eq!(layout.saved_zoom(ctx.zoom_factor()), 1.);
    }
}

#[test]
fn keyboard_keeps_phone_controls() {
    let ctx = Context::default();
    let mut layout = layout::Layout::default();
    for h in [800., 320., 800.] {
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(412., h))),
            ..Default::default()
        };
        layout.adapt_input(&ctx, &mut raw);
        assert!(layout.portrait);
    }
}

#[test]
fn vertical_swipes_over_settings_never_change_a_slider() {
    use TouchPhase::*;
    let ctx = Context::default();
    let mut layout = layout::Layout::default();
    let mut changes = 0;
    let mut frame = |events| {
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(360., 740.))),
            events, ..Default::default()
        };
        layout.adapt_input(&ctx, &mut raw);
        let mut offset = 0.;
        let mut output = ctx.run_ui(raw, |ui| {
            let out = egui::ScrollArea::vertical().show(ui, |ui| {
                    for _ in 0..50 {
                        let (_, resp) = ui.allocate_exact_size(vec2(320., 60.), Sense::click());
                        if layout::slider_touch(&resp).is_some() { changes += 1; }
                    }
                });
            offset = out.state.clamped_offset().y;
        });
        output.textures_delta.clear();
        (changes, offset, ctx.input(|i| i.pointer.primary_down()))
    };
    frame(vec![]);
    frame(vec![]);
    frame(touch(Start, 480.));
    let cancel = vec![touch(Cancel, 480.)[0].clone(), Event::PointerGone];
    assert_eq!(frame(cancel), (0, 0., false));
    frame(touch(Start, 480.));
    frame(touch_at(Move, pos2(230., 481.)));
    assert!(frame(touch_at(End, pos2(230., 481.))).0 > 0);
    let count = frame(vec![]).0;
    frame([touch(Start, 500.), touch(End, 360.)].concat());
    frame(vec![]);
    let after = frame(vec![]);
    assert_eq!(after.0, count);
    assert!(after.1 > 80., "{after:?}");
    frame(touch(Start, 400.));
    frame(touch(Move, 320.));
    let up = frame(touch(Move, 260.));
    let down = frame(touch(Move, 380.));
    assert!(down.1 < up.1, "{up:?} {down:?}");
    assert_eq!(frame(touch(End, 380.)).0, count);
}
