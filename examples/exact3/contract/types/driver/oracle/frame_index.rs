// Both programs link the same harness with panic=abort. Distinguish the
// original bounds panic from a normal return, a signal or a K trap.
pub fn run(at: usize) {
    use crate::{Ref, Scope, Ty};
    let mut scope = Scope::default();
    scope.push(vec![]);
    std::panic::set_hook(Box::new(|info| {
        eprintln!("{}", info.payload_as_str().unwrap_or("non-string panic"));
        std::process::exit(86);
    }));
    scope.push_name_at(at, ("late".into(), Ref::Slot(7), Ty::String));
    println!("{:?}", scope.lookup("late"));
}
