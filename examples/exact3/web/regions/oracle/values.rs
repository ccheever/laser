// This test runs alongside the unmodified loader functions copied into
// the nested reference module in the scratch tree.
#[test]
fn web_regions_value_stream() {
    use serde_json::{json, Value};
    let mut seed=0xa50c_ecf7_0312_f478u64;
    let mut compared=0;
    for i in 0..1_000_000u32 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut s=String::from(["","<","-->", "</script>", "\u{2028}\u{2029}", "\n\r\t", "雪π", "\\\""][i as usize % 8]);
        s.push(char::from((seed>>56) as u8));
        if i%8191==0 {s=s.repeat(1024);}
        let number=f64::from_bits(seed);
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
        compared+=1;
    }
    std::fs::write(std::env::var_os("REGION_OUTPUT").unwrap(),compared.to_string()).unwrap();
}
