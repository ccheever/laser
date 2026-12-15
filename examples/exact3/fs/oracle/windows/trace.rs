// Test-only effect recorder for original cfg(windows) methods. Never linked
// with the adapter. Each row is an observed request, argument and completion.
use std::{cell::RefCell, io};
type Event = (u32, u32, u32);
thread_local! {
    static TRACE: RefCell<Vec<Event>> = RefCell::new(Vec::new());
    static SCRIPT: RefCell<Vec<u32>> = RefCell::new(Vec::new());
}
fn script(answers: &[u32]) {
    TRACE.with(|t| t.borrow_mut().clear());
    SCRIPT.with(|s| *s.borrow_mut() = answers.iter().copied().rev().collect());
}
fn effect(request: u32, argument: u32) -> u32 {
    let code = SCRIPT.with(|s| s.borrow_mut().pop().unwrap_or(0));
    TRACE.with(|t| t.borrow_mut().push((request, argument, code)));
    code
}
fn answer(code: u32) -> io::Result<()> {
    if code == 0 { Ok(()) } else { Err(io::Error::from_raw_os_error(code as i32)) }
}
fn emit(name: &str, id: usize, first: u32, args: &str, result: u32) {
    println!("pub fn test_efs_{name}_{id}() -> bool:");
    println!("\tvar s=EfsWinStep(request: {first}, error: 0, index: 0)");
    TRACE.with(|t| {
        let events = t.borrow();
        for (i,&(req,index,code)) in events.iter().enumerate() {
            let more = i+1 < events.len();
            println!("\tif s.request!={req} or s.index!={index}: return false");
            println!("\tif efs_{name}(edit s:, result: {code}{args})!={more}: return false");
        }
    });
    println!("\treturn s.request==0 and s.error=={result}\n");
}
