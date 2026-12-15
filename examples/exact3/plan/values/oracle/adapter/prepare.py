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
    # and the public pattern macro. Every production impl is replaced.
    (src/'tx.rs').write_text(Path(__file__).with_name('transport.rs').read_text().replace('use exact_plan::','use crate::'))
    path.write_text(
        original[:original.index('/// The derived text')].replace('FieldsRange, ', '').replace('TypeKind, ', '')
        +'#[path="tx.rs"] pub(crate) mod tx;\n'
        +Path(__file__).with_name('variants.rs').read_text()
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
    assert_eq!(p.field_index(t,"missing"),None);
    let mut invalid=t;
    invalid.0=u32::MAX;
    use std::panic::{catch_unwind,AssertUnwindSafe};
    assert!(catch_unwind(AssertUnwindSafe(|| p.field_index(invalid,"x"))).is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| bad.typed(p,invalid))).is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| bad.conforms(p,invalid))).is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| mismatch(p,&bad,invalid))).is_err());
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
    s=Path(__file__).with_name("shared.rs").read_text()+"\n"+shared.read_text()[shared.read_text().index('#[cfg(test)]'):]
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
    assert!(!Items::ptr_eq(&x,&y));
    assert_eq!(Items::strong_count(&x),1);
    let z=x.clone();
    assert_eq!(Items::strong_count(&x),2);
    assert_eq!(x.addr(),z.addr());
    drop(z);
    assert_eq!(Items::strong_count(&x),1);
    let mut source=vec![Value::Number(2.),Value::Unit,Value::NONE];
    let drain=Items::from(source.drain(1..));
    assert_eq!(drain.as_slice(),&[Value::Unit,Value::NONE]);
    assert_eq!(Items::from(&drain[..]),drain);
    assert_eq!(Items::default().len(),0);
    let a=Str::from("abc");
    let b=Str::from("abd");
    assert!(a<b);
    assert_eq!(a,*"abc");
    assert_eq!(a.as_ref(),"abc");
    assert_eq!(format!("{a}"),"abc");
    let shared=a.clone();
    std::thread::spawn(move||{
        assert_eq!(Str::strong_count(&shared),2);
        assert_eq!(shared.as_str(),"abc");
        assert_eq!(Str::strong_count(&shared.clone()),3);
    }).join().unwrap();
    assert_eq!(Str::strong_count(&a),1);
    assert!(Str::ptr_eq(&Str::default(),&Str::from("")));
    assert_eq!(Str::strong_count(&Str::default()),usize::MAX);
    let mut map=std::collections::HashMap::new();
    map.insert(a,1);
    assert_eq!(map.get("abc"),Some(&1));
    let long=Value::str("a shared string");
    let held=long.to_shared_str().unwrap();
    assert_eq!(long.str_identity(),Some(held.addr() as u64));
    assert_eq!(long.str_strong_count(),Some(2));
    assert_eq!(Value::default(),Value::Unit);
    assert_eq!(Value::Bool(false).as_bool(),Some(false));
    assert_eq!(Value::Unit.as_bool(),None);
    assert_eq!(Value::Unit.as_number(),None);
    assert_eq!(Value::Unit.to_shared_str(),None);
    assert_eq!(Value::Number(-0.).as_number().unwrap().to_bits(),(-0f64).to_bits());
    let v=Value::some(Value::list(vec![long]));
    assert_eq!(Value::from_bytes(&v.to_bytes()).unwrap(),v);
    assert_eq!(format!("{x:?}"),"[Unit]");
    assert_eq!(format!("{:?}",Str::from("abc")),r#""abc""#);
    assert!(format!("{:?}",Page::default()).starts_with("Page { hidden: false,"));
}
""")
