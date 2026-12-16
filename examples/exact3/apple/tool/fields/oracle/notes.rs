#[test]
fn capture_fields_notes() {
    let expected = vec![json!({"name":"quiet","texts":{},"url":"/","objects":[],"backs":0})];
    let row=json!({"name":"quiet","texts":{},"url":"/","objects":[],"checks":[],
        "accessibility":[],"expectedAccessibility":[],"turns":[],"refusal":"","presenterFailure":""});
    for key in ["name","texts","url","objects","accessibility","turns","checks","refusal","presenterFailure"] {
        let mut ui=row.clone();
        ui[key]=Value::Null;
        assert!(compare(&json!({"notes":[ui]}),&expected).is_err());
    }
}
