// Hand-written lists can declare an index the registration macro would
// never generate. The second list begins one slot above zero.
use exact_game_store::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
#[derive(Clone, Copy)]
struct End;
impl Component for End {
    const ID: u64 = 99;
    const INDEX: u32 = u32::MAX;
    const LIST: ListId = ListId(1);
    const CLASS: Class = Class::Derived;
    const LISTED: Listed = Listed::by_the_list_macro();
}

#[test]
fn overflow() {
    for prefix in 0..=2 {
        let kinds = (0..prefix).map(|_| Kind::derived::<End>(99, "End", 64)).collect();
        let s = Store::new(64, vec![(ListId(2), kinds), (End::LIST, vec![])]);
        let before = s.revision();
        let outcome = catch_unwind(AssertUnwindSafe(|| s.slot::<End>()));
        let reply = outcome.map_err(|msg| msg.downcast_ref::<String>().cloned()
            .or_else(|| msg.downcast_ref::<&str>().map(|s| s.to_string())).unwrap());
        println!("CHECK {prefix} {reply:?} {}", s.revision().0);
        assert_eq!(s.revision(),before);
    }
}
