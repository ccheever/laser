use contract_syntax::{parse, resolve_clock_timelines, Expr, Node};
fn main() {
    for src in include!("inputs.rs") {
        let mut f=parse(src).unwrap();
        let err=resolve_clock_timelines(&mut f).err();
        let name=&f.timelines[0].name;
        for raw in src.lines().filter_map(|line|line.split("animation-timeline=").nth(1)) {
            let quoted=raw.starts_with('"');
            let key=raw.trim_matches('"').trim();
            let shadowed=src.contains("for P");
            if let Some(e)=&err {
                assert_eq!(e.id,"contract-timeline-quoted");
                println!("{key} {quoted} {} false 2",key==name);
                break;
            }
            if f.components.is_empty(){continue}
            for node in Node::walk(&f.components[0].view){
                if let Node::Element{attrs,..}=node {
                    for a in attrs.iter().filter(|a|a.name=="animation-timeline"){
                        let changed=matches!(&a.value,Expr::Str(s,_) if s.starts_with("-exact-clock("));
                        println!("{key} {quoted} {} {} {}",key==name,shadowed && src.lines().nth(a.span.line as usize-1).unwrap().contains("\"b\""),changed as u32);
                    }
                }
            }
            break;
        }
    }
}
