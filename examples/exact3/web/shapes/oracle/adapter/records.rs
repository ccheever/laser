// K owns the compact record. Only the unmodified white-box Rust test
// indexes it as Value. That view is never used to publish the page.
#[derive(Clone)]
struct ShapeRecord {
    raw: String,
    #[cfg(test)]
    inspection: std::sync::OnceLock<Value>,
}

#[cfg(test)]
impl std::ops::Index<usize> for ShapeRecord {
    type Output = Value;
    fn index(&self, index: usize) -> &Value {
        &self.inspection.get_or_init(|| serde_json::from_str(&self.raw).unwrap())[index]
    }
}

fn literal(plan: &Plan, code: exact_plan::Code) -> Option<String> {
    if !exact_plan::bytecode::is_literal(plan, plan.code(code)) {
        return None;
    }
    let raw = crate::expr::expr(&Plan::new(plan), code).ok()?;
    let value = crate::shapes_bridge::emit(67, &[], &[&raw]);
    match value.as_bytes()[0] {
        b'X' => None,
        b'S' | b'V' => Some(value),
        _ => unreachable!(),
    }
}

fn column(plan: &Plan, census: &Census, nodes: [usize; 3], action: exact_plan::ActionsId,
          first: u32, count: u32) -> Option<Column> {
    let mut properties = Vec::new();
    let mut values = Vec::new();
    let mut test_id = String::new();
