// Compile adapter for the frozen actual key.rs and scan_range function.
// No Snapback source is edited. All reached Int/String/Id paths are unmodified.
#![allow(dead_code)]
mod value {
    #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
    pub enum Value { Null, Bool(bool), Int(i64), String(String), Id(String), Bytes(Vec<u8>) }
    impl Value { pub fn total_cmp(&self, other: &Self) -> std::cmp::Ordering { self.cmp(other) } }
    pub fn canonical_json(_: &Value) -> String { panic!("non-scalar branch is outside fixture input type") }
}
#[path = "upstream_key.rs"]
mod key;
use value::Value;
#[derive(Clone, Copy)]
pub enum Dir { Asc, Desc }
#[derive(Default)]
pub struct Bounds {
    after: Option<Vec<Value>>, before: Option<Vec<Value>>, gt: Option<Value>, gte: Option<Value>,
    lt: Option<Value>, lte: Option<Value>, word: Option<String>,
}
include!("upstream_scan_range.rs");
fn main() {
    let cases = [(i64::MIN,i64::MIN,i64::MIN),(i64::MIN,i64::MAX,i64::MIN),
        (i64::MIN,i64::MAX,i64::MAX),(i64::MAX,i64::MIN,0),(-1,1,-1),(-1,1,0),(-1,1,1),
        (255,257,256),(255,257,257),(i64::MAX-1,i64::MAX,i64::MAX-1),(-257,-255,-256),(0,0,0)];
    let prefixes = [vec![], vec![Value::String("conversation:a".into())],
        vec![Value::String("room\0x".into()),Value::Int(-1)]];
    let suffixes = [vec![], vec![0,255,4], key::encode(&[Value::Id("message:1".into())])];
    for prefix in &prefixes { for (low,high,number) in cases { for suffix in &suffixes {
        let raw_prefix = key::encode(prefix);
        let bounds = Bounds { gte: Some(Value::Int(low)), lt: Some(Value::Int(high)), ..Bounds::default() };
        let interval = scan_range(prefix, &bounds, Dir::Asc);
        let mut values = prefix.clone(); values.push(Value::Int(number));
        let mut stored = key::encode(&values); stored.extend_from_slice(suffix);
        let contains = interval.as_ref().is_some_and(|(lo,hi)| &stored >= lo && &stored < hi);
        let interval = match interval {
            Some((mut lo,mut hi)) => {
                assert_eq!(lo[raw_prefix.len()],4); assert_eq!(hi[raw_prefix.len()],4);
                lo[raw_prefix.len()]=2; hi[raw_prefix.len()]=2;
                format!("[{:?},{:?}]",lo,hi)
            },
            None => "null".into(),
        };
        println!("{{\"prefix\":{:?},\"low\":{},\"high\":{},\"number\":{},\"suffix\":{:?},\"interval\":{},\"contains\":{}}}",raw_prefix,low,high,number,suffix,interval,contains);
    }}}
}
