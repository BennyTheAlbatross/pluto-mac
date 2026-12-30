use crate::{
    desktop::{WindowAction, sketchybar, window_actions},
    theme::Theme,
};
use dispatch2::DispatchQueue;
use eframe::{CreationContext, egui};
use objc2::{MainThreadMarker, rc::Retained};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSEvent, NSFloatingWindowLevel, NSScreen, NSView,
    NSWindow, NSWindowAnimationBehavior, NSWindowCollectionBehavior,
};
use objc2_foundation::NSPoint;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    cell::RefCell,
    fs::File,
    io,
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
    path::{Path, PathBuf},
    ptr, thread,
    time::Duration,
};

thread_local! {
    static PANEL: RefCell<Option<Panel>> = const { RefCell::new(None) };
}

struct Panel {
    window: Retained<NSWindow>,
    ctx: egui::Context,
    theme: Theme,
    shown: bool,
    startup: Option<(PathBuf, WindowAction)>,
}

type Anchor = [f64; 4];

pub fn attach(cc: &CreationContext<'_>, events: PathBuf, action: WindowAction) -> io::Result<()> {
    let mtm =
        MainThreadMarker::new().ok_or_else(|| io::Error::other("expected the AppKit thread"))?;
    let Ok(handle) = cc.window_handle() else {
        return Err(io::Error::other("could not get the planner window handle"));
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return Err(io::Error::other("expected an AppKit window"));
    };
    // The winit handle borrows a live NSView on this thread. Retain only its window.
    let view = unsafe { &*handle.ns_view.cast::<NSView>().as_ptr() };
    let window = view
        .window()
        .ok_or_else(|| io::Error::other("planner view has no window"))?;
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    window.setLevel(NSFloatingWindowLevel);
    window.setAnimationBehavior(NSWindowAnimationBehavior::None);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::MoveToActiveSpace
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    // eframe orders the window front after its first paint. Start transparent
    // and complete the first show/hide after that frame, so login does not flash.
    window.setAlphaValue(0.0);
    let mut theme = Theme::new();
    theme.refresh(&cc.egui_ctx);
    PANEL.with_borrow_mut(|panel| {
        *panel = Some(Panel {
            window,
            ctx: cc.egui_ctx.clone(),
            theme,
            shown: false,
            startup: Some((events, action)),
        });
    });
    Ok(())
}

pub fn after_first_update() {
    let startup = PANEL.with_borrow_mut(|panel| panel.as_mut()?.startup.take());
    if let Some((events, action)) = startup {
        DispatchQueue::main().exec_async(move || {
            if action == WindowAction::Start {
                dismiss();
            }
            thread::spawn(move || {
                if action != WindowAction::Start {
                    dispatch(action);
                }
                watch_requests(&events);
            });
        });
    }
}

pub fn visible() -> bool {
    PANEL.with_borrow(|panel| panel.as_ref().is_some_and(|panel| panel.shown))
}

pub fn refresh_theme() {
    PANEL.with_borrow_mut(|panel| {
        if let Some(panel) = panel {
            panel.theme.refresh(&panel.ctx);
        }
    });
}

pub fn dismiss() {
    PANEL.with_borrow_mut(|panel| {
        if let Some(panel) = panel {
            panel.shown = false;
            panel.window.orderOut(None);
        }
    });
}

fn dispatch(action: WindowAction) {
    let anchors = read_anchors();
    DispatchQueue::main().exec_async(move || {
        if action == WindowAction::Toggle && visible() {
            dismiss();
            return;
        }
        PANEL.with_borrow_mut(|panel| {
            let (Some(panel), Some(mtm)) = (panel, MainThreadMarker::new()) else {
                return;
            };
            panel.theme.refresh(&panel.ctx);
            position(&panel.window, &anchors, mtm);
            panel.shown = true;
            panel.window.setAlphaValue(1.0);
            let app = NSApplication::sharedApplication(mtm);
            #[allow(deprecated)]
            app.activateIgnoringOtherApps(true);
            panel.window.makeKeyAndOrderFront(None);
            panel.ctx.request_repaint();
        });
    });
}

fn read_anchors() -> Vec<Anchor> {
    let Ok(output) = sketchybar().args(["--query", "omarchy_planner"]).output() else {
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

fn watch_requests(events: &Path) {
    let drain = || {
        for action in window_actions(events) {
            dispatch(action);
        }
    };
    // kqueue wakes the resident app only when a new request is published.
    // A cheap poll keeps the keyboard usable if a host disallows vnode filters.
    if let Ok((_directory, queue)) = watch_directory(events) {
        let mut event = std::mem::MaybeUninit::<libc::kevent>::uninit();
        loop {
            drain();
            // SAFETY: valid queue, output slot, and live directory fd.
            let result = unsafe {
                libc::kevent(
                    queue.as_raw_fd(),
                    ptr::null(),
                    0,
                    event.as_mut_ptr(),
                    1,
                    ptr::null(),
                )
            };
            if result < 0 && io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
                break;
            }
        }
    }
    loop {
        drain();
        thread::sleep(Duration::from_millis(40));
    }
}

fn watch_directory(events: &Path) -> io::Result<(File, OwnedFd)> {
    let file = File::open(events)?;
    // SAFETY: kqueue returns an owned fd on success.
    let fd = unsafe { libc::kqueue() };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let queue = unsafe { OwnedFd::from_raw_fd(fd) };
    let interest = libc::kevent {
        ident: file.as_raw_fd() as libc::uintptr_t,
        filter: libc::EVFILT_VNODE,
        flags: libc::EV_ADD | libc::EV_CLEAR,
        fflags: libc::NOTE_WRITE,
        data: 0,
        udata: ptr::null_mut(),
    };
    // SAFETY: valid fds and input event.
    let result = unsafe {
        libc::kevent(
            queue.as_raw_fd(),
            &interest,
            1,
            ptr::null_mut(),
            0,
            ptr::null(),
        )
    };
    if result < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((file, queue))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_widget_bounds_and_ignores_missing_geometry() {
        assert_eq!(
            anchors_from_json(
                br#"{"bounding_rects":{"display-1":{"origin":[1190,4],"size":[59,38]}}}"#
            ),
            vec![[1190.0, 4.0, 59.0, 38.0]]
        );
        assert!(anchors_from_json(b"").is_empty());
    }

    #[test]
    fn resident_queue_wakes_for_a_toggle() -> io::Result<()> {
        use crate::desktop::WindowControl;
        let dir =
            std::env::temp_dir().join(format!("omarchy-planner-queue-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let db = dir.join("planner.sqlite3");
        let owner = WindowControl::acquire(&db, WindowAction::Start)?.unwrap();
        let (_directory, queue) = watch_directory(owner.events())?;
        assert!(WindowControl::acquire(&db, WindowAction::Toggle)?.is_none());
        let mut event = std::mem::MaybeUninit::<libc::kevent>::uninit();
        let timeout = libc::timespec {
            tv_sec: 1,
            tv_nsec: 0,
        };
        // SAFETY: the queue and both pointers are valid for this call.
        let ready = unsafe {
            libc::kevent(
                queue.as_raw_fd(),
                ptr::null(),
                0,
                event.as_mut_ptr(),
                1,
                &timeout,
            )
        };
        assert_eq!(ready, 1);
        assert!(matches!(
            window_actions(owner.events()).as_slice(),
            [WindowAction::Toggle]
        ));
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }
}
