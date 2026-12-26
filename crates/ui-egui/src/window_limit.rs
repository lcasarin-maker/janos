//! Keep each window within the largest texture the GPU can draw (#3326). A size saved before a GPU
//! change, or a very wide desktop, can ask for more pixels than that.

use egui::{Context, Id, Vec2, ViewportCommand};

/// Call once a frame from inside a window: the main one and each activity window.
pub(crate) fn keep_within_gpu(ctx: &Context) {
    let side_id = Id::unique("gpu-max-texture-side");
    // eframe reports the limit with a window's first input only, so it is kept.
    let first = ctx.input(|i| i.raw.max_texture_side);
    if let Some(side) = first {
        ctx.data_mut(|d| d.insert_temp(side_id, side));
    }
    let Some(side) = ctx.data(|d| d.get_temp::<usize>(side_id)) else { return };
    let limit = side as f32 / ctx.pixels_per_point();
    let size = ctx.viewport_rect().size();
    let now = (limit, (size.x > limit || size.y > limit).then_some(size));
    let id = Id::unique(("gpu-window-limit", ctx.viewport_id()));
    // A window opened again starts over: it hasn't been told its limit.
    let before = ctx.data(|d| d.get_temp::<(f32, Option<Vec2>)>(id)).filter(|_| first.is_none());
    // Ask only when something changed: a viewport command asks for another frame.
    if before == Some(now) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(id, now));
    if before.is_none_or(|(last, _)| last != limit) {
        ctx.send_viewport_cmd(ViewportCommand::MaxInnerSize(Vec2::splat(limit)));
    }
    if let Some(size) = now.1 {
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(size.min(Vec2::splat(limit))));
    }
}
