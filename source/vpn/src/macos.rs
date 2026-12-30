use eframe::CreationContext;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSEvent, NSFloatingWindowLevel, NSScreen, NSView,
    NSWindow, NSWindowAnimationBehavior, NSWindowCollectionBehavior,
};
use objc2_foundation::NSPoint;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{io, process::Command};

pub type Anchor = [f64; 4];

pub fn attach(cc: &CreationContext<'_>, anchors: &[Anchor]) -> io::Result<()> {
    let mtm =
        MainThreadMarker::new().ok_or_else(|| io::Error::other("expected the AppKit thread"))?;
    let handle = cc.window_handle().map_err(io::Error::other)?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return Err(io::Error::other("expected an AppKit window"));
    };
    // The handle borrows a live NSView on the AppKit thread.
    let view = unsafe { &*handle.ns_view.cast::<NSView>().as_ptr() };
    let window = view
        .window()
        .ok_or_else(|| io::Error::other("VPN view has no window"))?;
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    window.setLevel(NSFloatingWindowLevel);
    window.setAnimationBehavior(NSWindowAnimationBehavior::None);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::MoveToActiveSpace
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    position(&window, anchors, mtm);
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
    window.makeKeyAndOrderFront(None);
    Ok(())
}

pub fn read_anchors() -> Vec<Anchor> {
    let Ok(output) = Command::new("/opt/homebrew/bin/sketchybar")
        .args(["--query", "vpn"])
        .output()
    else {
        return Vec::new();
    };
    anchors_from_json(&output.stdout)
}

fn anchors_from_json(bytes: &[u8]) -> Vec<Anchor> {
    let Ok(item) = serde_json::from_slice::<serde_json::Value>(bytes) else {
        return Vec::new();
    };
    let Some(bounds) = item["bounding_rects"].as_object() else {
        return Vec::new();
    };
    bounds
        .values()
        .filter_map(|rect| {
            let bounds = [
                rect["origin"][0].as_f64()?,
                rect["origin"][1].as_f64()?,
                rect["size"][0].as_f64()?,
                rect["size"][1].as_f64()?,
            ];
            (bounds[2] > 0.0 && bounds[3] > 0.0).then_some(bounds)
        })
        .collect()
}

fn position(window: &NSWindow, anchors: &[Anchor], mtm: MainThreadMarker) {
    let screens = NSScreen::screens(mtm);
    let Some(primary) = screens.firstObject() else {
        return;
    };
    let mouse = NSEvent::mouseLocation();
    let screen = screens
        .iter()
        .find(|screen| {
            let frame = screen.frame();
            (frame.origin.x..frame.origin.x + frame.size.width).contains(&mouse.x)
                && (frame.origin.y..frame.origin.y + frame.size.height).contains(&mouse.y)
        })
        .unwrap_or_else(|| primary.clone());
    let accessible = screen.visibleFrame();
    let frame = screen.frame();
    let primary_top = primary.frame().origin.y + primary.frame().size.height;
    let panel = window.frame().size;
    let right = accessible.origin.x + accessible.size.width;
    let top = accessible.origin.y + accessible.size.height;
    let anchor = anchors.iter().find(|[x, y, _, _]| {
        (frame.origin.x..frame.origin.x + frame.size.width).contains(x)
            && (frame.origin.y..=frame.origin.y + frame.size.height).contains(&(primary_top - y))
    });
    let (x, y) = if let Some([x, y, width, height]) = anchor {
        let item_top = primary_top - y;
        let top_edge = if item_top < frame.origin.y + frame.size.height / 2.0 {
            item_top + panel.height + 6.0
        } else {
            item_top - height - 6.0
        };
        (x + width - panel.width, top_edge)
    } else {
        (right - panel.width - 12.0, top - 42.0)
    };
    window.setFrameTopLeftPoint(NSPoint::new(
        x.clamp(
            accessible.origin.x,
            (right - panel.width).max(accessible.origin.x),
        ),
        y.clamp((accessible.origin.y + panel.height).min(top), top),
    ));
}
