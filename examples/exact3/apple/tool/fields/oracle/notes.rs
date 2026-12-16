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

#[test]
fn capture_fields_engine() {
    let (steps,plan)=prepare().unwrap();
    let records=oracle(&steps,&plan);
    assert_eq!(steps.len(),records.len());
    for (i,(step,record)) in steps.iter().zip(&records).enumerate() {
        let mut row=record.clone();
        let turns:Vec<_>=(0..record["backs"].as_u64().unwrap()).map(|_| json!({"cause":{"Event":"Back"}})).collect();
        row["turns"]=json!(turns);
        row["checks"]=json!([]);
        row["refusal"]=if record["refused"]==true {json!("refused")} else {json!("")};
        row["presenterFailure"]=json!("");
        row["accessibility"]=json!([]);
        row["expectedAccessibility"]=json!([]);
        for fault in 0..3 {
            let mut ui=row.clone();
            if fault==1 {ui["url"]=json!("bad");}
            if fault==2 {ui["turns"]=if turns.is_empty() {json!([{"cause":{"Event":"Back"}}])} else {json!([])};}
            let observed=json!({"notes":[ui]});
            let expected=std::slice::from_ref(record);
            let ok=compare_mode(&observed,expected,true).is_ok();
            assert_eq!(ok,fault==0);
            println!("VECTOR {}",json!(["notes",observed,expected,ok,step,i]));
        }
    }
}
