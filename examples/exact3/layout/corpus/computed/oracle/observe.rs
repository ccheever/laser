struct Fixture(Vec<Vec<Option<String>>>);
impl Fixture {
    fn computed(&self, _: &[&Node], _: &[&str]) -> Result<Vec<Vec<Vec<Option<String>>>>, String> {
        Ok(vec![self.0.clone()])
    }
}
pub fn lc_record() {
    record_controls();
    use crate::property::Size;
    for cross in [false, true] {
        for excess in [-4099, -1, 0, 1, 31, 32, 33, 126, 65535] {
            let d = threshold(excess, cross, Direction::Rtl);
            let mut v = [0; 2];
            for p in &d.children[0].properties {
                match p {
                    Property::Width(Size::Units(w)) => v[0] = *w,
                    Property::Height(Size::Units(h)) => v[1] = *h,
                    _ => unreachable!(),
                }
            }
            println!(
                "{}",
                serde_json::json!(["threshold", cross, excess, v[0], v[1]])
            );
        }
    }
    let mut document = Node::default();
    document.children.push(Node::default());
    let actual = engine_rows(&document);
    let mut input = vec![vec![Some("different".to_owned()); computed::names().len()]; 2];
    for (i, s) in input.iter_mut().enumerate() {
        s[5] = Some(actual[i][5].clone());
    }
    let label = "capture Ω";
    let errors = recorded(&mut Fixture(input.clone()), label, &document);
    let mut failures = errors.into_iter();
    for (i, values) in input.iter().enumerate() {
        for (j, (a, b)) in actual[i].iter().zip(computed::browser(values)).enumerate() {
            let result = if computed::agree(a, &b) {
                String::new()
            } else {
                failures.next().unwrap()
            };
            println!(
                "{}",
                serde_json::json!(["difference", label, i, j, a, b, result])
            );
        }
    }
    assert!(failures.next().is_none());
}
