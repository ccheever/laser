// Only in the scratch reference build. Construct real retained properties
// directly from typed columns without parsing an application per input.
pub fn ce_input(mut rows: Vec<(u16, Value)>) -> super::Properties {
    rows.sort_unstable_by_key(|r| r.0);
    let mut fields = super::properties::Retained::default();
    fields
        .replace(2, Some(Rc::new(Carried(Rc::new(Rows(rows))))))
        .unwrap();
    super::properties::ce_input(fields)
}
pub fn ce_string(s: &str) -> Value {
    Value::Str(Text(super::Pool::default().put(String::from(s)).unwrap()))
}
