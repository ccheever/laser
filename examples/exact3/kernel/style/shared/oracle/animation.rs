use exact_kernel_style::timeline::{
    self, AnimationRange, AnimationTimeline, DragTimeline, TimelineName, TimelineScope,
    ViewTimelineInset,
};

fn parse(kind: usize, s: &str) -> Option<String> {
    Some(match kind {
        0 => DragTimeline::parse(s)?.css(),
        1 => AnimationTimeline::parse(s)?.css(),
        2 => TimelineScope::parse(s)?.css(),
        3 => TimelineName::parse(s)?.css(),
        4 => AnimationRange::parse(s)?.css(),
        5 => ViewTimelineInset::parse(s)?.css(),
        _ => unreachable!(),
    })
}

fn main() {
    let inputs = [
        ["--x", "--pan x", "none", "bad", "--x z"],
        [
            "auto",
            "view()",
            "-exact-clock( Pending-Work )",
            "--a",
            "clock()",
        ],
        ["none", "all", "--a,--b", "--a, --b, --c", "unbound"],
        ["none", "--one", "--a-b", "scroll()", "--"],
        ["normal", "entry 0% exit 100%", "40px 0px", "10 12", "no"],
        ["auto", "2px 4%", "5px 5px", "-10%", "one two"],
    ];
    assert!(!timeline::is_linked());
    for (i, group) in inputs.iter().enumerate() {
        assert!(group.iter().all(|s| parse(i, s).is_none()));
    }
    timeline::link();
    timeline::link();
    assert!(timeline::is_linked());
    for (i, group) in inputs.iter().enumerate() {
        for s in group {
            let css = parse(i, s);
            let ok = u8::from(css.is_some());
            print!("{i:02x}{ok:02x}{:02x}", s.len());
            for b in s.bytes().chain(css.as_deref().unwrap_or("").bytes()) {
                print!("{b:02x}");
            }
            println!();
        }
    }
}
