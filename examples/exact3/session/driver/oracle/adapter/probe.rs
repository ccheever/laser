// Compile with a scratch-only copy of the generated bindings. Every
// early return must diverge from at least one checked non-default result.
#[path = "probes.rs"]
mod k;
use std::sync::atomic::{AtomicUsize, Ordering};
static FLOW: AtomicUsize = AtomicUsize::new(0);
static SKIP: AtomicUsize = AtomicUsize::new(0);
static REPLACE: AtomicUsize = AtomicUsize::new(0);
static CHALLENGE: AtomicUsize = AtomicUsize::new(0);
static REACHED: AtomicUsize = AtomicUsize::new(0);

fn check() -> Result<(), k::LaserError> {
    let mut dst = [0; 96];
    assert_eq!(
        k::ses_driver_window(&mut Default::default(), &mut Default::default(), &[3], true)?,
        13
    );
    assert_eq!(k::ses_driver_source(&[1, 11], 0)?, 2);
    let mut stream = k::SesDriverStream::default();
    assert!(k::ses_driver_chunk(
        &mut stream,
        b"x \xc2",
        false,
        true,
        &mut dst
    )?);
    assert_eq!((stream.read, stream.written, stream.end), (2, 3, 2));
    let req = k::ses_test_run(23, 44, false)?;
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
    assert_eq!(k::ses_driver_resume(&req, &done)?.op, 2);
    assert_eq!(k::ses_driver_mode(2)?, 2);
    assert_eq!(k::ses_driver_start(1, false, true)?, 13);
    assert_eq!(k::ses_driver_entry(false, &mut dst)?, 12);
    assert_eq!(&dst[..12], b"app.contract");
    assert_eq!(k::ses_driver_dir(99, 10, &mut dst)?, 27);
    assert_eq!(&dst[..27], b"exact-test-000000000000000a");
    assert_eq!(k::ses_test_parse(&[10, 11], 1)?, 1);
    assert!(k::ses_driver_declared(b"a", b"ba", &[1, 2])?);
    let r = k::ses_driver_publish(3, 4, 2, 6, true, 5)?;
    assert_eq!(
        (r.assertions, r.failures, r.hits, r.carrier_asks),
        (3, 7, 6, 5)
    );
    assert_eq!(k::ses_driver_failure(2, 1, 1)?, 2);
    assert_eq!(k::ses_driver_layout(true, 2, 0, 1., 1., 1e-16, 0.)?, 1);
    let mut event = k::ses_driver_event(21, false, false, false, b"+99")?;
    assert_eq!((event.op, event.clock), (8, 99f64.to_bits()));
    assert!(k::ses_driver_replied(&mut event, true, 0)?);
    assert_eq!(event.op, 9);
    assert_eq!(k::ses_driver_empty(false, 0)?, 32);
    assert_eq!(k::ses_driver_order(b"a", b"B", true)?, -1);
    assert_eq!(k::ses_driver_scalars("éa".as_bytes())?, 2);
    assert_eq!(
        k::ses_driver_pick(&mut Default::default(), 3, 3, false, true, true, false, 0)?,
        1
    );
    assert_eq!(
        k::ses_driver_row(&mut Default::default(), b"a", 0, true, b"b", &mut [0])?,
        1
    );
    assert_eq!(
        k::ses_driver_decimal(&mut Default::default(), b"+1", true, &mut [0; 824])?,
        5
    );
    assert_eq!(k::ses_settle(b"outstanding", &[11])?, (30000u64 << 32) + 1);
    assert!(k::ses_driver_hintable(0, b"found no control")?);
    let mut names = k::SesDriverNames::default();
    let mut bytes = [0; 11];
    let mut ends = [0];
    assert!(k::ses_driver_load(&mut names)?);
    assert!(k::ses_driver_add(
        &mut names,
        b"Detail-name",
        &mut bytes,
        &mut ends
    )?);
    assert_eq!(
        k::ses_driver_suggest(names, b"detail-name", &bytes, &ends, &mut dst)?,
        11
    );
    assert_eq!(&dst[..11], b"Detail-name");
    let mut parts = [k::SesDriverPart::default(); 16];
    assert_eq!(k::ses_driver_parts(42, &mut dst, &mut parts)?, 4);
    assert_eq!((parts[0].slot, parts[2].slot), (1, 3));
    assert!(k::ses_driver_equal(b"yes", b"yes")?);
    let mut cursor = k::ses_driver_begin(&[0, 45])?;
    assert_eq!(cursor.requests, 1);
    assert_eq!(k::ses_driver_next(&[0, 45], &mut cursor)?, 12 << 32);
    let mut selected = [0];
    assert_eq!(
        k::ses_driver_take(&mut cursor, 0, &[2, 3, 1], &mut selected)?,
        1
    );
    assert_eq!(selected, [2]);
    assert_eq!(cursor.observed, 3);
    assert_eq!(k::ses_driver_http(b"GET", b"/", b"", &mut dst)?, 5);
    assert_eq!(&dst[..5], b"GET /");
    assert_eq!(k::ses_driver_number(0.25, &mut dst)?, 4);
    assert_eq!(&dst[..4], b"0.25");
    assert_eq!(k::ses_driver_standalone(1)?, 1);
    assert_eq!(k::ses_driver_tree(false, true)?, 9);
    assert_eq!(
        k::ses_driver_request(false, 1, b"P", b"/", b"P", b"/", b"{}")?,
        36
    );
    assert_eq!(k::ses_driver_answer(1, 1)?, 9);
    assert_eq!(k::ses_driver_measured(true, 9., 7.)?, 2.);
    assert_eq!(k::ses_driver_no_requests(2)?, 33);
    assert_eq!(k::ses_driver_quote(b"ab", &mut dst)?, 4);
    assert_eq!(&dst[..4], b"\"ab\"");
    Ok(())
}

// Challenge the result after the real native call. Replacing only
// successful answers also preserves every native error. An ordinary
// witness alone cannot distinguish that mutation from a real forward.
fn main() {
    use Ordering::SeqCst;
    let mode = std::env::args().nth(1).unwrap();
    check().unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let mut refused = false;
    for (i, name) in k::ENTRIES.iter().enumerate() {
        let slot = i + 1;
        SKIP.store(if mode == "skipped" { slot } else { 0 }, SeqCst);
        REPLACE.store(if mode == "substituted" { slot } else { 0 }, SeqCst);
        CHALLENGE.store(0, SeqCst);
        if std::panic::catch_unwind(check).is_err() {
            assert_eq!(mode, "skipped");
            refused = true;
            println!("{name}");
            continue;
        }
        CHALLENGE.store(slot, SeqCst);
        REACHED.store(0, SeqCst);
        let result = std::panic::catch_unwind(check);
        assert_eq!(REACHED.load(SeqCst), slot);
        if let Ok(result) = result {
            result.unwrap();
            // The right Rust answer masked a changed native answer.
            assert_eq!(mode, "substituted");
            refused = true;
        } else {
            assert_eq!(mode, "direct");
        }
        println!("{name}");
    }
    if refused {
        std::process::exit(1)
    }
}
