// The unedited certify module has signatures mentioning Apple handles.
// No CtFont can exist in this build. Only the raw-table entry points run.
pub type CGGlyph = u16;
pub enum CtFont {}
pub enum Table {}
pub struct Point { pub x: f64 }
pub struct Rect { pub origin: Point }
impl Table {
    pub fn bytes(&self) -> &[u8] { match *self {} }
}
impl CtFont {
    pub fn has_table(&self, _: [u8; 4]) -> bool { match *self {} }
    pub fn table(&self, _: [u8; 4]) -> Option<Table> { match *self {} }
    pub fn bounding_rects(&self, _: &[u16]) -> Vec<Rect> { match *self {} }
}
