fn pen_update(&self, op: Op, second: bool, v: f64, name: &str) {
    let mut g = self.g();
    let mut args = [0.; 2];
    let cmd = ffi::canvas_pen_set(
        &mut g.state.pen,
        op as u32,
        second,
        v,
        name.as_bytes(),
        &mut args,
    )
    .unwrap();
    if cmd != 0 {
        g.op(
            Op::from_code(cmd & 65535).unwrap(),
            &args[..(cmd >> 16) as usize],
        );
    }
}
fn pen_name(&self, op: Op, index: u32) -> String {
    let mut name = [0; 32];
    let n = ffi::canvas_pen_name(op as u32, index, &mut name).unwrap() as usize;
    String::from_utf8(name[..n].to_vec()).unwrap()
}
/// Update the dash pattern.
pub fn set_line_dash(&self, segments: &[f64]) -> Result<(), DomException> {
    let mut list = vec![0.; 2 * segments.len()];
    let n = ffi::canvas_pen_dash(segments, &mut list).unwrap();
    if n != 0 {
        list.truncate((n - 1) as usize);
        let mut g = self.g();
        g.op(Op::LineDash, &list);
        g.state.dash = list;
    }
    Ok(())
}
/// Read the dash pattern.
pub fn get_line_dash(&self) -> Vec<f64> {
    self.g().state.dash.clone()
}
/// Update line width.
pub fn set_line_width(&self, v: f64) {
    self.pen_update(Op::LineWidth, false, v, "")
}
/// Current line width.
pub fn line_width(&self) -> f64 {
    self.g().state.pen.width
}
/// Update line cap.
pub fn set_line_cap(&self, v: &str) {
    self.pen_update(Op::LineCap, false, 0., v)
}
/// Current line cap.
pub fn line_cap(&self) -> String {
    self.pen_name(Op::LineCap, self.g().state.pen.cap)
}
/// Update line join.
pub fn set_line_join(&self, v: &str) {
    self.pen_update(Op::LineJoin, false, 0., v)
}
/// Current line join.
pub fn line_join(&self) -> String {
    self.pen_name(Op::LineJoin, self.g().state.pen.join)
}
/// Update miter limit.
pub fn set_miter_limit(&self, v: f64) {
    self.pen_update(Op::MiterLimit, false, v, "")
}
/// Current miter limit.
pub fn miter_limit(&self) -> f64 {
    self.g().state.pen.miter
}
/// Update line dash offset.
pub fn set_line_dash_offset(&self, v: f64) {
    self.pen_update(Op::LineDashOffset, false, v, "")
}
/// Current line dash offset.
pub fn line_dash_offset(&self) -> f64 {
    self.g().state.pen.dash_offset
}
/// Update global alpha.
pub fn set_global_alpha(&self, v: f64) {
    self.pen_update(Op::GlobalAlpha, false, v, "")
}
/// Current global alpha.
pub fn global_alpha(&self) -> f64 {
    self.g().state.pen.alpha
}
/// Update global composite operation.
pub fn set_global_composite_operation(&self, v: &str) -> Result<(), DomException> {
    self.pen_update(Op::Composite, false, 0., v);
    Ok(())
}
/// Current global composite operation.
pub fn global_composite_operation(&self) -> String {
    self.pen_name(Op::Composite, self.g().state.pen.composite)
}
/// Update shadow blur.
pub fn set_shadow_blur(&self, v: f64) {
    self.pen_update(Op::ShadowBlur, false, v, "")
}
/// Current shadow blur.
pub fn shadow_blur(&self) -> f64 {
    self.g().state.pen.blur
}
/// Update shadow offset x.
pub fn set_shadow_offset_x(&self, v: f64) {
    self.pen_update(Op::ShadowOffset, false, v, "")
}
/// Current shadow offset x.
pub fn shadow_offset_x(&self) -> f64 {
    self.g().state.pen.x
}
/// Update shadow offset y.
pub fn set_shadow_offset_y(&self, v: f64) {
    self.pen_update(Op::ShadowOffset, true, v, "")
}
/// Current shadow offset y.
pub fn shadow_offset_y(&self) -> f64 {
    self.g().state.pen.y
}
/// Update image smoothing enabled.
pub fn set_image_smoothing_enabled(&self, v: bool) {
    self.pen_update(Op::ImageSmoothing, false, v as u8 as f64, "")
}
/// Current image smoothing enabled.
pub fn image_smoothing_enabled(&self) -> bool {
    self.g().state.pen.smooth != 0
}
/// Update image smoothing quality.
pub fn set_image_smoothing_quality(&self, v: &str) {
    self.pen_update(Op::ImageSmoothing, true, 0., v)
}
/// Current image smoothing quality.
pub fn image_smoothing_quality(&self) -> String {
    self.pen_name(Op::ImageSmoothing, self.g().state.pen.quality)
}
