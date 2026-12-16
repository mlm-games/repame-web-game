//! The floating virtual joystick: the pointer owns the stick from the
//! moment it lands, the ring follows the deflection, and releasing the
//! pointer lets go. Games feed keyboard and stick into one analog vector.

use glam::Vec2;
use repose_core::input::{PointerEvent, PointerKind};
use repose_core::prelude::{Modifier, View};
use repose_core::{Vec2 as CoreVec2, locals};
use repose_ui::{Box as RBox, Spacer, ViewExt as _, ZStack};

use std::cell::RefCell;
use std::rc::Rc;

use super::palette::{Theme, disc, rect};

pub type TouchHandle = Rc<RefCell<TouchState>>;

const MAX_R: f32 = 46.0;
const ZONE_X: f32 = 0.45;

#[derive(Default)]
pub struct TouchState {
    pub value: Vec2,
    pub origin: Vec2,
    pub active: bool,
    owner: Option<Owner>,
    scale: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Owner {
    kind: PointerKind,
    id: u64,
}

impl TouchState {
    pub fn release(&mut self) {
        self.value = Vec2::ZERO;
        self.active = false;
        self.owner = None;
    }
}

fn owner_of(event: &PointerEvent) -> Owner {
    Owner {
        kind: event.kind,
        id: event.id.0,
    }
}

fn design_pos(px: CoreVec2, scale: f32) -> Vec2 {
    let density = locals::effective_density_scale().max(1e-6);
    let scale = density * scale.max(1e-6);
    Vec2::new(px.x / scale, px.y / scale)
}

pub fn compose(handle: &TouchHandle, active: bool, s: f32, vp: [f32; 2], theme: &Theme) -> View {
    if !active {
        handle.borrow_mut().release();
        return Spacer();
    }
    let handle = handle.clone();
    handle.borrow_mut().scale = s;
    let zone = rect(vp, s, [0.0, 0.0, ZONE_X, 1.0], [0.0; 4])
        .on_pointer_down({
            let handle = handle.clone();
            move |e: PointerEvent| {
                let mut touch = handle.borrow_mut();
                if touch.owner.is_some() {
                    return;
                }
                touch.owner = Some(owner_of(&e));
                touch.active = true;
                touch.value = Vec2::ZERO;
                touch.origin = design_pos(e.window_position, touch.scale);
                e.consume();
            }
        })
        .on_pointer_move({
            let handle = handle.clone();
            move |e: PointerEvent| {
                let mut touch = handle.borrow_mut();
                if touch.owner != Some(owner_of(&e)) {
                    return;
                }
                let here = design_pos(e.window_position, touch.scale);
                let mut delta = here - touch.origin;
                if delta.length() > MAX_R {
                    touch.origin = here - delta.normalize_or_zero() * MAX_R;
                    delta = delta.normalize_or_zero() * MAX_R;
                }
                touch.value = delta / MAX_R;
                e.consume();
            }
        })
        .on_pointer_up(release_for(&handle))
        .on_pointer_cancel(release_for(&handle));
    ZStack(Modifier::new().fill_max_size()).child(vec![
        RBox(zone).child(Spacer()),
        ring(&handle, theme, s, vp),
    ])
}

fn release_for(handle: &TouchHandle) -> impl Fn(PointerEvent) + 'static {
    let handle = handle.clone();
    move |e: PointerEvent| {
        let mut touch = handle.borrow_mut();
        if touch.owner != Some(owner_of(&e)) {
            return;
        }
        touch.release();
    }
}

fn ring(handle: &TouchHandle, theme: &Theme, s: f32, vp: [f32; 2]) -> View {
    let touch = handle.borrow();
    if !touch.active {
        return Spacer();
    }
    let at = touch.origin.to_array();
    let knob = (touch.origin + touch.value * MAX_R).to_array();
    ZStack(Modifier::new().fill_max_size()).child(vec![
        disc(vp, s, at, MAX_R + 13.0, theme.touch_shadow),
        disc(vp, s, at, MAX_R + 3.0, theme.touch_bg),
        disc(vp, s, at, MAX_R + 3.0, theme.touch_ring),
        disc(vp, s, at, 4.0, theme.touch_center),
        disc(vp, s, knob, 16.0, theme.touch_knob_dark),
        disc(vp, s, knob, 13.0, theme.touch_knob),
    ])
}
