// This test runs alongside the unmodified loader functions copied into
// the nested reference module in the scratch tree.
#[test]
fn web_regions_value_stream() {
    use serde_json::{json, Value};
    let max=(u32::MAX as usize).min(isize::MAX as usize);
    assert_eq!(next_region_capacity(max/2+1),Some(max));
    assert_eq!(next_region_capacity(max),None);
    // Check every combination with sentinels in authored fields.
    let long="x".repeat(65534)+"雪-->\u{2029}\x01\x02\x03\x04\"~K~\"";
    for flags in 0..256u32 {
        let has=|n:u32|flags&n!=0;
        let press=has(64).then(||PressRows{manifest:"\x01\"~K~\"".to_owned(),
            aliases:has(2),single:has(4),sources:Default::default()});
        let hints=if has(128) {"\x02"} else {""};
        let actual=loader(&long,"manifest",hints,press.as_ref(),has(1),has(8),has(32),has(16),"\x03");
        let expected=stock::loader(&long,"manifest",hints,press.as_ref(),has(1),has(8),has(32),has(16),"\x03");
        assert_eq!(actual,expected,"paged boot {flags}");
        let custom=format!("{long}/*aliases{{*/Y/*}}else{{*/N/*}}aliases*/");
        assert_eq!(loader_template(&custom,has(1),has(2),has(4),has(8),has(16)),
                   stock::loader_template(&custom,has(1),has(2),has(4),has(8),has(16)));
    }
    let mut seed=0xa50c_ecf7_0312_f478u64;
    let mut compared=0;
    for i in 0..1_000_000u32 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut s=String::from(["","<","-->", "</script>", "\u{2028}\u{2029}", "\n\r\t", "雪π", "\\\""][i as usize % 8]);
        s.push(char::from((seed>>56) as u8));
        if i%8191==0 {s=s.repeat(1024);}
        if i%4096==0 {s.clear();}
        let number=f64::from_bits(seed);
        {
            use exact_plan::Value as PlanValue;
            let value=PlanValue::list(vec![
                PlanValue::Number(number),PlanValue::from(s.as_str()),
                PlanValue::record(vec![PlanValue::Unit,PlanValue::Option(None),
                    PlanValue::Option(Some(PlanValue::Bool(i%2==0).into()))]),
            ]);
            let mut expected=String::new();
            exact_data_seam::encoding::value_json(&value,&mut expected);
            assert_eq!(super::region_settled(&value).unwrap(),expected,"stack {i}");
        }
        let mut node=match (seed>>33)%8 {
            0=>Value::Null,1=>json!(true),2=>json!(false),3=>json!(s),
            4=>json!(seed),5=>json!(seed as i64),6 if number.is_finite()=>json!(number),
            _=>json!({ "empty":[], "nested":{} }),
        };
        let depth=if i%16381==0 {160} else {(seed>>61) as usize};
        for j in 0..depth {
            node=if j%2==0 {Value::Array(vec![node])} else {
                Value::Object([(s.clone(),node)].into_iter().collect())
            };
        }
        let rows=[[node,json!(s),json!(i)]];
        assert_eq!(quote_rows(&rows),stock::quote_rows(&rows), "input {i} {rows:?}");
        assert_eq!(continuation_declaration(&s),stock::continuation_declaration(&s), "input {i} {s:?}");
        let bit=|mask:u32|i&mask!=0;
        let press=bit(64).then(||PressRows{
            aliases:bit(2),single:bit(4),manifest:format!("/*region.source*/{s}"),
            sources:Default::default(),
        });
        let manifest=format!("/*region.kernel*/{i}{s}");
        let hints=if bit(128) {s.as_str()} else {""};
        let capture=if bit(256) {"/*region.hints*/"} else {s.as_str()};
        let result=loader(&s,&manifest,hints,press.as_ref(),bit(1),bit(8),bit(32),bit(16),capture);
        let expected=stock::loader(&s,&manifest,hints,press.as_ref(),bit(1),bit(8),bit(32),bit(16),capture);
        assert_eq!(result,expected,"boot {i} {s:?}");
        compared+=1;
    }
    std::fs::write(std::env::var_os("REGION_OUTPUT").unwrap(),compared.to_string()).unwrap();
}
