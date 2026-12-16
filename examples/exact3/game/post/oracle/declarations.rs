// The test module supplies the actual types and their step arrays.
include!(concat!(env!("RUST_TREE"), "/game/post/tests/declaration.rs"));

fn case<E: Effect>() {
    let steps = E::STEPS.unwrap().steps;
    let result = std::panic::catch_unwind(|| Post::new().effect::<E>());
    let reason = match result {
        Ok(_) => 0,
        Err(error) => {
            let text = error.downcast_ref::<String>().unwrap();
            assert!(text.contains(E::NAME));
            if text.contains("at most 4 textures") {
                1
            } else if text.contains("more than once") {
                2
            } else if text.contains("without setting") {
                3
            } else if text.contains("filtered: false") {
                4
            } else if text.contains("at least one step must read") {
                5
            } else if text.contains("chain output") {
                6
            } else {
                panic!("{text}");
            }
        }
    };
    assert!(steps.len() <= 1);
    let (count, depths, filtered, target, level) = match steps.first() {
        None => (0,0,false,true,0),
        Some(s) => {
            let r=s.reads[0];
            let d=r.iter().filter(|&&n|n=="post.depth").count();
            for alt in s.reads {
                assert_eq!(alt.len(),r.len());
                assert_eq!(alt.iter().filter(|&&n|n=="post.depth").count(),d);
            }
            (r.len(),d,s.filtered,s.target.is_some(),s.level)
        }
    };
    println!("declarations {count} {depths} {} {} {} {level} {reason}", E::DEPTH as u32,filtered as u32,target as u32);
}

pub fn record() {
    let save=std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    case::<Empty>();
    case::<ScratchOnly>();
    case::<DepthFlagMissingRead>();
    case::<DepthReadMissingFlag>();
    case::<DepthFilteredStep>();
    case::<TooManyReads>();
    case::<ValidDepthSteps>();
    std::panic::set_hook(save);
}
