pub use exact_game_web as web;
mod bindings {
    include!(env!("TINY_ABI"));
}
use bindings::ffi::gws_resume;

pub fn resume_live(session: &mut web::Session) -> u32 {
    let mut result = None;
    let mut failed = false;
    let mut poisoned = false;
    for completed in 0.. {
        match gws_resume(completed, failed, poisoned).unwrap() {
            3 => result = Some(session.shared().resume_live()),
            4 => {
                let done = result.take().unwrap();
                failed = done.is_err();
                poisoned = session.panicked();
                session.done(done);
            }
            status => return status,
        }
    }
    unreachable!()
}
#[macro_export]
macro_rules! export {
    () => {
        $crate::web::calls! {
            resume_live(s) -> u32 = $crate::resume_live(s);
        }
    };
}
