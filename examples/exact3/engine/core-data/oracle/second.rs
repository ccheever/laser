
// Run unchanged in both the original crate and the scratch overlay.
#[test]
fn cd_audit_second() {
    use exact_plan::{builder::PlanBuilder, TypeKind};
    use crate::host_facts as h;
    for (name, nested) in [("other", false), ("nested", true), ("samples", false)] {
        let mut b = PlanBuilder::new(0,0);
        let n = b.primitive(TypeKind::Number);
        let list = b.list(n);
        let child = if nested { b.record("Inner", &[("bad",list)]) } else { list };
        let root = b.record("Poll", &[("timestamp",n),(name,child)]);
        let mut p = b.plan().clone();
        for missing in [false,true] {
            if missing { p.types[list.0 as usize].elem = None; }
            let result = crate::polls::from_module(&p,7,root,r#"{"poll":{"default":100}}"#);
            println!("EDGE poll-{name}-{missing} {:?}",result.map(|v|v.value.to_bytes()));
        }
    }
    for (left,right) in [(1,3),(3,1),(2,3),(1,0),(0,2)] {
        let mut b=PlanBuilder::new(0,0);
        let s=b.primitive(TypeKind::String);
        let a=b.list_with_maximum(s,core::num::NonZeroU32::new(left));
        let z=b.list_with_maximum(s,core::num::NonZeroU32::new(right));
        let ty=b.record("Two",&[("interpreted",a),("interpreted",z)]);
        b.source("exactDelivery",&[],ty);
        b.resource("facts","exactDelivery",&[],ty,None);
        let p=b.plan();
        let mut facts=h::HostFacts::default();
        facts.delivery.interpreted=vec!["a".into(),"b".into()];
        println!("EDGE maxima-{left}-{right} {:?}",h::project(p,&p.resources[0],&facts).map(|v|v.to_bytes()));
    }
    let mut b=PlanBuilder::new(0,0);
    let s=b.primitive(TypeKind::String);
    let ty=b.record("Choices",&[("hasFocus",s)]);
    b.source("exactPage",&[],ty);
    b.resource("page","exactPage",&[],ty,None);
    let mut p=b.plan().clone();
    p.types[ty.0 as usize].kind=TypeKind::String;
    let old=exact_plan::page::Page::default();
    let mut next=old;
    next.has_focus = !old.has_focus;
    for (i,change) in [None,Some((old,old)),Some((old,next))].into_iter().enumerate() {
        println!("EDGE window-{i} {}",h::reads_window(&p,&p.resources[0],change));
    }
    println!("EDGE window-project {:?}",h::project_page(&p,&p.resources[0],&h::HostFacts::default()));
}
