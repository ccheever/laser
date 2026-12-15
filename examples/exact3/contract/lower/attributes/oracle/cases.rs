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
fn el(tag:&str,line:u32)->Node{
    Node::Element{tag:tag.into(),positional:vec![],attrs:vec![],children:vec![],span:Span::at(line,1,2,3),instance:33}
}
#[test]
fn content(){
    use crate::attribute_projection::children_stream;
    let names=["table","caption","thead","tbody","tfoot","tr","th","td","dl","dt","dd","view","column","row","text",""];
    let span=Span::at(113,1,3,7);
    for tag in names{
        let d=tables::tag(tag);
        assert!(d.node_type==exact_kernel_style::NodeType::View && d.positional.is_none());
        let index=names.iter().position(|t|*t==d.fixed_props[0].1).unwrap();
        answer("tag",format!("cl_tables_tag({})=={index}",lit(tag)));
    }
    let one=|tag:&str,parent:&str,group:bool,s:&str,kids:&str|{
        let a=attrs(s);
        let children:Vec<_>=kids.split_whitespace().enumerate().map(|(i,k)|if k=="?" {Node::Empty(span)}else{el(k,55+i as u32)}).collect();
        let err=tables::check(tag,(!parent.is_empty()).then_some(parent),group,&a,&children,span).err();
        let data=Stream::attrs(&a);
        let ch=children_stream(&children);
        let p=match &err{
            None=>0,
            Some(e) if e.span==span=>u32::MAX,
            Some(e) if e.span.line>=55=>data.data.len() as u32+ch.offsets[e.span.line as usize-55],
            Some(e)=>data.offsets[e.span.line as usize-1],
        };
        answer("content",format!("cl_attributes_table_case(tag:{},parent:{},group:{group},a:{},ch:{},pos:{p},msg:{})",lit(tag),lit(parent),lit(data.data),lit(ch.data),diag(err)));
    };
    for t in names {for p in ["","table","thead","tbody","tfoot","tr","dl"] {one(t,p,false,"","");}}
    for t in ["dd","dt","text"]{one(t,"view",true,"","");}
    for kids in ["dd","dt","dt dd","view dd","dt column","? dt","dd ?","row column","? dd dt ?"]{
        one("dl","",false,"",kids);
        one("column","dl",false,"",kids);
    }
    for (tag,parent) in [("th","tr"),("td","tr"),("view","")]{
        for s in ["scope=col","scope=row","scope=x","scope=true","scope=#0","scope=?","colspan=#0","colspan=#1","colspan=#1000","colspan=#1001","colspan=#2.5","colspan=2","rowspan=#-1","rowspan=#0","rowspan=#65534","rowspan=#65535","rowspan=?","colspan=~2","foo=x|rowspan=false"]{
            one(tag,parent,false,s,"")
        }
    }
}
#[test]
fn bodies(){
    let span=Span::at(42,1,2,3);
    let branch=|then,otherwise|Node::When{tag:1,cond:Expr::Bool(true,span),then,otherwise,span};
    let row=||el("tr",1);
    let other=||el("caption",2);
    for children in [vec![],vec![other()],vec![row()],vec![row(),row(),other(),row()],vec![branch(vec![row()],vec![]),row()],vec![branch(vec![row(),row()],vec![other(),row()])],vec![branch(vec![branch(vec![row()],vec![other()])],vec![row()])],vec![Node::Empty(span),row(),Node::Empty(span)]]{
        for tag in ["table","view"]{
            let answer_nodes=tables::implied_bodies(tag,&children,span,71);
            let (tree,lists)=crate::attribute_projection::tree(&children);
            let mut runs=vec![0u8;tree.len()/9];
            let mut pending=Vec::new();
            if let Some(nodes)=&answer_nodes {pending.push((0,nodes.as_slice()))}
            while let Some((id,nodes))=pending.pop(){
                let (_,indexes,subs)=&lists[id];
                let mut j=0;
                for node in nodes{
                    if let Node::Element{tag,children,span:s,instance,..}=node{
                        if tag=="tbody"{
                            assert_eq!((*s,*instance),(span,71));
                            runs[indexes[j]]=children.len() as u8;
                            j+=children.len();
                            continue
                        }
                    }
                    for (&child,list) in subs[j].iter().zip(node.child_lists()){pending.push((child,list))}
                    j+=1;
                }
                assert_eq!(j,indexes.len());
            }
            answer("body",format!("cl_attributes_bodies_case(tag:{},tree:{},ok:{},runs:{})",lit(tag),lit(tree),u32::from(answer_nodes.is_some()),lit(runs)));
        }
    }
}
#[test]
fn explicit(){
    for s in ["","pancancel=?","a=1|pancancel=?|pan=?","pan=?|pancancel=?|gesture=?","gesture=?|pancancel=?","-exact-safe-area=none","-exact-safe-area=auto|navigationKey=?","role=tabpanel|-exact-safe-area=?","role=?|-exact-safe-area=?","navigationKey=?|-exact-safe-area-ignore=bottom align bottom","navigationKey=?|-exact-safe-area-ignore=top align bottom","navigationKey=?|-exact-safe-area-ignore=?","navigationBack=?|-exact-safe-area-ignore=top","-exact-safe-area-ignore=?|-exact-safe-area=?","-exact-safe-area-ignore=left|-exact-safe-area-ignore=bottom align bottom|navigationKey=?"]{
        let a=attrs(s);
        let data=Stream::attrs(&a);
        for (i,e) in [crate::attrs::check_layout_pan(&a).err(),crate::attrs::check_owner_clearance(&a).err()].into_iter().enumerate(){
            let p=e.as_ref().map_or(0,|e|data.offsets[e.span.line as usize-1]);
            answer("explicit",format!("cl_attributes_attr_case(a:{},kind:{i},pos:{p},msg:{})",lit(&data.data),diag(e)));
        }
    }
    for tag in ["dialog","button","é"]{
        for s in ["toggle=?","popover=false|toggle=?","press=?"]{
            let a=attrs(s);
            let last=a.last().unwrap();
            let e=handlers::unheard_toggle(tag,&a,last);
            answer("toggle",format!("cl_attributes_toggle_case(tag:{},a:{},name:{},msg:{})",lit(tag),lit(Stream::attrs(&a).data),lit(&last.name),diag(e)));
        }
    }
}
