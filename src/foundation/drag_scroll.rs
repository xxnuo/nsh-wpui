//! Cross-platform mouse-drag scroll adaptation and pointer-claim coordination.
//!
//! NSH desktop backends intentionally reserve native scroll-view dragging for
//! touchscreens (`PointerType::Touch`) while leaving mouse drags to the app.
//! Windows Phone UI apps and OS shells expect click-and-drag scrolling with a
//! mouse on desktop just like touch scrolling on a Lumia. [`wp_scroll`] and
//! [`wp_scroll_x`] attach directional mouse-drag scrolling (with momentum
//! coasting and automatic child press cancellation past NSH's `10pt` press
//! slop) without interfering with native 120Hz touch scrolling on mobile.
//!
//! Inner 2D/scrubbing controls (`InkPresenter`, `WpMap`, `PowerOffCurtain`,
//! `MediaPlayer` timeline/volume, `WordFlowKeyboard`, `ListView` reorder grips,
//! `StartScreen` edit-mode tile drags, and `Switch` horizontal drags) call
//! [`claim_pointer`] on `TouchPhase::Start` and [`release_pointer`] on
//! `TouchPhase::End` / `TouchPhase::Cancel` so enclosing [`wp_scroll`],
//! [`Pivot`](crate::Pivot), [`Panorama`](crate::Panorama), and
//! [`StartScreen`](crate::StartScreen) containers never hijack their drags.

use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::Rc,
};

use nsh_core::{PointerType, TouchEvent, TouchPhase, geometry::point, prelude::*};

use crate::foundation::motion::VelocityTracker;

thread_local! {
    static CLAIMED_POINTERS: RefCell<HashSet<u32>> = RefCell::new(HashSet::new());
}

/// Marks pointer `id` as owned by an inner interactive drag control so outer
/// scroll views, `Pivot`, `Panorama`, and `StartScreen` ignore it until released.
pub fn claim_pointer(id: u32) {
    CLAIMED_POINTERS.with(|set| {
        set.borrow_mut().insert(id);
    });
}

/// Releases pointer `id` previously claimed with [`claim_pointer`].
pub fn release_pointer(id: u32) {
    CLAIMED_POINTERS.with(|set| {
        set.borrow_mut().remove(&id);
    });
}

/// Returns `true` if pointer `id` is currently claimed by an inner drag control.
pub fn is_pointer_claimed(id: u32) -> bool {
    CLAIMED_POINTERS.with(|set| set.borrow().contains(&id))
}

/// Creates a vertical NSH [`Scroll`] container enhanced with desktop mouse
/// click-and-drag scrolling and momentum coasting.
pub fn wp_scroll() -> Scroll {
    enable_mouse_drag_scroll(scroll(), false)
}

/// Creates a horizontal NSH [`Scroll`] container enhanced with desktop mouse
/// click-and-drag scrolling and momentum coasting.
pub fn wp_scroll_x() -> Scroll {
    enable_mouse_drag_scroll(scroll().horizontal(), true)
}

/// Attaches directional desktop mouse-drag scrolling (with momentum coasting)
/// to an existing NSH [`Scroll`] container while keeping native touchscreen
/// scrolling untouched (`PointerType::Touch`).
pub fn enable_mouse_drag_scroll(sc: Scroll, horizontal: bool) -> Scroll {
    let sc_ref = element_ref();
    let offset = Rc::new(Cell::new((0.0_f32, 0.0_f32)));
    // (pointer_id, start_x, start_y, base_scroll_x, base_scroll_y, engaged)
    let drag: Rc<Cell<Option<(u32, f32, f32, f32, f32, bool)>>> = Rc::new(Cell::new(None));
    let tracker = VelocityTracker::new();

    let offset_scroll = offset.clone();
    let offset_touch = offset;
    let sc_ref_touch = sc_ref.clone();

    sc.element_ref(&sc_ref)
        .on_scroll(move |ev: &ScrollEvent| {
            offset_scroll.set((ev.offset.x.0, ev.offset.y.0));
        })
        .on_touch(move |ev: &TouchEvent| {
            let Some(pt) = ev.points.first() else {
                return;
            };
            // Keep native 120Hz touchscreen scroll physics completely untouched.
            if pt.pointer_type == PointerType::Touch {
                return;
            }
            if is_pointer_claimed(pt.id) {
                drag.set(None);
                return;
            }
            let px_x = f32::from(pt.page.x);
            let px_y = f32::from(pt.page.y);

            match ev.phase {
                TouchPhase::Start => {
                    let (bx, by) = offset_touch.get();
                    tracker.reset();
                    tracker.push(px_x, px_y, ev.timestamp);
                    drag.set(Some((pt.id, px_x, px_y, bx, by, false)));
                }
                TouchPhase::Move => {
                    let Some((pid, sx, sy, bx, by, mut engaged)) = drag.get() else {
                        return;
                    };
                    if pid != pt.id {
                        return;
                    }
                    tracker.push(px_x, px_y, ev.timestamp);
                    let dx = px_x - sx;
                    let dy = px_y - sy;
                    if !engaged {
                        let activates = if horizontal {
                            dx.abs() > 6.0 && dx.abs() > dy.abs() * 1.1
                        } else {
                            dy.abs() > 6.0 && dy.abs() >= dx.abs() * 1.1
                        };
                        if activates {
                            engaged = true;
                            drag.set(Some((pid, sx, sy, bx, by, true)));
                        }
                    }
                    if engaged {
                        let nx = if horizontal { (bx - dx).max(0.0) } else { bx };
                        let ny = if !horizontal { (by - dy).max(0.0) } else { by };
                        offset_touch.set((nx, ny));
                        sc_ref_touch.scroll_to(point(px(nx), px(ny)), false);
                    }
                }
                TouchPhase::End => {
                    if let Some((pid, _, _, _, _, engaged)) = drag.replace(None)
                        && pid == pt.id
                        && engaged
                    {
                        let (vx, vy) = tracker.velocity();
                        let (cx, cy) = offset_touch.get();
                        if horizontal && vx.abs() > 160.0 {
                            let target_x = (cx - vx * 0.20).max(0.0);
                            offset_touch.set((target_x, cy));
                            sc_ref_touch.scroll_to(point(px(target_x), px(cy)), true);
                        } else if !horizontal && vy.abs() > 160.0 {
                            let target_y = (cy - vy * 0.20).max(0.0);
                            offset_touch.set((cx, target_y));
                            sc_ref_touch.scroll_to(point(px(cx), px(target_y)), true);
                        }
                    }
                }
                TouchPhase::Cancel => {
                    drag.set(None);
                }
            }
        })
}
