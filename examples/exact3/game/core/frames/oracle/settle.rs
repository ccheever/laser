// Dep::Row(0, i) is i and Dep::Before((0, t)) is 500+t.
// All keys have the same scope. The encoding preserves Ord on these inputs.
use exact_game_store::PreparedMap;
type Users = PreparedMap<u32, ()>;
fn replace(users: &mut Users, epoch: u64, n: u32, tick: u32) -> u64 {
    for old in users.keys().copied().collect::<Vec<_>>() {
        users.remove(epoch, &old);
    }
    for id in (0..n).chain([500+tick]) {
        users.stage_insert(epoch, id, ());
    }
    users.finish_inserts(epoch, None);
    users.contract(epoch, false);
    users.commit(epoch);
    users.settle();
    users.take_replayed()
}
fn main() {
    for n in [32,256] {
        let mut whole = Users::default();
        let initial = replace(&mut whole, 1, n, 5);
        let held = whole.clone();
        let replayed = replace(&mut whole, 2, n, 7);
        assert!(replayed>2);
        for (depart,arrive) in SEEDS {
            let mut seeded = held.clone();
            if depart { seeded.remove(2, &505); }
            if let Some(tick) = arrive { seeded.insert(2, 500+tick, ()); }
            seeded.commit(2);
            let equal = seeded.keys().eq(whole.keys());
            seeded.settle();
            let edits = seeded.take_replayed();
            assert!(!equal);
            assert_eq!(edits, u64::from(depart)+u64::from(arrive.is_some()));
            println!("{n} {initial} {replayed} {} {} {} {edits} {:?}",
                     u8::from(depart), arrive.unwrap_or(0), u8::from(equal),
                     seeded.keys().copied().collect::<Vec<_>>());
        }
    }
}
