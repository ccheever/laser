use exact_layout::*;
include!("tree.rs");
include!("refusal.rs");
fn main(){
    use LayoutRefusal::*;
    use LeafFailure::*;
    use UnitDiagnostic::*;
    let cases=[None,Some(UnsupportedWritingMode),Some(UnlinkedSolver("word\n\"wrap")),
        Some(UnsupportedSpace),Some(UnsupportedFragmentation("page")),Some(Busy),Some(UnknownNode),
        Some(MisplacedFlexItemKeywords),Some(GridTrackLimit{maximum:usize::MAX}),
        Some(InvalidLength(NanInput)),Some(InvalidLength(ZeroDenominator)),Some(InvalidLength(Saturated)),
        Some(InvalidLength(FactorClamped)),Some(InvalidLength(NeedsIntrinsicSize)),
        Some(Leaf(Unavailable)),Some(Leaf(InvalidReply)),Some(Leaf(HasChildren))];
    for v in cases {
        let (tag,code,s)=refusal_parts(v.as_ref());
        let mut buf=[0;320];
        let n=la_tree_state_nested(&mut buf,tag,&[code],s.as_bytes()).unwrap();
        assert_eq!(&buf[..n as usize],format!("{v:?}").as_bytes(),"{v:?}");
    }
    println!("{}",cases.len());
}
