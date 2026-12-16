mod oracle {
    use std::sync::{Arc, Condvar, Mutex, MutexGuard};
    use std::time::{Duration, Instant};
    include!("original.rs");
    type Claim = ();
    #[derive(Clone, Copy)]
    struct DisplayUpdate {
        serial: u64,
    }
    struct CAFrameRateRange {
        minimum: f32,
        maximum: f32,
        preferred: f32,
    }
    mod ffi {
        pub type SendDrawable = ();
        #[derive(Default)]
        pub struct LinkThread { pub done: bool, pub bad: bool, pub joins:u32 }
        impl LinkThread {
            pub fn finished(&self) -> bool { self.done }
            pub fn resume(&self) -> Result<(),String> { Ok(()) }
            pub fn join(&mut self) -> Result<(),String> {
                self.joins+=1;
                if self.bad { Err("join".into()) } else { Ok(()) }
            }
        }
        pub fn host_time_ns() -> u64 {
            97
        }
    }
    impl Pending {
        fn matches(&self, _: [u32; 2]) -> Result<bool, String> {
            Ok(false)
        }
    }
    fn loan(n: u64) -> Pending {
        Pending {
            drawable: None,
            update: DisplayUpdate { serial: n },
        }
    }
    fn outcome(code: u32) -> Option<Result<(), String>> {
        match code { 0 => None, 1 => Some(Ok(())), _ => Some(Err("detach".into())) }
    }
    fn pacer(report: u32) -> Pacer {
        let shared = Arc::new(Shared::default());
        shared.slot().detached = outcome(report);
        Pacer { shared, link: ffi::LinkThread::default(), outcome: None }
    }
    fn lifecycle() {
        for metal in [false,true] {
            for ca in [false,true] {
                println!("gm_pacing_source(metal: {metal},ca: {ca})=={}",choose_source(metal,ca));
            }
        }
        for report in 0..3 {
            let reported = report != 0;
            let ok = report == 1;
            let p = pacer(report);
            let claim = p.orphan(()).map_or(0,|(_,ok)| if ok {1} else {2});
            assert_eq!(p.shared.slot().orphan.is_some(),claim==0);
            println!("gm_pacing_claim(reported: {reported},ok: {ok})=={claim}");
            for kind in 0..4 {
                let state = match kind {
                    0 => Paced::Off("off"),
                    1 => Paced::Link(pacer(report)),
                    2 => Paced::Stopping(pacer(report),"stopped"),
                    _ => Paced::Undetached("failed".into()),
                };
                let observed = match state.pacing() {
                    Pacing::NextDrawable(_) => 0, Pacing::DisplayLink => 1,
                    Pacing::Stopping(_) => 2, Pacing::Undetached => 3,
                };
                assert_eq!(state.layer_free(),observed==0);
                println!("gm_pacing_status(kind: {kind},reported: {reported},ok: {ok})=={observed}");
            }
            for finished in [false,true] {
                for cached in [false,true] {
                    for bad in [false,true] {
                        let mut p = pacer(report);
                        p.link.done = finished;
                        p.link.bad = bad;
                        if cached { p.outcome = Some(Err("cached".into())); }
                        let answer = p.detached();
                        let action = match &answer {
                            None => 0,
                            Some(Err(e)) if e=="cached" => 1,
                            Some(_) if reported => 4,
                            Some(_) => 5,
                        };
                        assert_eq!(answer, p.detached());
                        assert_eq!(p.link.joins, u32::from(action>=4));
                        if action>=4 && bad { assert_eq!(answer,Some(Err("join".into()))); }
                        println!("gm_test_join(cached: {cached},reported: {reported},finished: {finished},action: {action})");
                    }
                }
            }
        }
        for held in [false,true] {
            for ok in [false,true] {
                let shared = Shared::default();
                shared.slot().orphan = held.then_some(());
                let mut released = false;
                shared.detached(if ok { Ok(()) } else { Err("detach".into()) }, |_| released=true);
                let slot=shared.slot();
                println!("gm_test_release(held: {held},ok: {ok},released: {released},left: {},report: {})",
                    slot.orphan.is_some(),if slot.detached.as_ref().unwrap().is_ok() {1} else {2});
            }
        }
        for mask in 0..8 {
            let (fault,resizing,pending) = (mask&1!=0,mask&2!=0,mask&4!=0);
            let p=pacer(0);
            {
                let mut s=p.shared.slot();
                s.fault=fault.then(|| "fault".into());
                s.awaiting_resize=resizing;
                s.pending=pending.then(||loan(13));
            }
            let action=match p.next(Duration::ZERO) {
                Ok(None)=>0, Err(_)=>1, Ok(Some(_))=>2,
            };
            assert_eq!(p.shared.slot().pending.is_some(),pending && action!=2);
            println!("gm_pacing_take(fault: {fault},resizing: {resizing},pending: {pending})=={action}");
        }
    }
    pub fn run() {
        lifecycle();
        for bits in [
            0, 1, 0x80000000, 0x3f000000, 0x3f7fffff, 0x3f800000, 0x3f800001, 0x3fc00000,
            0x40000000, 0x40000001, 0x40400000, 0x7f800000, 0xff800000, 0x7fc00001,
        ] {
            let x = f32::from_bits(bits);
            println!(
                "gm_pacing_latency(bits: {bits})=={}",
                validate_latency(x).is_ok()
            );
            for present in [true, false] {
                let r = frame_rate(present.then_some(x));
                println!(
                    "gm_test_rate(present: {present}, bits: {bits}, a: {}, b: {}, c: {})",
                    r.minimum.to_bits(),
                    r.maximum.to_bits(),
                    r.preferred.to_bits()
                );
            }
        }
        for op in 0..6 {
            for mask in 0..16 {
                let held = mask & 1 != 0;
                let paused = mask & 2 != 0;
                let stopping = mask & 4 != 0;
                let stale = mask & 8 != 0;
                let flag = match op {
                    1 => true,
                    2 => !held,
                    4 => !stale,
                    _ => false,
                };
                for idle in [0, 2, 3, 4] {
                    if op != 1 && idle != 2 {
                        continue;
                    }
                    let shared = if op == 4 && !flag {
                        #[cfg(target_os = "macos")]
                        {
                            Shared::seeded(pacing_tests::PacingSeed::ResumeKeepsGeneration)
                        }
                        #[cfg(not(target_os = "macos"))]
                        {
                            continue;
                        }
                    } else {
                        Shared::default()
                    };
                    let arg = if op == 2 { 7 } else { 9 } + u64::from(stale);
                    {
                        let mut s = shared.slot();
                        s.pending = held.then(|| loan(3));
                        s.paused = paused;
                        s.stopping = stopping;
                        s.awaiting_resize = true;
                        s.idle = idle;
                        s.generation = 9;
                        s.delivered = 7;
                        s.last_resumed_ns = 55;
                        s.last_update_ns = 52;
                        s.begun = 4;
                    }
                    let action = match op {
                        0 => {
                            assert_eq!(shared.begin_update(), 9);
                            0
                        }
                        1 => {
                            let pause = shared.deliver(None, DisplayUpdate { serial: 0 }, arg);
                            let published = shared.slot().delivered != 7;
                            u32::from(pause) + 2 * u32::from(published)
                        }
                        2 => {
                            shared.put_back(loan(arg), flag);
                            if shared
                                .slot()
                                .pending
                                .as_ref()
                                .is_some_and(|p| p.update.serial == arg)
                            {
                                4
                            } else {
                                0
                            }
                        }
                        3 => {
                            assert_eq!(shared.pause().is_some(), held);
                            5
                        }
                        4 => {
                            assert_eq!(shared.resume(97).is_some(), held);
                            5
                        }
                        _ => {
                            shared.retire(None).unwrap();
                            5
                        }
                    };
                    let s = shared.slot();
                    let expected = [
                        s.pending.as_ref().map_or(0, |p| p.update.serial),
                        s.awaiting_resize as u64,
                        s.idle.into(),
                        s.paused as u64,
                        s.delivered,
                        s.last_update_ns,
                        s.last_resumed_ns,
                        s.generation,
                        s.begun,
                    ];
                    print!(
                        "gm_test_slot(op: {op}, arg: {arg}, held: {held}, paused: {paused}, stopping: {stopping}, flag: {flag}, idle: {idle}, action: {action}"
                    );
                    for (j, w) in expected.iter().enumerate() {
                        print!(", v{j}: {w}");
                    }
                    println!(")");
                }
            }
        }
    }
}
fn main() {
    oracle::run()
}
