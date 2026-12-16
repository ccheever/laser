// Compile with a scratch-only copy of the generated bindings. Every
// early return must diverge from at least one checked non-default result.
#[path = "probes.rs"]
mod k;
use std::sync::atomic::{AtomicUsize, Ordering};
static SKIP: AtomicUsize = AtomicUsize::new(0);

fn check() {
    let mut dst = [0; 96];
    let req = k::ses_test_run(23, 44, false).unwrap();
    assert_eq!((req.session, req.epoch, req.op), (23, 44, 1));
    let done = k::SesCompletion {
        session: 23,
        epoch: 44,
        serial: 1,
        status: 0,
        resource: 42,
        payload: 0,
        count: 0,
    };
    assert_eq!(k::ses_driver_resume(&req, &done).unwrap().op, 2);
    assert_eq!(k::ses_driver_mode(2).unwrap(), 2);
    assert_eq!(k::ses_driver_start(1, false, true).unwrap(), 13);
    assert_eq!(k::ses_driver_entry(false, &mut dst).unwrap(), 12);
    assert_eq!(&dst[..12], b"app.contract");
    assert_eq!(k::ses_driver_dir(99, 10, &mut dst).unwrap(), 27);
    assert_eq!(&dst[..27], b"exact-test-000000000000000a");
    assert_eq!(k::ses_test_parse(&[10, 11], 1).unwrap(), 1);
    assert!(k::ses_driver_declared(b"a", b"ba", &[1, 2]).unwrap());
    let r = k::ses_driver_publish(3, 4, 2, 6, true, 5).unwrap();
    assert_eq!(
        (r.assertions, r.failures, r.hits, r.carrier_asks),
        (3, 7, 6, 5)
    );
    assert_eq!(k::ses_driver_failure(2, 1, 1).unwrap(), 2);
    assert_eq!(
        k::ses_driver_layout(true, 2, 0, 1., 1., 1e-16, 0.).unwrap(),
        1
    );
    let mut bits = [0];
    assert_eq!(
        k::ses_run_step(21, 0, false, false, false, true, b"+99", &mut bits).unwrap(),
        8
    );
    assert_eq!(bits[0], 99f64.to_bits());
    assert_eq!(
        k::ses_settle(b"outstanding", &[11]).unwrap(),
        (30000u64 << 32) + 1
    );
    assert!(k::ses_driver_hintable(0, b"found no control").unwrap());
    assert_eq!(
        k::ses_driver_hint(b"detail-name", b"Detail-name", &[11]).unwrap(),
        1
    );
    assert_eq!(
        k::ses_driver_join(b"ab", &[1, 2], b" ", b"", b"!", &mut dst).unwrap(),
        4
    );
    assert_eq!(&dst[..4], b"a b!");
    assert!(k::ses_driver_equal(b"yes", b"yes").unwrap());
    let mut selected = [0];
    assert_eq!(k::ses_driver_hits(1, &[1, 0, 1], &mut selected).unwrap(), 1);
    assert_eq!(selected, [2]);
    assert_eq!(k::ses_driver_http(b"GET", b"/", b"", &mut dst).unwrap(), 5);
    assert_eq!(&dst[..5], b"GET /");
    assert_eq!(
        k::ses_driver_message(38, b"", b"", b"", b"", b"", &mut dst).unwrap(),
        2
    );
    assert_eq!(&dst[..2], b"==");
    assert_eq!(k::ses_driver_number(0.25, &mut dst).unwrap(), 4);
    assert_eq!(&dst[..4], b"0.25");
    assert_eq!(k::ses_driver_standalone(1).unwrap(), 1);
    assert_eq!(k::ses_driver_tree(false, true).unwrap(), 9);
    assert_eq!(
        k::ses_driver_request(false, 1, b"P", b"/", b"P", b"/", b"{}").unwrap(),
        36
    );
    let mut list = [0; 4];
    assert_eq!(k::ses_driver_schedule(&[0, 45], &mut list).unwrap(), 4);
    assert_eq!(list, [12 << 32, 11 << 32, 10 << 32, (8 << 32) + 1]);
    assert_eq!(k::ses_driver_answer(1, 1).unwrap(), 9);
    assert_eq!(k::ses_driver_measured(true, 9., 7.).unwrap(), 2.);
    assert_eq!(k::ses_driver_no_requests(2).unwrap(), 33);
    assert_eq!(k::ses_driver_quote(b"ab", &mut dst).unwrap(), 4);
    assert_eq!(&dst[..4], b"\"ab\"");
}

fn main() {
    check();
    std::panic::set_hook(Box::new(|_| {}));
    for (i, name) in k::ENTRIES.iter().enumerate() {
        SKIP.store(i + 1, Ordering::SeqCst);
        if std::panic::catch_unwind(check).is_ok() {
            eprintln!("accepted bypass {name}");
            std::process::exit(1)
        }
        println!("{name}");
    }
}
