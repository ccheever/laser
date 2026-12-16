// Compile the staged adapter and the original crate into the same process.
#![allow(dead_code)]
extern crate alloc;
use exact_text::{bidi, items as original, whitespace as stock};
use exact_layout::{TextStyle, WhiteSpace::*, NodeKey, Direction, LayoutUnit};
use std::borrow::Cow;
#[macro_use]
#[path="adapter/work.rs"] mod work;
#[path="adapter/items.rs"] mod items;
#[path="adapter/whitespace.rs"] mod flow;

fn step(s: &mut u64) -> usize {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s as usize
}

include!("audit_cases.rs");
include!("audit.rs");
include!("graphs.rs");

fn case(s: &str, n: usize) {
    let a = stock::collapse_normal(s);
    let split = flow::collapse_windows(s,4+n%23);
    assert_eq!(a,split);
    assert_eq!(matches!(a,Cow::Borrowed(_)),matches!(split,Cow::Borrowed(_)));
    let b = flow::collapse_normal(s);
    assert_eq!(a, b);
    assert_eq!(matches!(a,Cow::Borrowed(_)),matches!(b,Cow::Borrowed(_)));
    let styles = [TextStyle {
        white_space: [Normal, Nowrap, Pre, PreWrap, PreLine, BreakSpaces][n%6],
        ..Default::default()
    }, TextStyle::default()];
    let mut a = original::Items::default();
    let mut b = items::Items::default();
    let depth = if n%31==0 { n%5 } else { 0 };
    let key = |i| NodeKey {index:i as u32,generation:1};
    macro_rules! compose {
        ($v:ident,$m:ident) => {{
            use $m::ItemKind::*;
            for i in 0..depth {
                $v.push(InlineBoxStart {node:key(i),direction:Direction::Ltr,continuation:false,
                    padding_start:LayoutUnit::ZERO,border_start:LayoutUnit::ZERO,margin_start:LayoutUnit::ZERO,
                    vertical_align:Default::default(),paint_only:i%2==0},i..i,0);
            }
            $v.push_text(s, if n%7==0 { 100 } else { 0 },n%2);
            if n%13==0 {
                $v.push(AtomicInline {node:key(depth),width:LayoutUnit::from_raw(15),
                    height:LayoutUnit::from_raw(11),baseline:LayoutUnit::from_raw(-3),
                    vertical_align:Default::default(),out_of_flow:n%3==0},0..1,0);
            }
            if n%5==0 { $v.push_text(" \t",2,0); }
            for i in (0..depth).rev() {
                $v.push(InlineBoxEnd {node:key(i),padding_end:LayoutUnit::ZERO,
                    border_end:LayoutUnit::ZERO,margin_end:LayoutUnit::ZERO},i..i,0);
            }
        }};
    }
    compose!(a, original);
    compose!(b, items);
    assert_eq!(a.text(), b.text());
    assert_eq!(a.items().len(),b.items().len());
    for (l,r) in a.items().iter().zip(b.items()) {
        assert_eq!((&l.bytes,&l.source,l.style),(&r.bytes,&r.source,r.style));
        assert_eq!(format!("{:?}",l.kind),format!("{:?}",r.kind));
    }
    compare_flow(&a,&b,&styles,n);
    graph(n,&styles);
}

fn compare_flow(a:&original::Items,b:&items::Items,styles:&[TextStyle],n:usize) {
    let at=n%(a.text().len()+1);
    assert_eq!(a.utf16_offset(at),b.utf16_offset(at));
    let a=stock::phase_one(&a,&styles);
    let b=flow::phase_one(&b,&styles);
    assert_eq!(a.text,b.text);
    assert_eq!(a.cells.len(),b.cells.len());
    assert_eq!(a.index(at),b.index(at));
    assert_eq!(a.styles_valid(&styles),b.styles_valid(&styles));
    for (i,(l,r)) in a.cells.iter().zip(&b.cells).enumerate() {
        assert_eq!((l.byte(),l.ch(),a.source(i),a.style(i)),(r.byte(),r.ch(),b.source(i),b.style(i)));
        assert_eq!(format!("{:?}",a.cell_kind(i)),format!("{:?}",b.cell_kind(i)));
    }
    assert_eq!(format!("{:?}",a.edges),format!("{:?}",b.edges));
}

