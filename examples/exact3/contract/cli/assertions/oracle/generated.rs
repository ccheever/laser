// Inputs are regenerated from this seed, independent of the K output.
// The per-binding negative controls execute the same comparisons.
struct Stream(u64);
impl Stream {
    fn next(&mut self) -> u64 {
        let mut x=self.0;
        x^=x<<13;
        x^=x>>7;
        x^=x<<17;
        self.0=x;
        x
    }
    fn text(&mut self,n:usize) -> String {
        let mut s=String::new();
        const PIECES:&[&str]=&["a","bb","/","?","\0","\t","%2E",".","..","%2e","\r\n","💡","É",
            "x","y","z","𐐷","88","true","-1","\u{301}","\u{2028}","\\","\"","%ff","ß","\u{7f}","\u{1}"," ","+","#"];
        for _ in 0..n {
            let r=self.next();
            if r%16==0 {
                s.push(char::from_u32((r as u32)%0x110000).unwrap_or('λ'));
            } else {
                s.push_str(PIECES[r as usize%PIECES.len()]);
            }
        }
        s
    }
    fn value(&mut self,s:&str)->Value {
        let r=self.next();
        let mut v=match r%12 {
            0=>Value::Unit,1=>Value::Option(None),2=>Value::Bool(true),3=>Value::Bool(false),
            4=>Value::Number(f64::NAN),5=>Value::Number(f64::INFINITY),
            6|7=>Value::Number(f64::from_bits(self.next())),
            8=>Value::Number(-0.0),_=>Value::str(s)
        };
        let depth=if r%8192==0 {64} else {(r>>8)%5};
        for _ in 0..depth {
            v=match self.next()%5 {
                0=>Value::record(vec![Value::Bool(false),v]),
                1=>Value::list(vec![v,Value::str(s)]),
                2=>Value::list(vec![v]),
                _=>Value::some(v)
            };
        }
        v
    }
}
fn compare_code(a:&Value,b:Option<&Value>)->u32 {
    match b {
        None=>if *a==Value::Bool(true) {0} else {3},
        Some(b)=>match exact_core_eval::equal(a,b) {
            Some(true)=>0,None=>2,
            Some(false) if matches!((a,b),(Value::Number(x),Value::Number(y)) if x.is_nan() && y.is_nan())=>4,
            _=>1
        }
    }
}
fn check_text(n:i64,buf:&[u8],expected:&str,which:&str,i:usize,input:&[u8]) {
    assert!(n==expected.len() as i64 && buf.starts_with(expected.as_bytes()),
        "{which} i={i} input={} expected={expected:?} n={n} actual={:?}",
        hex(input),String::from_utf8_lossy(&buf[..buf.len().min(n.max(0) as usize)]));
}

// Bias the stream towards equal-length keys whose last byte decides
// equality. The hash selects inputs only. Rust canonical paths and ICU
// folding determine ownership independently of the bucket number.
fn colliding_slugs() -> Vec<(String,String)> {
    let mut pairs=Vec::new();
    for prefix in 0..256 {
        let mut table=std::collections::BTreeMap::new();
        for ch in (b'a'..=b'z').chain(b'0'..=b'9') {
            let slug=format!("{prefix}{}",ch as char);
            let path=format!("/p/{slug}");
            let hash=path.bytes().fold(2166136261u32,|h,b|(h^u32::from(b)).wrapping_mul(16777619));
            if let Some(first)=table.insert(hash%257,slug.clone()) {
                pairs.push((first,slug));
            }
        }
    }
    assert!(!pairs.is_empty());
    pairs
}

