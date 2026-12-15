use crate::*;
use contract_syntax::{Attr, Expr, Span};
fn lit(s: impl AsRef<[u8]>) -> String {
    let mut out = String::from("b\"");
    for &b in s.as_ref() {
        if (32..127).contains(&b) && !matches!(b, b'"' | b'\\') {
            out.push(b as char);
        } else {
            out.push_str(&format!("\\x{b:02x}"));
        }
    }
    out.push('"');
    out
}
fn answer(group: &str, test: String) {
    println!("\nATTR_VECTOR {group} {test}");
}
#[test]
fn wrappers() {
    let mut seed = 1153u32;
    for tag in ["view","column","row","rows","Row","table","dl","","列","view\0"] {
        for _ in 0..4 {
            let t = if seed % 2 == 0 {tag.to_string()} else {format!("{tag}{}",seed%11)};
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            answer("div",format!("cl_tables_is_div({})=={}",lit(&t),tables::is_div(&t)));
        }
    }
}
use crate::attribute_projection::{fixed,Stream};
fn attrs(s: &str) -> Vec<Attr> {
    s.split('|').filter(|v|!v.is_empty()).enumerate().map(|(i,part)|{
        let (key,v)=part.split_once('=').unwrap();
        let span=Span::at(1+i as u32,2,7,3);
        let value=match v {
            "?"=>Expr::Ident("dynamic".into(),span),
            "true"=>Expr::Bool(true,span),
            "false"=>Expr::Bool(false,span),
            _ if v.starts_with('~')=>Expr::Unary(contract_syntax::UnOp::Neg,Box::new(Expr::Number(v[1..].parse().unwrap(),span)),span),
            _ if v.starts_with('#')=>Expr::Number(v[1..].parse().unwrap(),span),
            _=>Expr::Str(v.into(),span)
        };
        Attr{name:key.into(),value,span,written:true}
    }).collect()
}
fn diag(err:Option<LowerError>)->String{
    lit(err.map(|e|format!("{}\0{}",e.id,e.message)).unwrap_or_default())
}
#[test]
fn scroll(){
    use scroll_bounds::*;
    use exact_kernel_style::StyleId::{Display,FlexDirection};
    let mut seed=1017u32;
    let mut samples=vec!["","display=grid","display=inline-grid","display=inline-flex","display=flex|flex-direction=column-reverse","display=flex|flex-direction=?","display=?","display= \u{2002}FlEx |flex-direction= COLUMN ","display=grid|display=block","height=auto","height=?","max-height=#0","position=absolute|left=?|right=?","position=absolute|inset-inline-start=?|inset-inline-end=?","position=absolute|left=?|inset-inline-end=?","position=fixed|inset=?","position=relative|inset=?","position=sticky|inset=?","position=static|inset=?","inset=?","position=?|top=?|bottom=?","position=absolute|inset-block-start=?|inset-block-end=?","width=?|aspect-ratio=auto","width= AUTO |aspect-ratio=#2","width=?|aspect-ratio=?","width=?|width=auto|aspect-ratio=?","overflow-y=hidden|overflow-y=visible","flex=#0","flex=none","flex=bogus","flex=initial","flex=0 0 0px","flex=0 0 0%","flex=#1","flex=~1","flex=?","flex=none|flex-grow=#1","flex-grow=#1|flex=none","flex-shrink=#1|flex=none","flex-shrink=#0|flex=#2","flex-shrink=?","flex-basis=auto","flex-basis=content","flex-basis=#0","flex-basis=?","flex-basis= 0% ","flex-grow=~2","flex-grow=?","min-height=#0","min-height=#1","min-height=?","min-height=~0","display=flex|flex-direction=column|height=auto","display=flex|flex-direction=column|min-height=#0"];
    let mut random=Vec::new();
    for _ in 0..28 {
        let mut pick=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); samples[seed as usize%samples.len()]};
        random.push(format!("{}|{}",pick(),pick()));
    }
    samples.extend(random.iter().map(String::as_str));
    for (i,s) in samples.into_iter().enumerate(){
        let a=attrs(s);
        let tag=["column","button","scroll","view","row"][i%5];
        let f:&[(_,_)]=if i%3==0 {&[(Display,"flex"),(FlexDirection,"column")]} else {&[]};
        let data=lit(Stream::attrs(&a).data);
        let mut flags=stacks(tag,f,&a) as u32;
        for b in [false,true]{
            flags=flags*2+insets_bound(&a,b) as u32;
            flags=flags*2+bounded_column(tag,&a,b) as u32;
            for c in [false,true] {flags=flags*2+shrinking_scroll(&a,b,c) as u32;}
        }
        let span=Span::at(20,1,6,9);
        let observe=|b,c|diag(check(&a,b,c,span).err());
        answer("scroll",format!("cl_attributes_scroll_case(tag:{},fixed:{},a:{data},flags:{flags},lo:{},hi:{},free:{})",lit(tag),lit(fixed(f)),observe(true,false),observe(true,true),observe(false,false)));
    }
    for (tag,f) in [("canvas",vec![]),("box",vec![(Display,"grid")]),("box",vec![(Display,"flex"),(FlexDirection,"column-reverse")]),("box",vec![(Display,"FLEX")]),("box",vec![(Display,"block"),(Display,"grid")])]{
        answer("scroll",format!("cl_scroll_bounds_stacks(tag:{},fixed:{},a:b\"\")=={}",lit(tag),lit(fixed(&f)),stacks(tag,&f,&[])));
    }
}
