use super::*;
use std::fmt::Write;
#[test]
fn harvest(){
    let mut v=String::new();
    let mut s=Session::new(1,0);
    for i in 0..4 {
        let healthy=s.shared().healthy().is_ok();
        let refusal=absent(&mut s);
        assert_eq!(refusal,1);
        writeln!(v,"pub fn test_wp_absent{i}() -> bool:\n\treturn wp_next(cmd: 3, ok: {healthy})==8").unwrap();
    }
    std::fs::write(std::env::var("VECTORS").unwrap(),v).unwrap();
}