fn check_chain(pair:&(String,String),words:&mut [u32],dst:&mut [u8]) {
    assert!(k::cli_page_begin(words).unwrap());
    let mut keys=std::collections::BTreeMap::new();
    let (a,b)=pair;
    for (owner,slug) in [(7,a.clone()),(7,b.clone()),(7,a.to_uppercase()),(7,b.to_uppercase()),(8,a.clone()),(8,b.clone())] {
        let url=exact_route::canonical(&substitute_single_param("/p/:slug",&exact_route::encode_route_segment(&slug).unwrap()));
        let key=folded(&url);
        let old=keys.get(&key).copied();
        let expected=match old {None=>0,Some(id) if id==owner=>16,_=>17};
        keys.entry(key).or_insert(owner);
        let pos=words[5];
        let got=k::cli_eval_route_pages(2,owner,0,b"/p/:slug",slug.as_bytes(),b"",words,dst).unwrap();
        assert_eq!(got,expected,"chain {pair:?} owner={owner} slug={slug:?}");
        if let Some(previous)=old {
            assert_eq!((words[3],words[5]),(previous,pos),"chain {pair:?} {slug:?}");
            assert_eq!(&dst[..words[4] as usize],url.as_bytes(),"chain {pair:?} {slug:?}");
        }
    }
}

mod loaned {
    use crate::{Value, prefix, k as cli_k};
    include!("payload.rs");
}

