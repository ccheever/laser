// The harness inserts the original BTreeMap loops and name predicates
// from the pinned source before compiling this file in scratch.
include!("abi/elements.rs");
const NONE:u32=u32::MAX;
fn draw(s:&mut u32)->u32 {
    *s=s.wrapping_mul(1664525).wrapping_add(1013904223);
    *s
}
// Keep the shapes inspected by the original local visitor.
mod contract_syntax {
    #[derive(Debug)]
    pub enum Expr {
        Other,
        Str(&'static str,()),
        Ternary((),Box<Expr>,Box<Expr>,()),
        Match{some:Box<Expr>,none:Box<Expr>},
        Let{body:Box<Expr>},
    }
}
// PERCENT
fn nested(case:usize,base:u32){
    use contract_syntax::Expr;
    let mut seed=base;
    let mut rows=vec![0,0,0];
    let mut expr=Expr::Other;
    let words=["","100%","%","a\n\0","🪴","13","\r\n%","主"];
    let mut text=Vec::new();
    for _ in 0..(base>>28) {
        let v=draw(&mut seed);
        let s=words[((v>>10)&7) as usize];
        let tail=Box::new(Expr::Str(s,()));
        let body=Box::new(expr);
        let a=rows.len() as u32/3-1;
        let b=a+1;
        rows.extend([1,text.len() as u32,s.len() as u32]);
        text.extend_from_slice(s.as_bytes());
        let kind=2+(v>>20)%3;
        rows.extend([kind,a,b]);
        expr=match kind {
            2=>Expr::Ternary((),body,tail,()),
            3=>Expr::Match{some:body,none:tail},
            _=>Expr::Let{body:tail},
        };
    }
    assert_eq!(cl_elements_percent(&rows,&text).unwrap(),percent(&expr) as u32,
        "case {case}, seed {base:#x}, {expr:?}, {rows:?}, {text:?}");
}
fn main(){
    let total=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed=0x5eed1234;
    let names=["","min-width","max-width","width","font-size","display","position","flex","flex-direction",
               "flex-basis","flex-grow","popover","font","class","swipeTrailing","other","a\n","💡","\0"];
    let tags=["text","strong","em","time","p","view","image","svg","","text\0","time\n","文本"];
    let mut invalid=0usize;
    let mut checked=0usize;
    for case in 0..total {
        let start=seed;
        let size=(draw(&mut seed)>>27) as usize;
        let bits=draw(&mut seed);
        let authored=bits&1!=0;
        let first=bits&2!=0;
        let declared=bits&4!=0;
        let entry=bits&8!=0;
        let mut rows=Vec::new();
        let mut offers=Vec::new();
        let mut keys=Vec::new();
        let mut row_choices=BTreeMap::new();
        let mut attrs=Vec::new();
        let mut expected_layout=Vec::new();
        let mut font=NONE;
        let mut label=NONE;
        let mut conditional=false;
        let mut pos=false;
        let mut swipe=false;
        for i in 0..size {
            let rnd=draw(&mut seed);
            let kind=(rnd>>31)&1;
            let id=match rnd%7 {0=>65535,1=>0,2=>rnd&65535,_=>(rnd>>14)&7};
            let row=ClElementsRow{kind,id,offset:draw(&mut seed),length:draw(&mut seed),written:(rnd>>28)&1,
                origin:ClOrigin{tag:rnd%5,payload:i as u32}};
            keys.push((kind<<16)|id);
            rows.push(row);
            if rnd&32==0 || i+1==size {
                let lo=offers.last().map_or(0,|p:&ClElementsOffer|p.limit);
                let folded=if rnd&16==0{NONE}else{rnd&255};
                let class_choice=if rnd&64==0{NONE}else{rnd>>16};
                offers.push(ClElementsOffer{first:lo,limit:rows.len() as u32,folded,class_choice});
                let choice=[folded,class_choice].into_iter().find(|&v|v!=NONE);
                let first_binding=lo as usize;
                let bindings=rows.iter().map(|b|Row{kind:if b.kind==0{BindingKind::Prop}else{BindingKind::Style},id:b.id as u16,index:b.origin.payload}).collect::<Vec<_>>();
                // CHOICES
            }
            let name=names[(rnd>>9) as usize%names.len()];
            let ty=(rnd>>7)%4;
            let literal=if rnd&4==0{"static"}else{"block"};
            attrs.push(cl_elements_attr(name.as_bytes(),literal.as_bytes(),ty).unwrap());
            if matches!(name,"font"|"font-size"){font=i as u32;}
            if matches!(name, /* LAYOUT */){expected_layout.push(i as u32);}
            if name=="class" {if label==NONE{label=i as u32;} conditional|=ty!=2;}
            if name=="position"{pos=ty!=1||literal!="static";}
            swipe|=name=="swipeTrailing";
        }
        let source=rows.clone();
        let original=Owner{authored_choices:authored.then_some(())}.select(&keys);
        let mut conflicts=vec![0;size];
        let mut pending=vec![ClPending::default();size];
        let ledger=cl_elements_resolve(&mut rows,&offers,authored,first,declared,entry,1,2,3,
            &mut vec![0;size],&mut vec![0;size],&mut vec![0;size],&mut conflicts,&mut pending).unwrap();
        let nav=if !declared || !(first||entry){0}else{
            u32::from(!keys.contains(&1)) | (u32::from(first && !keys.contains(&2))<<1)
            | (u32::from(!first && !keys.contains(&3))<<2)
        };
        let expected=original.iter().map(|&(i,_)|source[i as usize]).collect::<Vec<_>>();
        let competing=original.iter().filter(|v|v.1).map(|v|source[v.0 as usize].id).collect::<Vec<_>>();
        let verify=||format!("case {case}, seed {start:#x}, flags {bits}, rows {source:?}, offers {offers:?}, attrs {attrs:?}");
        assert_eq!((ledger.count,ledger.conflicts,ledger.pending,ledger.routes),
            (expected.len() as u32,competing.len() as u32,row_choices.len() as u32,nav),"{}",verify());
        assert_eq!(expected,rows[..expected.len()],"{}",verify());
        assert_eq!(competing,conflicts[..competing.len()],"{}",verify());
        pending.truncate(ledger.pending as usize);
        let node=draw(&mut seed)%NONE;
        let base=draw(&mut seed);
        let raw=ClNodeSite{span:bits,end:if authored{23}else{NONE},instance:draw(&mut seed),component_def:31,
            parent:if first{NONE}else{3},..Default::default()};
        let addr=ClElementsAddress{source:1,line:bits,column:case as u32,end:17};
        let miss=ClElementsAddress{line:!bits,..addr};
        let parts=[miss,if entry{addr}else{miss},addr];
        let lib=[if declared{addr}else{miss}];
        let out=cl_elements_attach(&raw,addr,&parts,&lib,node,base,14,2,65535,&mut pending).unwrap();
        let (instance,carry)=base.overflowing_add(raw.instance);
        assert_eq!((out.site.instance,out.overflow,out.site.parent,out.site.end,out.site.part,out.site.library),
            (instance,carry as u32,if first{14}else{3},if authored{23}else{bits},
            parts.iter().position(|v|v==&addr).unwrap() as u32,if declared{0}else{NONE}),"{}",verify());
        for (p,(style,choice)) in pending.iter().zip(row_choices) {
            assert_eq!((p.key,p.choice,p.scope,p.locals,p.def),(((node as u64)<<32)|style as u64,choice,2,65535,31),"{}",verify());
        }
        let mut layout=vec![0;size];
        let style=cl_elements_style_rows(&attrs,&attrs,first,entry,&mut layout).unwrap();
        assert_eq!((style.class_attr,style.conditional,style.positioned,style.swipe,style.font,style.layout),
            (label,conditional as u32,(pos||entry||first) as u32,swipe as u32,font,expected_layout.len() as u32),"{}",verify());
        assert_eq!(expected_layout,layout[..style.layout as usize],"{}",verify());
        let tag=tags[draw(&mut seed) as usize%tags.len()].to_owned();
        let parent_tag=Some(tags[draw(&mut seed) as usize%tags.len()]);
        let answer=/* INLINE */;
        assert_eq!(cl_elements_inline(tag.as_bytes(),parent_tag.unwrap().as_bytes()).unwrap(),answer,"{}",verify());
        let data=draw(&mut seed).to_le_bytes();
        let input=&data[..(bits%5) as usize];
        let value=cl_elements_percent(&[1,0,input.len() as u32],input).unwrap();
        let rust=std::str::from_utf8(input);
        if rust.is_err(){invalid+=1;}
        assert_eq!(value,rust.map_or(5,|s|s.contains('%') as u32),"case {case}, input {input:?}");
        nested(case,bits);
        checked+=1;
    }
    println!("{checked} {invalid}");
}
