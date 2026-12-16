fn main() {
    use exact_plan::{BindingKind, BindingsRange, BindingsRow, Code, NodesRow, Plan};
    let fault=std::env::args().nth(1).unwrap_or_default();
    let mut p=Plan::default();
    p.strings.push("first");
    p.strings.push("later");
    let id=PropId::Target;
    let code=Code{offset:1,len:6};
    p.code=vec![9,2,0,0,0,0,40,2,1,0,0,0,40].into();
    for (kind,offset) in [(BindingKind::Prop,7),(BindingKind::Style,7),
                          (BindingKind::Prop,1),(BindingKind::Prop,7)] {
        p.bindings.to_mut().push(BindingsRow{kind,id:id as u16,expr:Code{offset,len:6},written:true});
    }
    for (start,len) in [(1,3),(1,1),(4,0),(0,4)] {
        p.nodes.to_mut().push(NodesRow{node_type:1,parent:None,arm:None,order:0,
            bindings:BindingsRange{start,len},handlers:Default::default(),surface:None});
    }
    let mut properties=0;
    for site in 0..p.nodes.len() {
        for prop in [id,PropId::Rel] {
            let reference=rust_binding(&p,site,prop);
            let b=if fault=="binding" {skip_binding(&p,site,prop)} else {binding(&p,site,prop)};
            assert_eq!(b,reference,"site {site}");
            let text=if fault=="direct_string" {skip_direct_string(&p,site,prop)}
                else {direct_string(&p,site,prop)};
            assert_eq!(text,reference.and_then(|b|literal_value(&p,b.expr)),"site {site}");
            properties+=1;
        }
    }
    let (paths,events)=paths(&mut p,&fault);
    let mut checked=0;
    let mut seed=419_u32;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let bytes=p.code.to_mut();
        bytes[1..7].copy_from_slice(&[2,(seed&1) as u8,0,0,0,40]);
        let mut span=code;
        match i%5 {
            0=>{},
            1=>bytes[1]=(i/5) as u8,
            2=>bytes[6]=(i/5) as u8,
            3=>span.len=seed%12,
            _=>{
                for byte in &mut bytes[1..7] {
                    seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    *byte=(seed>>24) as u8;
                }
                // Plan string references are validated before the reader runs.
                if bytes[1]==2 {bytes[2..6].copy_from_slice(&(seed&1).to_le_bytes());}
            }
        }
        let actual=if fault=="hatch_word" {skip_hatch_word(&p,span)} else {hatch_word(&p,span)};
        assert_eq!(actual,rust_hatch_word(&p,span),"case {i} {:?}",p.code(span));
        checked+=1;
    }
    println!("{{\"properties\":{properties},\"code\":{checked},\"paths\":{paths},\"events\":{events}}}");
}