// Every numeric position sees both zeros, both infinities, a NaN and
// both signs of the smallest subnormal before taking arbitrary bits.
fn special(i:usize, bits:u64)->f64 {
    match i%16 {
        0=>0.,1=>-0.,2=>f64::INFINITY,3=>f64::NEG_INFINITY,
        4=>f64::from_bits(0x7ff8_0000_0000_0001),5=>f64::from_bits(1),
        6=>-f64::from_bits(1),_=>f64::from_bits(bits)
    }
}
include!("shared_cases.rs");
include!("provenance_cases.rs");
fn generated(count:usize) {
    for n in [(1usize<<31)-1,1usize<<31,u32::MAX as usize-1] {
        assert_eq!(loaned::grow_loan(n,0),(2*n).min(u32::MAX as usize));
        assert_eq!(loaned::grow_loan(n,u32::MAX as usize),u32::MAX as usize);
    }
    // Unit rows share one byte before the first transaction. A snapshot
    // must also fit when some or all of these slots have no initializer.
    for n in [0u32,1,2,7] {
        let mut state=vec![0;2+2*n as usize];
        let mut slots=loaned::Payloads::slots(n as usize);
        let mut expected=vec![Value::Unit;n as usize];
        if n==7 {
            expected[0]=Value::Number(-0.);
            slots.put(0,&expected[0]);
        }
        assert!(k::cli_scenario_begin(n,&[],&mut state).unwrap());
        assert_eq!(k::cli_scenario_resume(true,&mut state).unwrap(),1);
        let after=slots.snapshot(&state);
        for (i,v) in expected.iter().enumerate() {
            assert_eq!(prefix(&after.get(i as u32).unwrap()),prefix(v));
        }
    }
    const SEED:u64=0x9d75_87d8_3e51_76c1;
    let mut g=Stream(SEED);
    let mut file=contract_syntax::parse(include_str!("preview.contract")).unwrap();
    let span=file.components[0].span;
    file.enums.push(contract_syntax::EnumDecl {
        name:"Choice".into(), span,
        variants:["Red","blue"].iter().map(|name|contract_syntax::VariantDecl{
            name:name.to_string(), fields:vec![], span
        }).collect()
    });
    let mut pv=contract_syntax::parse("component App:\n  view:\n    text(\"ok\")\npreview \"A\" (width=42, scheme=\"dark\", reduced-motion=true):\n  column:\n    App()\n    App()").unwrap();
    let mut graph=contract_syntax::parse("component App:\n  state a = 0\n  derive b = a\n  derive d = b\n  provide:\n    key = d\n  view:\n    text(d)").unwrap();
    let mut stack=vec![0;1024];
    let mut dst=vec![0;131072];
    let mut words=vec![0;65536];
    let mut key=vec![0;4096];
    let mut seen=vec![0;8192];
    let mut reference=PureScenario::boot(fixture()).unwrap();
    let mut slot_state=[0u32;6];
    let pairs=colliding_slugs();
    let mut short=0;
    for i in 0..count {
        let r=g.next();
        let s=g.text(if i%65536==0 {96} else {(r%7) as usize});
        let mut bytes=s.as_bytes().to_vec();
        if i%7==0 {bytes.push((i>>2) as u8);}
        let valid=std::str::from_utf8(&bytes).ok();
        assert_eq!(k::cli_validate_segment(&bytes).unwrap(),segment(&bytes),"segment {i} {bytes:?}");
        let ty=(r%5) as u32;
        let typed_s=match i%13 {
            1=>format!("{}",g.next()),2=>format!("-{}",g.next()),3=>"Red".into(),4=>"blue".into(),
            5=>format!("0{}",r%256),6=>format!("{}",r%9_007_199_254_740_999),_=>s.clone()
        };
        let raw=if i%17==0 {&bytes[..]} else {typed_s.as_bytes()};
        let expected=std::str::from_utf8(raw).map_or(6,|v|typed(v,ty,&file));
        assert_eq!(k::cli_validate_typed_param(raw,ty,b"Red\0blue\0").unwrap(),expected,"typed {i} {ty} {raw:?}");
        let name=match i%12 {
            0=>"#format",1=>"#locale",2=>"@data_x",3=>"act",4=>"act#12",5=>"nav",6=>"now",7=>"go",_=>&s
        };
        assert_eq!(k::cli_assert_slot(name.as_bytes()).unwrap(),matches!(name,"#format"|"#locale"),"slot {i} {name:?}");
        assert_eq!(k::cli_assert_derive(name.as_bytes()).unwrap(),name.starts_with("@data_"),"derive {i} {name:?}");
        let orig=if i%2==0 {"act"} else {&s};
        let owned=r&8!=0;
        let rank=if owned {0} else if name==orig {2} else if name.starts_with(&format!("{orig}#")) {1} else {0};
        assert_eq!(k::cli_assert_lifted(name.as_bytes(),orig.as_bytes(),owned).unwrap(),rank,"lift {i} {name:?} {orig:?}");
        let call=r&2!=0;
        let routing=r&4!=0;
        let expr=if call {Expr::Call(name.into(),vec![],span)} else {Expr::Ident(name.into(),span)};
        let effect=if routing {expr_uses_route(&expr,"nav") as u32}
            else if check_expr_purity(&file.components[0],&expr,"act",span).is_ok() {0} else if call {3} else {2};
        assert_eq!(k::cli_assert_effect(name.as_bytes(),b"nav",call,routing).unwrap(),effect,"effect {i} {name:?}");

        let a=g.value(&s);
        let b=match r%4 {0=>None,1=>Some(a.clone()),_=>Some(g.value(&s))};
        let encoded=prefix(&a);
        let rhs=b.as_ref().map(prefix).unwrap_or_default();
        let code=compare_code(&a,b.as_ref());
        assert_eq!(k::cli_assert_compare(&encoded,&rhs).unwrap(),code,"compare {i} {a:?} {b:?}");
        let mut cursor=[0;8];
        assert_eq!(k::cli_turn_step(0,0,1,0,&[],&[],&mut cursor).unwrap(),1);
        assert_eq!(k::cli_turn_step(1,1+u32::from(b.is_some()),0,0,&[],&[],&mut cursor).unwrap(),5);
        let mut next=k::cli_turn_step(5,0,0,0,&encoded,&[],&mut cursor).unwrap();
        if b.is_some() {
            assert_eq!(next,6);
            next=k::cli_turn_step(6,0,0,0,&encoded,&rhs,&mut cursor).unwrap();
        }
        assert_eq!(next,if code==0 {100} else {101},"scenario {i} {a:?} {b:?}");
        assert_eq!(cursor[7],if code==0 {0} else {8+code});
        let index=r as u32;
        let (role,label)=match r%4 {
            0=>(2,format!("req_{i}_{index}")),1=>(3,format!("arg_{i}_{index}")),
            2=>(5,format!("expect_{i}_lhs")),_=>(6,format!("expect_{i}_rhs"))
        };
        check_text(k::cli_turn_binding(role,i as u32,index,&mut dst).unwrap(),&dst,
            &format!("__assert_{label}"),"binding",i,&encoded);
        let turn=index%64+1;
        check_text(k::cli_turn_error(2,turn,index,s.as_bytes(),s.as_bytes(),&[],&[],&mut stack,&mut dst).unwrap(),&dst,
            &format!("turn {turn} (`do {s}`): `requires` precondition failed before step (state: {s})"),"turn",i,s.as_bytes());
        let finite=value_is_finite(&a);
        assert_eq!(k::cli_value_is_finite(&encoded).unwrap(),finite,"finite {i} {a:?}");
        let kind=(r%3) as u32;
        let refine=if !finite {1} else {match (&a,kind) {
            (Value::Number(n),1) if !(-1.0..=1.0).contains(n)=>2,
            (Value::List(xs),2) if xs.is_empty()=>2,
            (_,2) if a.as_str()==Some("")=>2,_=>0
        }};
        assert_eq!(k::cli_assert_refinement(&encoded,kind,(-1f64).to_bits(),1f64.to_bits()).unwrap(),refine,"refinement {i} {a:?}");
        let n=special(i,r);
        let lo=special(i+5,r.rotate_left(21));
        let hi=special(i+11,r.rotate_left(43));
        let expected=if !n.is_finite() {1} else if n>=lo && n<=hi {0} else {2};
        let raw=prefix(&Value::Number(n));
        assert_eq!(k::cli_assert_refinement(&raw,1,lo.to_bits(),hi.to_bits()).unwrap(),expected,
            "range {i} {:x?}",[n.to_bits(),lo.to_bits(),hi.to_bits()]);
        let mut bank=loaned::Payloads::slots(2);
        assert_eq!(bank.rows_count(),4);
        assert_eq!(bank.get(1),Some(Value::Unit));
        bank.put(0,&a);
        assert_eq!(prefix(&bank.get(0).unwrap()),encoded,"payload {i} {a:?}");
        assert!(bank.get(2).is_none());
        let items=[Value::str(&s),a.clone(),Value::str("")];
        let value=Value::list(items.to_vec());
        let raw=prefix(&value);
        let mut ranges=[u64::MAX;3];
        assert_eq!(k::cli_page_list(&raw,&mut ranges).unwrap(),3,"page list {i} {value:?}");
        for (span,item) in ranges.into_iter().zip(&items) {
            let at=(span>>32) as usize;
            let name=(span!=0).then(||std::str::from_utf8(&raw[at..at+span as u32 as usize]).unwrap());
            assert_eq!(name,item.as_str(),"item {i} {span} {value:?}");
        }
        let mut state=[0;18];
        state[0]=8; state[1]=2; state[3]=3; state[14]=(i%2) as u32;
        state[16]=2; state[17]=3;
        assert_eq!(k::cli_page_lease(&state).unwrap(),1+state[14]);
        assert_eq!(k::cli_page_list(&[(i%256) as u8,0,0,0,0],&mut ranges).unwrap(),
            match i%256 {14=>0,2|13=>-2,_=>-3});
        let mut ids=[0;4];
        let tags=[2,(r&3) as u8,1,3];
        let len=k::cli_derive_order(&tags,&mut ids).unwrap();
        let wanted:&[u32]=if tags[1]==2 {&[0,1]} else {&[0]};
        assert_eq!(&ids[..len as usize],wanted,"order {tags:?}");
        let mut scratch=[k::CliPayload::default();2];
        let invalid=[i as u8,0,0,0,0];
        let expected=if matches!(invalid[0],2|13|14) {1} else {0};
        assert_eq!(k::cli_payload_put(0,&invalid,&mut scratch,&mut [0;5]).unwrap(),expected,"tag {invalid:?}");
        let value_text=format_value(&a);
        check_text(k::cli_format_value(&encoded,&mut stack,&mut dst).unwrap(),&dst,&value_text,"format",i,&encoded);
        let message=match code {
            0=>String::new(),
            3=>format!("compile-time assertion evaluated to `{value_text}` (expected `true`)"),
            2=>format!("compile-time assertion failed: incomparable values `{value_text}` and `{}`",format_value(b.as_ref().unwrap())),
            _=>format!("compile-time assertion failed: expected `{}`, got `{value_text}`{}",format_value(b.as_ref().unwrap()),
                if code==4 {"; note: under IEEE-754, NaN === NaN is always false; use `assert (x) != (x)` to check for NaN"} else {""})
        };
        check_text(k::cli_eval_asserts(&encoded,&rhs,&mut stack,&mut dst).unwrap(),&dst,&message,"assert",i,&encoded);
        let mut memo=[0u32;3];
        let field=format!("@data_{s}");
        assert_eq!(k::cli_assert_cache(0,1,field.as_bytes(),&mut memo).unwrap(),0);
        assert_eq!(k::cli_assert_cache(1,1,field.as_bytes(),&mut memo).unwrap(),1);
        assert_eq!(k::cli_assert_cache(0,1,field.as_bytes(),&mut memo).unwrap(),1);
        assert_eq!(k::cli_assert_cache(0,0,b"ordinary",&mut memo).unwrap(),u32::MAX);
        let mut flow=[0;6];
        let mut advance=|op|k::cli_assert_step(op,0,1,b.is_some(),&encoded,if op==3 {&rhs} else {&[]},&[],&mut flow,&mut stack,&mut dst).unwrap();
        assert_eq!(advance(0),1);
        assert_eq!(advance(1),2);
        let mut req=advance(2);
        if b.is_some() {
            assert_eq!(req,3);
            req=advance(3);
        }
        if code==0 {
            assert_eq!(req,100);
        } else {
            assert_eq!(req,4);
            assert_eq!(advance(4),101);
            assert_eq!(flow[4],1);
            check_text(flow[5] as i64,&dst,&message,"assert pass",i,&encoded);
        }
        let mut why=[0;4];
        let inline=r&32!=0;
        let same=r&64!=0;
        let trace=if inline {
            if same {&[2,3,5,6][..]} else {&[2,3,4,5,6][..]}
        } else {&[1,2,3,6][..]};
        let mut op=k::cli_why_step(0,inline,0,&mut why).unwrap();
        for &expected in trace {
            assert_eq!(op,expected);
            if op!=6 {op=k::cli_why_step(op,op==3 && same,0,&mut why).unwrap();}
        }
        assert_eq!(k::cli_why_step(6,true,0,&mut why).unwrap(),9);
        let units=(r%5) as u32;
        op=k::cli_why_step(9,false,units,&mut why).unwrap();
        for unit in 0..units {
            assert_eq!(op,10);
            assert_eq!(why[3],unit);
            let missing=(r>>unit)&1==1;
            op=k::cli_why_step(op,missing,0,&mut why).unwrap();
            if !missing {
                assert_eq!(op,11);
                assert_eq!(k::cli_why_step(op,false,0,&mut why).unwrap(),12);
                op=k::cli_why_step(12,false,0,&mut why).unwrap();
            }
        }
        assert_eq!(op,101);
        let before=[(s.clone(),a.clone())];
        let after=[("out".into(),b.clone().unwrap_or(Value::Unit))];
        let diff=i%3!=0;
        let text=if diff {format_slot_diff(&before,&after)} else {format_snapshot(&after)};
        check_text(k::cli_format_snapshot(&slot_bytes(&before),&slot_bytes(&after),diff,&mut stack,&mut dst).unwrap(),&dst,&text,"snapshot",i,&encoded);
        // All 256 prefix tags, truncated lengths, and invalid string bytes.
        let tag=i as u8;
        let mut broken=vec![tag];
        if tag==2 {broken.extend_from_slice(&[1,0,0,0,255]);}
        if !matches!(tag,3|4) {
            assert_eq!(k::cli_format_value(&broken,&mut stack,&mut dst).unwrap(),-2,"invalid {broken:?}");
            assert_eq!(k::cli_assert_compare(&broken,&[]).unwrap(),5,"invalid {broken:?}");
            assert_eq!(k::cli_eval_asserts(&broken,&[],&mut stack,&mut dst).unwrap(),-2,"invalid {broken:?}");
            assert!(!k::cli_value_is_finite(&broken).unwrap());
        }
        if i%31==0 {
            let cap=r as usize%value_text.len();
            assert_eq!(k::cli_format_value(&encoded,&mut stack,&mut dst[..cap]).unwrap(),-1,"capacity {i} {a:?}");
            short+=1;
        }
        if i%31==0 {check_chain(&pairs[(i/31)%pairs.len()],&mut words,&mut dst);}
        let pattern=format!("/p{}/:slug",r%997);
        let slug=valid.unwrap_or("");
        let actual=if valid.is_none() {6} else {segment(&bytes)};
        assert!(k::cli_page_begin(&mut words).unwrap());
        let result=k::cli_eval_route_pages(2,7,0,pattern.as_bytes(),&bytes,b"",&mut words,&mut dst).unwrap();
        assert_eq!(result,actual,"page {i} {pattern} {bytes:?}");
        let idx=(r%4096) as usize;
        let msg=if result==0 {
            let canon=exact_route::canonical(&substitute_single_param(&pattern,&exact_route::encode_route_segment(slug).unwrap()));
            let key=folded(&canon);
            assert_eq!(words[5] as usize,267+key.len(),"path {i} {slug:?} {canon}");
            assert!(words[267..267+key.len()].iter().copied().eq(key.bytes().map(u32::from)),"fold {i} {slug:?} {canon}");
            assert_eq!(k::cli_eval_route_pages(2,7,0,pattern.as_bytes(),&bytes,b"",&mut words,&mut dst).unwrap(),16);
            assert_eq!(&dst[..words[4] as usize],canon.as_bytes());
            let text=format!("`pages=` on route `x` contains duplicate or case-colliding segment {slug:?} (`{canon}`)");
            (16,canon,text)
        } else {
            let msg=validate_segment(slug).unwrap_err();
            let text=format!(include_str!("element.fmt"),"x",idx=idx,raw=slug,msg=msg);
            (segment(slug.as_bytes()),String::new(),text)
        };
        let n=k::cli_page_error(msg.0,idx as u32,b"x",slug.as_bytes(),msg.1.as_bytes(),b"",b"",b"",&mut dst).unwrap();
        check_text(n,&dst,&msg.2,"page error",i,&bytes);
        let mut ctl=[0;17];
        let mut send=|op,tag,n,txt:&[u8]|k::cli_pages_step(op,tag,n,0,1,b"x",b"x",pattern.as_bytes(),txt,b"",&mut ctl,&mut words,&mut dst).unwrap();
        assert_eq!(send(0,0,0,b""),1);
        assert_eq!(send(1,1,1,b""),2);
        assert_eq!(send(2,0,0,b""),4);
        assert_eq!(send(4,0,1,b""),5);
        assert_eq!(send(5,0,0,b""),7);
        let outcome=send(7,0,0,slug.as_bytes());
        if result==0 {
            assert_eq!(outcome,8,"publish {i} {slug:?}");
            assert_eq!(send(8,0,0,b""),9);
            assert_eq!(send(9,0,0,b""),100);
            assert_eq!(ctl[16],1);
        } else {
            assert_eq!(outcome,10,"reject {i} {slug:?}");
            assert_eq!(send(10,0,0,b""),101);
            assert_eq!(ctl[9],0);
        }
        let id=if result==0 {"route-pages-duplicate"} else {"route-pages-invalid-segment"};
        let expected=format!("routes\0{id}\0{}",msg.2);
        let n=k::cli_pages_diagnostic(msg.0,idx as u32,1,b"x",slug.as_bytes(),msg.1.as_bytes(),b"",b"",b"",b"",&mut dst).unwrap();
        check_text(n,&dst,&expected,"page diagnostic",i,&bytes);
        let total=(r%16386) as u32;
        let count=(g.next()%4099) as u32;
        let expected=if count>MAX_STATIC_PAGES_PER_ROUTE as u32 {(1u64<<32)+total as u64}
          else if total+count>MAX_STATIC_PAGES_TOTAL as u32 {(2u64<<32)+MAX_STATIC_PAGES_TOTAL as u64+1}
          else {(total+count) as u64};
        assert_eq!(k::cli_page_credit(total,count).unwrap(),expected);
        let turns=i as u32%66;
        assert_eq!(k::cli_eval_scenarios(turns,true).unwrap(),if turns>=MAX_ASSERT_TURNS as u32 {u32::MAX} else {turns+1});
        assert!(k::cli_scenario_begin(2,&[0,1],&mut slot_state).unwrap());
        assert_eq!(k::cli_scenario_store(0,&mut slot_state).unwrap(),2);
        assert_eq!(k::cli_scenario_read(1,&slot_state).unwrap(),1);
        let n=special(i,r); let old=if n.is_finite(){n}else{0.0};
        reference.slots[0]=Value::Number(old);
        reference.act("act",vec![]).unwrap();
        bank.put(0,&Value::Number(old));
        bank.put(1,&Value::Unit);
        bank.put(2,&Value::Number(20.0));
        bank.put(3,&bank.get(k::cli_scenario_read(0,&slot_state).unwrap()).unwrap());
        assert_eq!(k::cli_scenario_store(1,&mut slot_state).unwrap(),3);
        assert_eq!(k::cli_scenario_resume(true,&mut slot_state).unwrap(),1);
        // Replay the same VM stores through the published scenario cells.
        if i%256==0 || i<128 {
            shared_cases(i,r,span);
            provenance_cases(i,r,span);
            let plan=[0,u32::MAX,0,1,u32::MAX,1];
            let mut state=[0;10];
            let mut answer=[0;4];
            for (op,key,expected) in [(0,0,u32::MAX),(8,0,u32::MAX),(9,0,u32::MAX),
                (11,0,u32::MAX),(7,1,u32::MAX),(6,0,2),(1,0,0),(6,1,3),
                (14,0,2),(8,0,u32::MAX),(9,0,u32::MAX),(11,0,u32::MAX)] {
                assert!(k::cli_machine(op,2,key,1,r,true,&plan,&[0,1],&mut state,&mut answer).unwrap());
                assert_eq!(answer,[0,key as u64,expected as u64,r]);
            }
            let copy=bank.snapshot(&state[2..]);
            for (j,key) in ["a","out"].iter().enumerate() {
                assert_eq!(prefix(&copy.get(j as u32).unwrap()),prefix(reference.slot(key).unwrap()));
            }
            let mut row=[0;6];
            let code=(r%11+1) as u32;
            assert!(k::cli_report(0,code,i as u32,index,1,&mut row).unwrap());
            let want=match code {1=>3,3|5|7|8=>2,_=>4};
            assert_eq!(row,[1,want,index,i as u32,u32::MAX,0]);
        }
        let after=bank.snapshot(&slot_state);
        for (j,key) in ["a","out"].iter().enumerate() {
            assert_eq!(prefix(&after.get(j as u32).unwrap()),prefix(reference.slot(key).unwrap()),
                "snapshot {i} {key} {:x}",old.to_bits());
        }
        assert_eq!(k::cli_scenario_read(0,&slot_state).unwrap(),2);
        let ok=r&1==1;
        assert_eq!(k::cli_scenario_resume(ok,&mut slot_state).unwrap(),if ok {2} else {3});
        assert_eq!(k::cli_scenario_read(0,&slot_state).unwrap(),if ok {2} else {0});
        let p=&mut pv.names.vnext_mut().previews[0];
        p.name=s.clone();
        p.options[1].name=if r%3==0 {"width".into()} else {s.clone()};
        p.options[0].value=Expr::Number(special(i,g.next()),span);
        p.options[1].value=Expr::Str(s.clone(),span);
        p.options[2].value=Expr::Bool(ok,span);
        let (rows,text)=preview_input(&pv);
        let expected=contract::previews_json(&pv).to_string();
        check_text(k::cli_previews_json(&rows,&text,&mut stack,&mut dst).unwrap(),&dst,&expected,"preview",i,&rows);
        let c=&mut graph.components[0];
        let label=if i%3==0 {"pages"} else {&s};
        let external=r&1!=0;
        let mut attributes=Vec::new();
        let mut labels=String::new();
        let mut pure=Vec::new();
        let mut last=None;
        for (row,key,external) in [(0,label,external),(0,"pages",false),(1,s.as_str(),false),(2,"pages",external)] {
            if key=="pages" && last!=Some(row) {
                last=Some(row);
                if !external {pure.push((attributes.len()/4) as u32);}
            }
            attributes.extend([row,labels.len() as u32,key.len() as u32,u32::from(external)]);
            labels.push_str(key);
        }
        let mut selected=[0;4];
        let n=k::cl_compile_route_pages_plan(labels.as_bytes(),&attributes,&mut selected).unwrap();
        assert_eq!(n as usize,pure.len(),"attributes {labels:?} {attributes:?}");
        assert_eq!(&selected[..n as usize],pure.as_slice(),"selection {labels:?} {attributes:?}");
        label_case(i,r);
        let mode=(i%3) as u32;
        let owner=format!("C{}",r%313);
        let query=match i%8 {
            0=>s.clone(),1=>owner.clone(),2=>format!("{owner}.{s}"),3=>format!("{owner}/{s}"),
            4=>format!("{owner}.{s}x"),5=>format!("{owner}x{s}"),6=>format!("{owner}-{s}"),
            _=>format!("{owner}{}{s}",(r%128) as u8 as char)
        };
        let expected=match mode {
            0=>query==s,
            1=>query==s || query==format!("{owner}.{s}"),
            _=>query==owner || query==format!("{owner}.{s}")
        };
        assert_eq!(k::cli_why_select(mode,owner.as_bytes(),s.as_bytes(),query.as_bytes()).unwrap(),
                   expected as u32,"select {mode} {owner:?} {s:?} {query:?}");
        let list=[s.as_str(),"x","x","",query.as_str(),s.as_str(),"x","λ"];
        let link_name=if i%2==0 {"x"} else {query.as_str()};
        let (names,ends,order,span_ids)=links(&list[..(i%9)],link_name);
        let mut ids=vec![u32::MAX;ends.len()];
        assert!(k::cli_link_index(names.as_bytes(),&ends,&mut ids).unwrap());
        assert_eq!(ids,order,"link order {i} {list:?}");
        assert_eq!(k::cli_link_query(names.as_bytes(),&ends,&ids,link_name.as_bytes()).unwrap(),
                    span_ids,"link range {i} {list:?} {link_name:?}");
        assert!(!k::cli_link_index(&[0xff],&[1],&mut [0]).unwrap());
        let expr=Expr::Call(s.clone(),vec![Expr::Ident(owner,span),Expr::Number(1.,span),
                         Expr::Call(query,vec![Expr::Ident(s.clone(),span)],span)],span);
        let events=reference_events(&expr);
        let want=expected_refs(&expr);
        let len=k::cli_why_refs(&events,&mut stack,&mut dst).unwrap();
        assert_eq!(len,want.len() as i64,"refs size {events:?}");
        assert_eq!(&dst[..want.len()],&want,"refs {events:?}");
        let bad=[i as u8,0,0,0,0];
        let n=k::cli_why_refs(&bad,&mut stack,&mut dst).unwrap();
        assert_eq!(n,match bad[0] {0=>0,1|2=>4,_=>-2},"tag {bad:?}");
        let names=["a","b","d","other"];
        c.name=format!("A{r}");
        c.derives[0].expr=Expr::Ident(names[(r%4) as usize].into(),span);
        c.derives[1].expr=Expr::Ident(names[((r>>2)%4) as usize].into(),span);
        let target=names[((r>>4)%4) as usize];
        let injectors=BTreeMap::from([("key".to_string(),vec![format!("C{}",r%99),"Z".into()])]);
        let edges=reader_edges(c,target,&injectors);
        let expected=component_blast_radius(c,target,&injectors).iter().map(|n|format!("{n}\0")).collect::<String>();
        check_text(k::cli_why_blast(c.name.as_bytes(),target.as_bytes(),&edges,&mut seen,&mut key,&mut dst).unwrap(),&dst,&expected,"readers",i,&edges);
    }
    println!("seed {SEED:016x} generated {count} short {short}");
}
