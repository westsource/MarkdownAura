//! macOS window drag: only the title bar moves the window.
//!
//! tao's `TaoWindow` overrides `sendEvent:` and, while `movableByWindowBackground` is set, calls
//! `performWindowDragWithEvent:` on *every* left mouse-down — the rendered content included, so
//! selecting text or panning a diagram dragged the whole window. The flag cannot simply be
//! dropped either: the frontend's `startDragging` arrives over the async IPC, and by then the
//! mouse-down is no longer `NSApp.currentEvent`, so the drag never starts (the reason the flag
//! was added in the first place).
//!
//! So the window keeps the flag — tao starts the drag synchronously, while the event is still
//! current — and tao's own `sendEvent:` implementation is replaced (method swizzling) with one
//! that gates it: a left mouse-down below the title bar band is handed to tao's *original*
//! implementation with the flag temporarily off, then the flag is restored before the event goes
//! on to the webview. Buttons, text selection and the diagram viewer's pan reach the webview
//! untouched; only the bar's own surface drags.
//!
//! Swizzling the method on tao's existing class — rather than re-classing the instance into a
//! subclass — is deliberate: isa-swizzling breaks AppKit's per-class dynamic-properties cache,
//! which aborts in the title bar's section layout (`NSDP_getComputedPropertyValue`, `imp != NULL`).
//! Replacing the IMP leaves the class object itself untouched, so that machinery keeps working.
//!
//! The band is the title bar's height in *points*, read from the frontend's own `--h-title`
//! token at boot and on every change of chrome (immersive hides the title bar: the band goes to
//! zero and nothing drags).
//!
//! The same swizzle also keeps the traffic lights on the bar's midline. AppKit re-lays the
//! titlebar container on resize, focus and fullscreen transitions and the buttons drift back to
//! the top (measured: centre y=11.5 instead of 19); the builder's `traffic_light_inset` cannot
//! hold them either — tao/wry re-apply it from `drawRect:` with their own geometry. So the
//! builder inset is not set at all, and every event that passes through `sendEvent:` re-pins the
//! three buttons after dispatch, when AppKit's layout for that event has already run.

use std::sync::atomic::{AtomicU64, Ordering};

use objc2::runtime::{AnyObject, Imp, Sel};
use objc2::{ffi, sel};
use objc2_app_kit::{NSEvent, NSEventType, NSWindow, NSWindowButton};
use objc2_foundation::NSPoint;

/// Title bar band height in points, stored as `f64` bits. Zero — the initial value — means
/// nothing drags until the frontend reports the real height.
static DRAG_BAND: AtomicU64 = AtomicU64::new(0);

/// tao's original `sendEvent:` implementation, captured at install. Called for every event; the
/// flag is what decides whether tao's own left-mouse-down branch starts a drag.
static ORIGINAL_SEND_EVENT: AtomicU64 = AtomicU64::new(0);

/// Set once the swizzle is in place, so a second `install` is a no-op. A flag rather than a
/// function-pointer comparison: those are not guaranteed unique across codegen units.
static INSTALLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Called from the `set_drag_band` command. Points, not pixels: the event's `locationInWindow`
/// and the content view's frame are both in points, whatever the display scale.
pub fn set_band(points: f64) {
    DRAG_BAND.store(points.max(0.0).to_bits(), Ordering::Relaxed);
}

fn band() -> f64 {
    f64::from_bits(DRAG_BAND.load(Ordering::Relaxed))
}

/// Centre the traffic lights on the title bar band's midline. The button's superview is the
/// NSTitlebarView, whose coordinates are bottom-up: centre on the midline (band/2 from the top
/// of the bar) means origin.y = container_h - band/2 - button_h/2. x keeps AppKit's own spacing.
/// A no-op while the band is zero (immersive): the lights hide with the chrome there.
unsafe fn pin_traffic_lights(win: &NSWindow) {
    let band = band();
    if band <= 0.0 {
        return;
    }
    for kind in [
        NSWindowButton::CloseButton,
        NSWindowButton::MiniaturizeButton,
        NSWindowButton::ZoomButton,
    ] {
        if let Some(button) = win.standardWindowButton(kind) {
            let frame = button.frame();
            let Some(container) = button.superview() else { continue };
            let container_h = container.frame().size.height;
            let y = container_h - band / 2.0 - frame.size.height / 2.0;
            if (frame.origin.y - y).abs() > 0.5 {
                button.setFrameOrigin(NSPoint::new(frame.origin.x, y));
            }
        }
    }
}

/// The replacement `sendEvent:`. `this` is the window instance, still tao's own class.
extern "C" fn send_event(this: &AnyObject, cmd: Sel, event: &NSEvent) {
    unsafe {
        let original: extern "C" fn(&AnyObject, Sel, &NSEvent) =
            std::mem::transmute(ORIGINAL_SEND_EVENT.load(Ordering::Relaxed) as usize);
        let win = &*(this as *const AnyObject as *const NSWindow);
        if event.r#type() == NSEventType::LeftMouseDown && win.isMovableByWindowBackground() {
            // Window coordinates are bottom-up; the content view fills the window below the
            // (hidden) native title bar, so its top edge is the title bar band's lower bound.
            let top = win.contentView().map(|v| {
                let frame = v.frame();
                frame.origin.y + frame.size.height
            });
            let in_band = match top {
                Some(top) => event.locationInWindow().y >= top - band(),
                // No content view yet (boot, teardown): nothing to protect, keep tao's behaviour.
                None => true,
            };
            if !in_band {
                win.setMovableByWindowBackground(false);
                original(this, cmd, event);
                win.setMovableByWindowBackground(true);
                pin_traffic_lights(win);
                return;
            }
        }
        original(this, cmd, event);
        pin_traffic_lights(win);
    }
}

/// Replace tao's `sendEvent:` on the window's class with the gating implementation. Called once,
/// right after the window is built. Idempotent: a second call finds the swizzle already in place.
///
/// # Safety
/// `ns_window` must be the live `NSWindow` of the app's only window, and this must run on the main
/// thread before the window processes events. The replacement has the identical signature.
pub unsafe fn install(ns_window: *mut NSWindow) {
    let win = &*ns_window;
    let class = win.class();
    let selector = sel!(sendEvent:);
    let Some(method) = class.instance_method(selector) else {
        // tao always defines sendEvent:; without it there is nothing to gate.
        return;
    };
    if INSTALLED.swap(true, Ordering::Relaxed) {
        return;
    }
    let replacement: Imp = std::mem::transmute(send_event as extern "C" fn(_, _, _));
    let previous = ffi::method_setImplementation(method, replacement);
    if let Some(previous) = previous {
        ORIGINAL_SEND_EVENT.store(previous as usize as u64, Ordering::Relaxed);
    }
}
