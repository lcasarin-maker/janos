//! Keep each window within the largest texture the GPU can draw (#3326). A size saved before a GPU
//! change, or a very wide desktop, can ask for more pixels than that.

use egui::{Context, Id, Vec2, ViewportCommand};

/// What a window was last told. `max` and `min` are in whole points at the window's own scale,
/// without the zoom: that is what winit keeps.
#[derive(Clone, Copy, PartialEq)]
struct Told {
    native: f32,
    zoom: f32,
    max: f32,
    min: Vec2,
    min_sent_frame: Option<u64>,
    /// The smallest size the window was built with.
    built_min: Vec2,
    /// The size, in egui points, last found over the limit.
    over: Option<Vec2>,
}

/// Call once a pass from inside a window: the main one and each activity window, with the smallest
/// size it was built with.
pub(crate) fn keep_within_gpu(ctx: &Context, smallest: impl Into<Vec2>) {
    // All windows are drawn by one GPU, so they share its limit.
    let side_id = Id::unique("gpu-max-texture-side");
    // eframe reports the limit with a window's first input only, so it is kept.
    let first = ctx.input(|i| i.raw.max_texture_side);
    if let Some(side) = first {
        ctx.data_mut(|d| d.insert_temp(side_id, side));
    }
    let Some(side) = ctx.data(|d| d.get_temp::<usize>(side_id)) else { return };
    let side = side as f32;
    let (ppp, zoom) = (ctx.pixels_per_point(), ctx.zoom_factor());
    let native = ctx.input(|i| i.viewport().native_pixels_per_point).unwrap_or(1.0);
    // winit rounds a size to whole points at the window's scale (on Wayland, to the nearest one),
    // so the largest to ask for is the last whole one that fits.
    let max = (side / native).floor();
    // Not `ctx.viewport_rect()`, which is rounded to 1/32 point; and compared in whole pixels.
    let size = ctx.input(|i| i.viewport_rect()).size();
    let over = ((size * ppp).max_elem().round() > side).then_some(size);

    let id = Id::unique(("gpu-window-limit", ctx.viewport_id()));
    // A window opened again starts over: it hasn't been told its limit.
    let before = ctx.data(|d| d.get_temp::<Told>(id)).filter(|_| first.is_none());
    // A window is built with its smallest size scaled by the zoom of that moment.
    let built_min = before.map_or_else(|| smallest.into() * zoom, |b| b.built_min);
    // A GPU that can't draw the smallest size wins: nothing shows past its limit, and Wayland
    // rejects a largest size under the smallest one.
    let mut now = Told { native, zoom, max, min: built_min.min(Vec2::splat(max)), min_sent_frame: before.and_then(|b| b.min_sent_frame), built_min, over };
    // Ask only when something changed: a viewport command asks for another frame.
    if before == Some(now) {
        return;
    }
    let frame = ctx.cumulative_frame_nr();
    // winit applies even a discarded pass's commands at the frame's final zoom.
    let had = before.map_or(built_min, |b| if b.min_sent_frame == Some(frame) && b.zoom != zoom { (b.min / b.zoom) * zoom } else { b.min });
    let min = (now.min != had).then(|| ViewportCommand::MinInnerSize(now.min / zoom));
    if min.is_some() {
        now.min_sent_frame = Some(frame);
    }
    ctx.data_mut(|d| d.insert_temp(id, now));
    let limit = before.is_none_or(|b| (b.native, b.zoom, b.max) != (native, zoom, max)).then(|| ViewportCommand::MaxInnerSize(Vec2::splat(max / zoom)));
    // Lower the smallest before the largest and raise it after, so they never cross.
    let lowering = now.min.x < had.x || now.min.y < had.y;
    for command in (if lowering { [min, limit] } else { [limit, min] }).into_iter().flatten() {
        ctx.send_viewport_cmd(command);
    }
    if let Some(size) = over {
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(size.min(Vec2::splat(max / zoom))));
    }
}
