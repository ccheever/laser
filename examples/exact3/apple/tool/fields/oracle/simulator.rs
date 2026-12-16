// This module is appended inside the scratch copy of fixtures.rs.
#[test]
fn capture_fields() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let mut ops = schema::operations();
    let trace = Rc::new(RefCell::new(Vec::new()));
    for (i, op) in ops.iter_mut().enumerate() {
        let inner = std::mem::replace(&mut op.apply, Box::new(|_| unreachable!()));
        let log = trace.clone();
        op.apply = Box::new(move |t| { log.borrow_mut().push(i); inner(t); });
    }
    let mut records = Vec::new();
    for (index,op) in ops.iter().enumerate() {
        trace.borrow_mut().clear();
        let _ = schema::case(&ops, &[index]);
        let applied = trace.borrow().clone();
        assert_eq!(applied.last(),Some(&index));
        records.push(json!([op.field,op.action,applied]));
    }
    println!("VECTOR {}",json!(["operations",records]));
    let cases=schema::simulator_cases();
    let sample:Vec<_>=cases.iter().map(|c|json!([c["name"],c["personScroll"]])).collect();
    println!("VECTOR {}",json!(["sample",sample]));
    let products=products::comparison_programs();
    for case in &products {
        let revisions=case["revisions"].as_array();
        let last=revisions.and_then(|v|v.last()).unwrap_or(&Value::Null);
        let counts=["nodes","texts","fonts","labels","roles"].map(|key|last[key].as_array().map(Vec::len));
        println!("VECTOR {}",json!(["product",case["name"],case["timing"],counts]));
    }
    for case in fields::programs() {
        println!("VECTOR {}",json!(["states",case]));
    }
    let names=super::notes::case_names();
    let table:toml::Value=toml::from_str(include_str!("../../../../apps/notes/slice.toml")).unwrap();
    let all:Vec<_>=table["step"].as_array().unwrap().iter().map(|v|v["name"].as_str().unwrap()).collect();
    println!("VECTOR {}",json!(["names",all,names]));
}
