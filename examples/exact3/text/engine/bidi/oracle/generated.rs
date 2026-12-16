// This module and the two stock modules exist only in the separate comparison build.
use crate::{bidi as k, reference as r, linebreak::{self as css, reference as stock}};
use exact_layout::*;
use exact_text_tables::BidiClass::{L,R,AL};
use std::ops::Range;

struct Words(Vec<usize>, usize);
impl Shaper for Words {
    fn shape(&mut self, _: &ShapeRequest<'_>) -> ShapedRun { unreachable!() }
    fn metrics(&mut self, _: FontId) -> FontMetrics { unreachable!() }
    fn fallback(&mut self, _: &str, _: &FontStyle, _: Lang) -> Vec<(Range<usize>, FontId)> { unreachable!() }
    fn capabilities(&self) -> ShaperCapabilities { unreachable!() }
    fn word_boundaries(&mut self, _: &str, _: Lang) -> Option<Segmentation> {
        self.1 += 1;
        Some(Segmentation {boundaries:self.0.clone(), provider:"generated".into(), version:"1".into()})
    }
}

fn compare(x:&k::Paragraph,y:&r::Paragraph) {
    assert_eq!((x.base,&x.original,&x.classes,&x.levels),(y.base,&y.original,&y.classes,&y.levels));
    assert_eq!(x.checkpoints.len(),y.checkpoints.len());
    for (a,b) in x.checkpoints.iter().zip(&y.checkpoints) {
        assert_eq!((a.byte,a.base,a.strong,a.level,a.resolved),(b.byte,b.base,b.strong,b.level,b.resolved));
    }
}

fn breaks(x: Vec<css::CssBreak>,y: Vec<stock::CssBreak>) {
    assert_eq!(x.len(),y.len(),"{x:?} {y:?}");
    for (a,b) in x.iter().zip(&y) {
        assert_eq!((a.byte,a.kind as u32,a.state,a.after_lookahead),
                   (b.byte,b.kind as u32,b.state,b.after_lookahead));
    }
}

fn case(s:&str, i:usize) {
    let base=[None,Some(0),Some(1)][i%3];
    let x=k::resolve(s,base);
    let y=r::resolve(s,base);
    compare(&x,&y);
    let n=y.levels.len();
    let start=(i/37)%(1+n);
    let end=n-(i/7)%(1+n-start);
    let a=x.line(start..end);
    let b=y.line(start..end);
    assert_eq!((a.levels,a.order),(b.levels,b.order));
    let a=x.line_with_base(0..n,(i%2) as u8);
    let b=y.line_with_base(0..n,(i%2) as u8);
    assert_eq!((a.levels,a.order),(b.levels,b.order));
    let strong=[L,R,AL][(i/3)%3];
    let base=(i%2) as u8;
    let a=k::Checkpoint{byte:0,base,strong,level:base,resolved:strong};
    let b=r::Checkpoint{byte:0,base,strong,level:base,resolved:strong};
    compare(&k::resume(s,&a),&r::resume(s,&b));
    let white_space=[WhiteSpace::Normal,WhiteSpace::Nowrap,WhiteSpace::Pre,WhiteSpace::PreLine,
                     WhiteSpace::BreakSpaces,WhiteSpace::PreWrap][(i/5)%6];
    let line_break=[LineBreak::Auto,LineBreak::Loose,LineBreak::Normal,LineBreak::Strict,LineBreak::Anywhere][i%5];
    let word_break=[WordBreak::Normal,WordBreak::BreakAll,WordBreak::KeepAll,WordBreak::BreakWord][i/30%4];
    let overflow_wrap=if i/120%2==1 {OverflowWrap::Anywhere} else {OverflowWrap::Normal};
    let c=css::CssLineBreakConfig{white_space,line_break,word_break,overflow_wrap,..Default::default()};
    let d=stock::CssLineBreakConfig{white_space,line_break,word_break,overflow_wrap,..Default::default()};
    let mut words:Vec<_>=s.char_indices().map(|x|x.0).step_by(1+i%4).collect();
    match i%7 {0=>words.reverse(),1=>words.push(usize::MAX),2=>words.clear(),_=>()}
    breaks(css::tailored(s,c,&words),stock::tailored(s,d,&words));
    let mut w=Words(words,0);
    let a=css::css_breaks(s,c,&mut w);
    let calls=w.1;
    w.1=0;
    breaks(a,stock::css_breaks(s,d,&mut w));
    assert_eq!(calls,w.1);
    use crate::{items::{Flow,ItemKind},work::{finish,Work}};
    let mut flow=Flow::default();
    for (pos,ch) in s.chars().enumerate() {
        let (ch,kind)=match ch {
            '\0'=>('\u{2060}',ItemKind::EmptyInline{decorated:false}),
            '$'=>('\u{fffc}',ItemKind::AtomicInline{node:NodeKey::default(),width:LayoutUnit::ZERO,
                height:LayoutUnit::ZERO,baseline:LayoutUnit::ZERO,vertical_align:VerticalAlign::Baseline,out_of_flow:true}),
            '\n'=>(ch,ItemKind::ForcedBreak),
            '\t'=>(ch,ItemKind::Tab),
            _=>(ch,ItemKind::Text)
        };
        flow.push_raw(ch,2*pos..2*pos+1,(pos/3)%2,kind);
    }
    flow.finish_indices();
    let styles=[TextStyle{white_space,line_break,word_break,overflow_wrap,..Default::default()},
        TextStyle{lang:Lang(9),..Default::default()}];
    let clusters=crate::grapheme::boundaries(&flow.text);
    let flags=[i&1!=0,i&2!=0,i&4!=0,i&8!=0,i&16!=0];
    let mut w=Words(if i%3==0 {vec![]}else{vec![0,1,3]},0);
    let mut ka=Work::default();
    ka.can_wait_for_shaping=true;
    ka.steps=i as u8;
    let mut rb=Work::default();
    rb.can_wait_for_shaping=true;
    rb.steps=ka.steps;
    let (a,sa)=finish(css::for_flow(&flow,&styles,&mut w,&clusters,Default::default(),flags,&mut ka));
    let calls=w.1;
    w.1=0;
    let (b,sb)=finish(stock::for_flow(&flow,&styles,&mut w,&clusters,Default::default(),flags,&mut rb));
    assert_eq!((calls,sa,ka.steps),(w.1,sb,rb.steps));
    breaks(a,b);

}

#[test]
fn te_generated() {
    let mut state=0x23456789abcdef01u64;
    let mut next=||{state^=state<<13; state^=state>>7; state^=state<<17; state};
    let parts=["a","2","א","غ","١","$"," ","\u{ad}","\t","\n","\r\n","\u{301}","\u{200d}","\u{202c}",
        "\u{202a}","\u{202b}","\u{202d}","\u{202e}","\u{2066}","\u{2067}","\u{2068}","\u{2069}",
        "(",")","[","]","\u{2329}","〉",",","%","/","-","漢","ぁ","〜","กข","👩‍💻","🇦🇧","!","\0",
        "١-3","a\nב","\u{2068}(א)\u{2069}","\u{2029}","\u{2028}","\u{10ffff}","\u{feff}"];
    let mut done=0;
    for i in 0..1_000_000 {
        let mut text=String::new();
        if i%65536==0 {text.push_str(&"\u{2067}".repeat(126));text.push_str(&")".repeat(64));}
        if i%65536==1 {text.push_str(&"(".repeat(64));text.push_str(&"a".repeat(257));}
        for _ in 0..next()%13 {
            let raw=next();
            if raw%13==0 {text.push(char::from_u32((raw%0x110000) as u32).unwrap_or('�'));}
            else {text.push_str(parts[raw as usize%parts.len()]);}
        }
        if std::panic::catch_unwind(||case(&text,i)).is_err() {
            panic!("first differing case {i} input {text:?}");
        }
        done+=1;
    }
    println!("TE_GENERATED {done}");
}

#[test]
fn te_limits() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    #[cfg(target_pointer_width="64")]
    for first in [u32::MAX as usize-1, u32::MAX as usize, 1usize<<32, usize::MAX-3] {
        let range=first..first+3;
        let b=r::resolve("",None).line(range.clone());
        let a=k::resolve("",None).line(range);
        assert_eq!((a.levels,a.order),(b.levels,b.order));
    }
    let joined=format!("{}\u{2067}\n\u{2067}\n\u{2069}\u{2069}","\u{202b}".repeat(63));
    let mut x=crate::work::Work::default();
    x.can_wait_for_shaping=true;
    let mut y=crate::work::Work::default();
    y.can_wait_for_shaping=true;
    let a=crate::work::finish(k::resolve_steps(&joined,Some(0),None,false,false,&mut x));
    let b=crate::work::finish(r::resolve_steps(&joined,Some(0),None,false,false,&mut y));
    compare(&a,&b);
    assert_eq!((x.steps,y.steps),(164,164));
    for suffix in ["a é","a א","\u{2066}z\u{2069}א"] {
        let text=format!("{}({suffix})z","a".repeat((1<<20)-2));
        for (base,checkpoints,compact) in [(Some(0),true,false),(None,false,true)] {
            let mut x=crate::work::Work::default();
            x.can_wait_for_shaping=true;
            let mut y=crate::work::Work::default();
            y.can_wait_for_shaping=true;
            let a=crate::work::finish(k::resolve_steps(&text,base,None,checkpoints,compact,&mut x));
            let b=crate::work::finish(r::resolve_steps(&text,base,None,checkpoints,compact,&mut y));
            compare(&a,&b);
            assert_eq!(x.steps,y.steps);
        }
    }
    let text=format!("{}ก{}ข !>","x".repeat(65535),"\u{301}".repeat(65536));
    let mut a=Words(vec![65535],0);
    let mut b=Words(vec![65535],0);
    breaks(css::css_breaks(&text,Default::default(),&mut a),stock::css_breaks(&text,Default::default(),&mut b));
    assert_eq!((a.1,b.1),(1,1));
    for text in ["","abc","café","א","a\u{301}","\u{2068}"] {
        for base in [0,1,2,254,255] {
            let a=catch_unwind(||k::resolve(text,Some(base)));
            let b=catch_unwind(||r::resolve(text,Some(base)));
            assert_eq!(a.is_ok(),b.is_ok(),"{text:?} base {base}");
            if let (Ok(x),Ok(y))=(a,b) {compare(&x,&y);}
        }
    }
    for s in ["","a","a ","\u{ad}א\t"] {
        let x=k::resolve(s,None);
        let y=r::resolve(s,None);
        for base in [0,1,2,126,255] {
            for end in [0,y.levels.len(),y.levels.len()+1] {
                let a=catch_unwind(AssertUnwindSafe(||x.line_with_base(0..end,base)));
                let b=catch_unwind(AssertUnwindSafe(||y.line_with_base(0..end,base)));
                assert_eq!(a.is_ok(),b.is_ok(),"{s:?} base={base} end={end}");
                if let (Ok(a),Ok(b))=(a,b) {assert_eq!((a.levels,a.order),(b.levels,b.order));}
            }
        }
    }
}
