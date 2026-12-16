// Exercise the production host callers with a borrowed string, a caught
// exception and the bytes returned by sysctl. Always execute the candidate
// before any deliberate substitution of the reference answer.
fn main() {
    let mut args = std::env::args().skip(1);
    let alternate = args.next().unwrap() == "alternate";
    let control = args.next().unwrap();
    let operation = "encoder / Ω\0end";
    assert_eq!(adapter::native(operation, || 42), Ok(42));
    let calls = Cell::new(0);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let thrown = adapter::native::<()>(operation, || {
        calls.set(calls.get() + 1);
        panic!()
    })
    .unwrap_err();
    let stock = reference::native::<()>(operation, || panic!()).unwrap_err();
    std::panic::set_hook(previous);
    assert_eq!(calls.get(), 1);
    let observed = if control == "native" { &stock } else { &thrown };
    let expected = if alternate {
        stock.replacen("Metal ", "Probe ", 1)
    } else {
        stock.clone()
    };
    assert_eq!(observed, &expected, "stock result: native");

    for error in [
        None,
        Some(NSError(0, 0, None)),
        Some(NSError(0, 0, Some(operation.into()))),
    ] {
        let desc = adapter::error_text(error.as_ref());
        let stock = reference::error_text(error.as_ref());
        let observed = if control == "error_text" {
            &stock
        } else {
            &desc
        };
        let expected = if alternate && stock != operation {
            stock.replacen("Metal ", "Probe ", 1)
        } else {
            stock.clone()
        };
        assert_eq!(observed, &expected, "stock result: error_text");
    }

    let mut bytes = [0u8; 128];
    bytes[..5].copy_from_slice(b"24\0A1");
    for n in [0, 1, 2, 5, 6, 128, 129, usize::MAX] {
        let answer = adapter::build(0, bytes, n);
        let stock = reference::build(0, bytes, n);
        let observed = if control == "os_build" {
            &stock
        } else {
            &answer
        };
        let expected = if alternate && n == 6 {
            Ok(bytes[..4].to_vec())
        } else {
            stock.clone()
        };
        assert_eq!(observed, &expected, "stock result: os_build");
    }
    assert!(
        adapter::build(-1, bytes, 6)
            .unwrap_err()
            .starts_with("read OS build for Metal archive: ")
    );
}
