// One specialization for each entry and one with its Rust fallback.
// Keep these in one test binary so the large dependency graph builds
// once. No other entry is perturbed in any of these tests.
fn adapter<const OP:u32,const DISCARD:bool>()->String {
    let answer=crate::grouped::witness::answer(OP);
    if DISCARD {
        // The installed call (including its native trace) still ran.
        return crate::groups_reference::grouped::witness::answer(OP);
    }
    answer
}

fn check<const OP:u32,const DISCARD:bool>(){
    let expected=crate::groups_reference::grouped::witness::answer(OP);
    assert_eq!(adapter::<OP,DISCARD>(),expected,"wrong normal answer for {OP}");
    cl_ffi::change_answer(Some(OP));
    let changed=adapter::<OP,DISCARD>();
    let hits=cl_ffi::changed_calls();
    cl_ffi::change_answer(None);
    assert!(hits>0,"missing native reply for {OP}");
    assert!(changed!=expected,"discarded installed K answer {OP}");
}
