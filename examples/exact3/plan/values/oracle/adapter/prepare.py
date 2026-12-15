"""Build a private workspace with the pinned manifests, lockfile and tests."""
from pathlib import Path
import shutil

def prepare(rust, dest):
    dest.mkdir(exist_ok=True)
    for f in rust.iterdir():
        if f.name not in ['plan','.git','target'] and not (dest/f.name).is_symlink():
            (dest/f.name).symlink_to(f)
    shutil.copytree(rust/'plan',dest/'plan',dirs_exist_ok=True)
    page=dest/'plan/src/page.rs'
    page.write_text(page.read_text().split('impl Default for Page')[0].replace('derive(Debug, Clone', 'derive(Clone')+Path(__file__).with_name('page.rs').read_text())
    (dest/'plan/tests/values_bridge.rs').write_text("""
use exact_plan::{page::Page, Value};
#[test]
fn page_bridge() {
    for w in 0..65536 {
        let bits = w | (w << 16);
        let p = Page::from_bits(bits);
        assert_eq!(p.bits(), if w & 16384 == 0 { bits & !32768 } else { bits });
        assert_eq!(p.field("onLine"),Some(Value::Bool(w&2==0)));
        assert_eq!(p.field("restores"),Some(Value::Number(w as f64)));
        assert_eq!(p.field("name"),None);
        assert_eq!(p.in_background(), p.background.unwrap_or(p.hidden));
    }
}
""")
    src = page.parent
    path = src/'value.rs'
    original = path.read_text()
    def between(a,b):
        return original[original.index(a):original.index(b)]
    # Preserve inline test modules byte for byte. Retain the ABI types,
    # constructors and borrowed projections for Rust clients.
    (src/'tx.rs').write_text(Path(__file__).with_name('transport.rs').read_text().replace('use exact_plan::','use crate::'))
    path.write_text(
        original[:original.index('/// The derived text')].replace('FieldsRange, ', '').replace('TypeKind, ', '')
        +'#[path="tx.rs"] mod tx;\n'
        +between('impl From<&str> for Value','    /// Check a value against').replace(
            'text_hash(s.as_str()) | 1', 'k::plan_values_inline_abi(s.as_str().as_bytes(), &mut [0;14]).unwrap()')+'}\n'
        +Path(__file__).with_name('value.rs').read_text()
        +between('#[cfg(test)]\nmod debug_tests', '/// Format a finite number')
        +original[original.index('#[test]\nfn a_value_is_sixteen_bytes'):])
    (src/'mismatch.rs').write_text("""
/// First refusal path.
pub fn mismatch(p:&crate::Plan,v:&crate::Value,ty:crate::TypesId)->alloc::string::String {
    crate::value::mismatch(p,v,ty)
}
""")
    with (dest/'plan/tests/values_bridge.rs').open('a') as f:
        f.write("""
#[test]
fn shape_bridge() {
    use exact_plan::{builder::PlanBuilder,TypeKind,mismatch,value};
    let mut b=PlanBuilder::new(1,1);
    let x=b.primitive(TypeKind::Number);
    let t=b.record("Row",&[("x",x)]);
    let p=b.plan();
    let bad=Value::record(vec![Value::Bool(true)]);
    assert_eq!(p.field_index(t,"x"),Some(0));
    assert_eq!(mismatch(p,&bad,t),"Row.x: a Number was declared, and true answered");
    assert!(Value::Number(f64::NAN).typed(p,x));
    assert!(!Value::Number(f64::NAN).conforms(p,x));
    let mut json=String::new();
    value::untyped_json(&bad,&mut json);
    value::quote_json("é",&mut json);
    value::push_json_number(-0.,&mut json);
    assert_eq!(json,r#"[true]"é"0"#);
}
""")

    shared=src/'shared.rs'
    s=shared.read_text()
    s=s.replace('self.as_slice() == other.as_slice()', 'Value::List(self.clone()) == Value::List(other.clone())')
    s=s.replace('fmt::Debug::fmt(self.as_slice(), f)', 'crate::value::shared_debug(&Value::List(self.clone()),false,f)')
    for name in ['self.as_str()', 'self.0.as_str()']:
        s=s.replace(f'fmt::Debug::fmt({name}, f)', f'crate::value::shared_debug(&Value::str({name}),true,f)')
    a=s.index('        if b.len() > Self::CAP')
    b=s.index('        Some(InlineStr {',a)
    s=s[:a]+"""        let mut bytes = [0u8; Self::CAP];
        if plan_values_k::plan_values_inline_abi(b, &mut bytes).unwrap()==0 {return None;}
"""+s[b:]
    shared.write_text(s)
    for marker in ['debug_tests', 'decode_tests', 'text_tests']:
        start=original.index('#[cfg(test)]\nmod '+marker)
        end=original.index('\n}',start)+2
        assert original[start:end] in path.read_text()
    assert original[original.index('#[test]\nfn a_value_is_sixteen_bytes'):] in path.read_text()
    assert s.split('#[cfg(test)]',1)[1] == (rust/'plan/src/shared.rs').read_text().split('#[cfg(test)]',1)[1]
    with (dest/'plan/tests/values_bridge.rs').open('a') as f:
        f.write("""
#[test]
fn shared_bridge(){
    use exact_plan::{Items,Str};
    let x=Items::from([Value::Unit]);
    let y=Items::from([Value::Unit]);
    assert_eq!(x,y);
    assert_eq!(format!("{x:?}"),"[Unit]");
    assert_eq!(format!("{:?}",Str::from("abc")),r#""abc""#);
    assert!(format!("{:?}",Page::default()).starts_with("Page { hidden: false,"));
}
""")
