pub fn child(&self, parent: u64, site: u32, row: Option<String>, inc: u64) -> Self {
    let mut m = crate::wire::Rows::new();
    m.instance(44, self);
    m.instance(48, &Self::new(parent, site, row.into_iter().collect(), inc));
    m.encode(15);
    m.get_instance(48)
}
pub fn owner_key(&self) -> u64 {
    let mut m = crate::wire::Rows::new();
    m.instance(44, self);
    m.encode(12);
    m[54]
}
pub fn create_command(&self) -> Command {
    let mut m = crate::wire::Rows::new();
    m.instance(44, self);
    Command::from_text(&m.encode(13)).unwrap()
}
pub fn reload_compatible(&self, other: &Self) -> bool {
    self.reload_compatible_with_slots(other, &[], &[])
}
pub fn reload_compatible_with_slots(&self, other: &Self, left: &[&str], right: &[&str]) -> bool {
    let mut m = crate::wire::Rows::new();
    m.instance(44, self);
    m.instance(48, other);
    m.strings(52, left);
    m.strings(53, right);
    m.encode(14);
    m[54] != 0
}
