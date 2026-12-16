// The vector in serve retains order on removal, including tied deadlines.
// Check K storage under repeated admission, cancellation, and slot reuse.
include!("session.rs");

fn main() {
    let mut q = SesLaunchQueue::default();
    let mut rows = Vec::new();
    let mut waiting: Vec<(u64, u64, u32)> = Vec::new();
    let mut seed = 83_u64;
    let mut word = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 32
    };
    let mut admissions = 0;
    let mut removals = 0;
    for i in 0..100_000_u64 {
        if waiting.is_empty() || (word() & 1 == 1 && waiting.len() < 64) {
            let due = word() % 13;
            let seq = u64::MAX - i;
            let mut id = ses_launch_park(&mut q, &mut rows, seq, due).unwrap();
            if id == 0 {
                assert_eq!(waiting.len(), rows.len());
                rows.push(Default::default());
                id = ses_launch_park(&mut q, &mut rows, seq, due).unwrap();
            }
            assert_ne!(id, 0);
            waiting.push((seq, due, id));
            admissions += 1;
        } else {
            let index = word() as usize % waiting.len();
            let (_, _, id) = waiting.remove(index);
            assert!(ses_launch_take(&mut q, &mut rows, id).unwrap());
            assert!(!ses_launch_take(&mut q, &mut rows, id).unwrap());
            removals += 1;
        }
        let best = waiting.iter().min_by_key(|w| w.1).map_or(0, |w| w.2);
        assert_eq!(ses_launch_soonest(q, &rows).unwrap(), best);
        let mut prior = 0;
        let mut at = q.head;
        for &(seq, due, id) in &waiting {
            assert_eq!(at, id);
            let row = rows[(at - 1) as usize];
            assert_eq!((row.seq, row.due, row.prior, row.live), (seq, due, prior, 1));
            prior = at;
            at = row.next;
        }
        assert_eq!((prior, at), (q.tail, 0));
        let mut free = q.free;
        for _ in waiting.len()..rows.len() {
            let slot = rows[(free - 1) as usize];
            assert_eq!(slot.live, 0);
            free = slot.next;
        }
        assert_eq!(free, 0);
    }
    println!("{admissions} {removals} {}", rows.len());
}
