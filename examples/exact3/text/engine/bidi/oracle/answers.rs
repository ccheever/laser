#[test]
fn te_direct_breaks(){
    use exact_layout::{DeterministicShaper,TextStyle,UnicodeBidi,Direction};
    let mut shaper=DeterministicShaper::default();
    let config=linebreak::CssLineBreakConfig::from(&TextStyle::default());
    assert_eq!(config.white_space,TextStyle::default().white_space);
    let breaks=linebreak::css_breaks("x กข",config,&mut shaper);
    assert_eq!(breaks.last().unwrap().byte,8);
    assert_eq!(bidi::controls(UnicodeBidi::Isolate,Direction::Rtl),("\u{2067}","\u{2069}"));
    let mut p=bidi::resolve("abc",Some(0));
    assert_eq!(p.base,0);
    assert_eq!(p.levels,[Some(0);3]);
    assert_eq!(p.level(1),Some(0));
    assert_eq!(p.checkpoints[0].byte,1);
    assert!(p.checkpoints[0].compatible(&p.checkpoints[1]));
    assert_eq!(p.line(0..3).order,[0,1,2]);
    p.compact(false,true);
    assert!(p.original.is_empty() && p.classes.is_empty() && p.levels.is_empty() && p.checkpoints.is_empty());
}
