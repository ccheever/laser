// Installed only in a fresh, uninstrumented copy of the reference crate.
// The reference answers are computed before the corresponding ABI calls.
use super::*;
use crate::group_bridge::{Wire,transition_edit};
use std::fmt::Write;

const SEED:u64=0x7af351c9;
const SAMPLES:usize=1_000_000;
struct Source(u64);
impl Source {
    fn next(&mut self)->usize {
        self.0^=self.0<<13;
        self.0^=self.0>>7;
        self.0^=self.0<<17;
        usize::try_from(self.0).unwrap()
    }
    fn pick<'a>(&mut self,words:&[&'a str])->&'a str {words[self.next()%words.len()]}
}
fn at()->Span{Span::at(1,2,3,0)}
fn text(s:&str)->Expr{Expr::Str(s.into(),at())}
fn attr(name:&str,value:Expr)->Attr{Attr{name:name.into(),value,written:true,span:at()}}
fn query(op:u32,w:&Wire,dst:&mut [u8])->u32{
    cl_ffi::cl_groups_query(op,&w.0,dst).unwrap_or_else(|e|panic!("seed {SEED} op {op} {e:?} input {:?}",w.0))
}
// Independent recursive decoder, with the parent end as the slice limit.
fn read(data:&[u8],start:usize)->Option<(&str,usize)>{
    let end=u32::from_le_bytes(data.get(start..start+4)?.try_into().ok()?) as usize;
    let first=u32::from_le_bytes(data.get(start+4..start+8)?.try_into().ok()?) as usize;
    let bounded=data.get(..end)?;
    let s=std::str::from_utf8(bounded.get(start+9..first)?).ok()?;
    let mut i=first;
    while i<end {i=read(bounded,i)?.1;}
    Some((s,end))
}
fn occurrence(w:&mut Wire,r:&mut Source,i:usize,s:&str){
    w.0.clear();
    let root=w.start(i.to_le_bytes()[0],s);
    let mut levels=vec![];
    let depth=if i%8192==0{128}else{r.next()%5};
    for _ in 0..depth{
        levels.push(w.start(r.next().to_le_bytes()[0],r.pick(&["","\0","\n","é","🌱","a\rb"])));
    }
    for _ in 0..r.next()%4{w.leaf(r.next().to_le_bytes()[0],"z")}
    for p in levels.into_iter().rev(){w.end(p)}
    w.end(root);
    let n=w.0.len();
    match r.next()%12 {
        0=>w.0.truncate(r.next()%n),
        1=>w.0[r.next()%n]=0xff,
        2=>w.0[4..8].copy_from_slice(&u32::MAX.to_le_bytes()),
        3=>w.0[..4].copy_from_slice(&(u32::MAX-1).to_le_bytes()),
        4=>w.0[r.next()%n]^=r.next().to_le_bytes()[0],
        5=>w.0.extend([0]),
        _=>{}
    }
}
fn motion(r:&mut Source,i:usize,animation:bool)->String {
    if (8..=1206).contains(&(i%65536)) {
        let name=if animation {"shade"} else {"box-shadow"};
        return format!("{name} 1s linear({})",vec!["0";i%65536-6].join(","));
    }
    let mut s=String::new();
    let count=match i%4096{0=>8,1=>9,2=>0,_=>1+r.next()%3};
    for j in 0..count{
        if j>0{s.push_str(r.pick(&[",",", ",",\n",",\u{a0}"]))}
        let name=if animation{r.pick(&["rise","shade","none","shade","spin","", "slide-x"])}
            else{r.pick(&["all","ALL","box-shadow","opacity","none","", "width","color"])};
        let space=r.pick(&[" "," ","\n","\t","\u{2002}",""]);
        let easing=r.pick(&["", "ease","ease-in-out","linear(0, 0.4 30%, 1)","steps(3, end)",
            "cubic-bezier(.1,0,.2,1)","linear","bad(","\0", "linear(0,\n1)"]);
        let time=r.next()%100000;
        write!(&mut s,"{name}{space}{time}ms {easing}").unwrap();
        if i%8192==5 || i%8192==6 {
            s=format!("{name} 1s linear({})",vec!["0";64+i%8192-5].join(","));
        }
    }
    s
}
#[test]
fn generated_inputs(){
    let mut r=Source(SEED);
    let mut w=Wire::default();
    let mut out=vec![0;8192];
    let frames=std::collections::BTreeMap::from([("shade".into(),vec![exact_motion::Property::BoxShadow])]);
    width_checks();
    let mut cx=crate::cx::LowerCx::default();
    for (name,sf) in [("a","chevron.forward"),("a","checkmark"),("b","checkmark"),("c","info.circle"),
                      ("d","heart"),("empty",""),("info","checkmark"),("中","forward-chevron")] {
        cx.icons.push(crate::icons::Resolved{name:name.into(),sf:sf.into(),path:String::new(),
            view_box:String::new(),svg:String::new()});
    }
    let mut counts=[0usize;7];
    let mut invalid=0;
    let mut rejected=0;
    for i in 0..SAMPLES {
        let mut word=r.pick(&["background","border","box-shadow","padding","checkmark","chevron.forward",
                             "chevron.right","", "info","sf/","forward-chevron","sf/info.circle"]).to_owned();
        match i%8{
            0=>{word.pop();},
            1=>word.push_str(r.pick(&["\0","\r","\n","中","🌱","\u{7f}"])),
            2..=5=>write!(&mut word,"{:x}",r.next()).unwrap(),
            _=>{}
        }
        if i%16384==0{word.push_str(&"a".repeat(8192))}
        let accessory_result=match accessory(&word){None=>0,Some("disclosure")=>1,Some("checkmark")=>2,_=>unreachable!()};
        if i%37==0 {
            let mut bad=word.as_bytes().to_vec();bad.push(0xff);
            assert!(std::str::from_utf8(&bad).is_err());
            assert_eq!(cl_ffi::cl_grouped_accessory(&bad).unwrap(),0,"{i} {bad:?}");
        }else{
            assert_eq!(cl_ffi::cl_grouped_accessory(word.as_bytes()).unwrap(),accessory_result,"{i} {word:?}");
        }
        counts[0]+=1;
        occurrence(&mut w,&mut r,i,&word);
        let want=match read(&w.0,0) {
            Some((name,end)) if end==w.0.len()=>u32::from(crate::row_look::look(&attr(name,Expr::None(at())))),
            _=>{invalid+=1;u32::MAX-1}
        };
        assert_eq!(query(4,&w,&mut []),want,"{i} {:?}",w.0);
        if want==u32::MAX-1 {
            let op=1+u32::try_from(i%86).unwrap();
            assert_eq!(query(op,&w,&mut []),want,"invalid wire before op {op} at {i} {:?}",w.0);
        }
        counts[1]+=1;
        let src=format!("symbol:{word}");
        let n=Node::Element{tag:"image".into(),positional:vec![text(&src)],attrs:vec![],children:vec![],instance:0,span:at()};
        let role=symbol(None,&n);
        w.0.clear();let p=w.start(1,"image");w.leaf(12,&src);w.end(p);
        let actual=match query(86,&w,&mut []){
            0=>None,1=>Some("symbol"),2=>Some("chevron.forward"),3=>Some("checkmark"),4=>Some("info.circle"),
            5=>Some(&src[7..]),6=>Some(&src[10..]),id=>Some(exact_kernel_style::generated::SYMBOL_ROLES[(id-100) as usize])
        };
        assert_eq!(actual,role,"{i} {src:?}");
        counts[2]+=1;
        let alias=match i%16{
            0=>"a",1=>"b",2=>"c",3=>"d",4=>"info",5=>"sf/",6=>"sf/checkmark",7=>"sf/info.circle",
            8=>"sf/heart",9=>"中",10=>"empty",_=>&word,
        };
        let named=format!("symbol:{alias}");
        let n=Node::Element{tag:"image".into(),positional:vec![text(&named)],attrs:vec![],children:vec![],instance:0,span:at()};
        let expected=symbol(Some(&cx),&n);
        w.0.clear();let p=w.start(1,"image");w.leaf(12,&named);
        for icon in &cx.icons{let j=w.start(0,&icon.name);w.leaf(0,&icon.sf);w.end(j)}
        w.end(p);
        let actual=match query(86,&w,&mut []){
            0=>None,1=>Some("symbol"),2=>Some("chevron.forward"),3=>Some("checkmark"),4=>Some("info.circle"),
            5=>Some(&named[7..]),6=>Some(&named[10..]),id=>Some(exact_kernel_style::generated::SYMBOL_ROLES[(id-100) as usize])
        };
        assert_eq!(actual,expected,"{i} {named:?}");
        counts[6]+=1;
        let transition=motion(&mut r,i,false);
        let mut value=text(&transition);
        if i%11==0 {value=Expr::Ternary(Box::new(Expr::Ident("x".into(),at())),Box::new(value),Box::new(text("all 1s")),at())}
        let a=attr("transition",value);
        w.0.clear();w.expr(&a.value);
        for card in [false,true] {
            let expected=transition_edit(&shadow::transition(&a,card).value);
            let len=query(69+u32::from(card),&w,&mut out) as usize;
            assert_eq!(len,expected.len(),"{i} {transition:?} card {card}");
            assert_eq!(&out[..len],&expected,"{i} {transition:?} card {card}");
            counts[3+usize::from(card)]+=1;
        }
        let animation=motion(&mut r,i,true);
        let mut attrs=vec![attr("animation",text(&animation))];
        if i%5==0{attrs.push(attr("animation-name",text(r.pick(&["shade","other, shade","none","rise",""]))))}
        if i%7==0{attrs.push(attr("-exact-exit-animation",text("shade 2s")))}
        for (j,a) in attrs.iter_mut().enumerate(){a.span=Span::at(u32::try_from(j).unwrap()+1,2,3,0)}
        let answer=shadow::check_animations(&attrs,&frames);
        w.0.clear();
        let ids=w.animations(&attrs,&frames);
        let len=query(71,&w,&mut out) as usize;
        match answer {
            Ok(())=>assert_eq!(len,0,"{i} {attrs:?}"),
            Err(error)=>{
                rejected+=1;
                assert_eq!(error.id,"lower-grouped-shadow-animation");
                assert_eq!(len,4+error.message.len(),"{i} {attrs:?}");
                let pos=u32::from_le_bytes(out[..4].try_into().unwrap());
                assert_eq!(attrs[ids.iter().position(|x|*x==pos).unwrap()].span,error.span,"{i} {attrs:?}");
                assert_eq!(&out[4..len],error.message.as_bytes(),"{i} {attrs:?}");
            }
        }
        counts[5]+=1;
    }
    assert!(invalid>0 && rejected>0 && counts.iter().all(|&n|n>=1_000_000));
    println!("generated {SEED} {counts:?} invalid {invalid} refused {rejected}");
}
fn width_checks(){
    use crate::disabled_look::{free_reads,styled};
    use crate::group_bridge::reads;
    use std::time::Instant;
    for n in [1000,10000,40000] {
        let e=Expr::List((0..n).map(|i|Expr::Ident(format!("name{i}"),at())).collect(),at());
        let mut w=Wire::default();
        w.scope(&e,&[]);
        let mut dst=vec![0;w.0.len()];
        let mut names=vec![];
        let start=Instant::now();
        free_reads(&e,&mut vec![],&mut names);
        let rust=start.elapsed().as_nanos();
        let start=Instant::now();
        let len=query(7,&w,&mut dst) as usize;
        let k=start.elapsed().as_nanos();
        assert_eq!(&dst[..len],reads(&w,&names));
        assert_eq!(names.len(),n);
        println!("width 7 {n} {rust} {k}");
        // Both a miss and the final name. Reverse the wide and narrow
        // operands to exercise both the index and the paint traversal.
        for last in ["missing".to_string(),format!("name{}",n-1)] {
            let small=Expr::Ident(last.clone(),at());
            for (d,p) in [(e.clone(),small.clone()),(small,e.clone())]{
                let attrs=[attr("disabled",d),attr("border",p)];
                w.0.clear();w.attrs(&attrs);
                let start=Instant::now();
                let expected=styled(&attrs);
                let rust=start.elapsed().as_nanos();
                let start=Instant::now();
                let result=query(6,&w,&mut []);
                let k=start.elapsed().as_nanos();
                assert_eq!(expected,last!="missing");
                assert_eq!(result,u32::from(expected));
                println!("width 6 {n} {rust} {k}");
            }
        }
    }
}
