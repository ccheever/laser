// Exercise the witness boundary separately from physical execution.
fn seeds(root: &Driver) {
    let mut b = Boundary::default();
    let deal = (Point::Acquire, R::SUBOPTIMAL_KHR);
    b.received.push((Point::Acquire, R::TIMEOUT));
    native(root, deal.0, deal.1, false);
    native(root, Point::Acquire, R::TIMEOUT, false);
    assert_eq!(b.credited(deal), Ok(false));
    b.fired.push(deal);
    assert!(
        b.credited(deal)
            .unwrap_err()
            .contains("without a matching return")
    );

    let late = event(Call::Detach, 0, Some((Point::Idle, R::TIMEOUT)));
    let resize = event(Call::Resize, 1, None);
    let recover = event(Call::Recover, 0, None);
    for path in [&[late, resize][..], &[late, recover], &[resize]] {
        replay(root, path, Seed::None).unwrap();
    }
}
