// Model publication by the pinned SuitePlan storage type, including a
// second compile that completes after another launch published first.
include!("session.rs");
use std::cell::OnceCell;

fn main() {
    let mut seed = 391u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as u32
    };
    let mut saved = SesAppPlan::default();
    let mut stock = OnceCell::new();
    let mut counts = [0; 4];
    for i in 0..std::env::args().nth(1).unwrap().parse::<u64>().unwrap() {
        if next() % 7 == 0 {
            saved = Default::default();
            stock = OnceCell::new();
        }
        let mode = next() % 3;
        let mut f = ses_start_chosen(i, 1, 1, mode, 1, 1, 1).unwrap();
        let lookup = ses_launch_suite(&mut f, &mut saved).unwrap();
        if let Some(&(p, m)) = stock.get() {
            assert_eq!(lookup, 2, "{i}");
            assert_eq!((f.plan.plan, f.plan.source_map), (p, m), "{i}");
            assert_eq!(f.request.op, 7);
            counts[1] += 1;
            continue;
        }
        assert_eq!(lookup, 1);
        assert_eq!(f.request.op, if mode == 2 { 4 } else { 3 });
        let mut completion = SesCompletion {
            session: i,
            epoch: 1,
            serial: f.request.serial,
            resource: next() | 1,
            payload: next() | 1,
            ..Default::default()
        };
        if next() % 4 == 0 {
            completion.status = 2;
            assert!(ses_launch_resume(&mut f, &completion).unwrap());
            assert_eq!(f.request.op, 5);
            completion.status = 0;
            completion.serial += 1;
            completion.payload = 0;
            assert!(ses_launch_resume(&mut f, &completion).unwrap());
            assert_eq!(f.request.op, 7);
            assert_eq!(f.plan.tag, 1);
            assert_eq!(saved, Default::default());
            counts[2] += 1;
            continue;
        }
        assert!(ses_launch_resume(&mut f, &completion).unwrap());
        assert_eq!(f.request.op, 6);
        if next() % 3 == 0 {
            let mut other = f;
            other.plan.plan = next() | 1;
            other.plan.source_map = next() | 1;
            stock.set((other.plan.plan, other.plan.source_map)).unwrap();
            assert_eq!(ses_launch_suite(&mut other, &mut saved).unwrap(), 3);
        }
        let published = stock.set((completion.resource, completion.payload)).is_ok();
        let result = ses_launch_suite(&mut f, &mut saved).unwrap();
        assert_eq!(result, if published { 3 } else { 4 }, "{i}");
        assert_eq!((saved.plan, saved.source_map), *stock.get().unwrap());
        assert_eq!(
            (f.plan.plan, f.plan.source_map),
            (completion.resource, completion.payload)
        );
        assert_eq!(f.request.op, 7);
        counts[if published { 0 } else { 3 }] += 1;
    }
    println!("{} {} {} {}", counts[0], counts[1], counts[2], counts[3]);
}
