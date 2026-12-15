fn wire(&self) -> String {
    crate::wire::Rows::instance_json(self)
}
pub fn child(&self, parent: u64, site: u32, row: Option<String>, inc: u64) -> Self {
    let suffix = Self::new(parent, site, row.into_iter().collect(), inc);
    crate::wire::Rows::instance_from_json(&crate::engine::run(
        &format!("{} {}", self.wire(), suffix.wire()),
        15,
        0,
        0,
    ))
}
pub fn owner_key(&self) -> u64 {
    crate::engine::run(&self.wire(), 12, 0, 0).parse().unwrap()
}
pub fn create_command(&self) -> Command {
    Command::from_text(&crate::engine::run(&self.wire(), 13, 0, 0)).unwrap()
}
pub fn reload_compatible(&self, other: &Self) -> bool {
    self.reload_compatible_with_slots(other, &[], &[])
}
pub fn reload_compatible_with_slots(&self, other: &Self, left: &[&str], right: &[&str]) -> bool {
    let data = format!(
        "{} {} {} {}",
        self.wire(),
        other.wire(),
        crate::wire::Rows::slots_json(left),
        crate::wire::Rows::slots_json(right)
    );
    crate::engine::run(&data, 14, 0, 0) == "1"
}