fn main() {
    thread_local! {
        static INPUT: std::cell::RefCell<(usize,u64,String)> = Default::default();
    }
    std::panic::set_hook(Box::new(|err| {
        INPUT.with(|input| eprintln!("first mismatch (case, seed, input) {:?} {err}",input.borrow()));
    }));
    for text in ["", "x", " a", "a ", "a b", "🦀", "文🦀"] {
        let a=stock::phase_one(&original::Items::plain(text),&[]);
        let b=flow::phase_one(&items::Items::plain(text),&[]);
        assert_eq!(a.text,b.text);
        assert_eq!(a.cells.len(),b.cells.len());
        for (i,(x,y)) in a.cells.iter().zip(&b.cells).enumerate() {
            assert_eq!((x.byte(),x.ch(),a.source(i)),(y.byte(),y.ch(),b.source(i)));
        }
    }
    if std::env::args().nth(1).as_deref()==Some("large") {return large();}
    let audits=audit_cases(None);
    let extra=extra_inputs();
    let mut seed=0xf10a_77e1_0123_4567;
    let tokens=["","a","b"," ","  ","\t","\r","\n","\r\n","\u{b}","\u{c}","\u{85}","\u{ad}",
        "\u{2028}","\u{2029}","\u{2067}","\u{2069}","\u{200b}","\u{200e}","\u{61c}","\u{202e}",
        "\u{2060}","\u{a0}","\u{10000}","\u{800}","文","🦀","\0","\u{10ffff}"];
    let mut valid=0;
    let mut invalid=0;
    let target=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    for n in 0..target {
        let mut text=String::new();
        for _ in 0..step(&mut seed)%10 { text.push_str(tokens[step(&mut seed)%tokens.len()]); }
        if n%16384==0 {text.push_str(&"x".repeat(1025));}
        INPUT.with(|input| *input.borrow_mut()=(n,seed,text.clone()));
        case(&text,n);
        valid+=1;
        let mut raw=text.into_bytes();
        let byte=(n%256) as u8;
        raw.push(byte);
        if std::str::from_utf8(&raw).is_ok() { raw.push(0xff); }
        assert!(std::str::from_utf8(&raw).is_err());
        let mut window=paragraph_k::host::Session::new(1).unwrap();
        window.create(0).unwrap();
        assert_eq!(window.window(0,&raw,raw.len() as u64,&mut [],&mut [0;2]).unwrap(),-1,
                   "{n} {raw:?}");
        let mut dst=vec![0;raw.len()];
        assert_eq!(engine_k::te_collapse_normal(&raw,&mut dst).unwrap(),-1,"{n} {raw:?}");
        let mut at=0;
        loop {
            let row=engine_k::te_items_push_text(&raw,at,0,0).unwrap();
            if row.kind==u32::MAX {break;}
            assert!(row.end>at && (row.end as usize)<raw.len(),"{n} {raw:?}");
            at=row.end;
        }
        invalid+=1;
    }
    println!("{valid} {invalid} {extra} {audits}");
}

fn extra_inputs() -> usize {
    use exact_layout::{VerticalAlign::*, LengthValue::*, CalcId, SizeKeyword::*};
    let mut values=vec![Baseline, Sub, Super, Top, TextTop, Middle, Bottom, TextBottom, Length(Auto),
        Length(Calc(CalcId(u32::MAX))), Length(AuthoredPercent("-12.0305e2".parse().unwrap()))];
    for k in [MinContent,MaxContent,FitContent,Stretch,Content] { values.push(Length(Keyword(k))); }
    let mut seed=0x8629c50c32312;
    for bits in [0u32,1,0x80000000,0xff800000,0x7f800000,0x7fc12345,0xffa00001].into_iter()
        .chain((0..1024).map(|_|step(&mut seed) as u32)) {
        values.push(Length(Px(f32::from_bits(bits))));
        values.push(Length(Percent(f32::from_bits(bits))));
    }
    let bits=|a| match a {
        Length(Px(x)) | Length(Percent(x)) => Some(x.to_bits()), _=>None
    };
    let node=NodeKey {index:u32::MAX,generation:27};
    let unit=LayoutUnit::from_raw;
    let mut count=0;
    for align in values {
        let mut a=original::Items::default();
        let mut b=items::Items::default();
        macro_rules! fill {
            ($v:ident,$m:ident) => {{
                use $m::ItemKind::*;
                $v.push(InlineBoxStart {node,direction:Direction::Rtl,continuation:true,
                    padding_start:unit(i32::MIN),border_start:unit(-5),margin_start:unit(i32::MAX),
                    vertical_align:align,paint_only:true},0..0,0);
                $v.push(AtomicInline {node,width:unit(-1),height:unit(27),baseline:unit(-31),
                    vertical_align:align,out_of_flow:true},0..1,0);
                $v.push(InlineBoxEnd {node,padding_end:unit(-17),border_end:unit(23),margin_end:unit(-99)},1..1,0);
                $v.push_text("a\n\t中",u32::MAX as usize-1,usize::MAX);
                $v.push(Tab,usize::MAX..3,usize::MAX);
            }};
        }
        fill!(a,original);
        fill!(b,items);
        let copy=b.clone();
        assert_eq!(a.text(),copy.text());
        assert_eq!(a.items().len(),b.items().len());
        assert_eq!(format!("{:?}",a.items()),format!("{:?}",b.items()));
        assert_eq!(format!("{:?}",a.items()),format!("{:?}",copy.items()));
        for (l,r) in a.items().iter().zip(b.items()) {
            macro_rules! alignment {
                ($v:ident,$m:ident) => {{
                    use $m::ItemKind::*;
                    match $v.kind {
                        InlineBoxStart {vertical_align,..}|AtomicInline {vertical_align,..} => bits(vertical_align),
                        _=>None
                    }
                }};
            }
            assert_eq!(alignment!(l,original),alignment!(r,items),"{count}");
        }
        count+=1;
    }
    count
}
