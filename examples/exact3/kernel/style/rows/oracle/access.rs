#[doc(hidden)]
pub fn ks_rows_abs(s: &str) -> Option<Dimension> {
    absolute_length(s)
}
#[doc(hidden)]
pub fn ks_rows_newline(v: StyleValue<'_>) -> Result<LineHeight, StyleValueError> {
    v.line_height(StyleId::LineHeight)
}
#[doc(hidden)]
pub fn ks_rows_optional(s: &str) -> Result<Option<i32>, StyleValueError> {
    StyleValue::Text(s.into()).auto_i32(StyleId::ZIndex)
}
#[doc(hidden)]
pub fn ks_rows_int(v: StyleValue<'_>, lo: f64, hi: f64) -> Result<i64, StyleValueError> {
    v.int(StyleId::ZIndex, lo, hi)
}
#[doc(hidden)]
pub fn ks_rows_admits(id: StyleId) -> bool {
    IntrinsicSize::admitted(id)
}
#[doc(hidden)]
pub fn ks_rows_check(v: RowValue<'_>) -> bool {
    v.is_finite()
}
#[doc(hidden)]
pub fn ks_rows_pair_info(s:&str)->(Option<usize>,Option<ColorValue>){
    (top_level_comma(s), ColorValue::parse_pair(s))
}
#[doc(hidden)]
pub fn ks_rows_keyword_info(v:StyleValue<'_>,id:StyleId,k:&str)->Result<Option<ColorValue>,StyleValueError>{
    v.keyword_color(id,k)
}
#[doc(hidden)]
pub fn ks_rows_string(v:StyleValue<'_>)->Result<String,StyleValueError>{
    v.css_text(StyleId::Width).map(|s|s.into_owned())
}
#[doc(hidden)]
pub fn ks_rows_float_info(id:StyleId,v:StyleValue<'_>)->Result<f32,StyleValueError>{
    v.f32(id)
}
#[doc(hidden)]
pub fn ks_rows_vector(id:StyleId,v:StyleValue<'_>)->Result<Vec2,StyleValueError>{
    v.vec2(id)
}
#[doc(hidden)]
pub fn ks_rows_length_info(id:StyleId,v:StyleValue<'_>,auto:bool)->Result<Dimension,StyleValueError>{
    v.dimension(id,auto)
}
