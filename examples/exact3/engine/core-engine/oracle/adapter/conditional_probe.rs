use ce_bindings as k;

#[test]
fn shared_conditional_loans_match_data() {
    // Includes zero capacity, full replacement, missing cancellation, front
    // and tail removal, reuse after removal and tickets above the u32 range.
    for size in 0..=4 {
        let mut direct = k::ce_data_conditional_new().unwrap();
        let mut data = direct;
        let mut rows = vec![k::CeConditional::default(); size];
        let mut control = rows.clone();
        let mut old = k::CeConditional::default();
        let mut original = old;
        let tickets = [u64::MAX, 1, 0, 1 << 32, 1, u64::MAX, 9];
        for step in 0..128 {
            let ticket = tickets[step % tickets.len()];
            let item = k::CeConditional {
                ticket,
                resource: step as u64,
                a: step as u64 + 1,
                b: ticket.rotate_left(32),
                c: u64::MAX,
                d: !ticket,
            };
            if step % 5 < 3 {
                assert_eq!(
                    k::ce_conditional_bind(&mut direct, &mut rows, &item).unwrap(),
                    k::ce_data_keep_bind(&mut data, &mut control, &item).unwrap()
                );
            } else {
                assert_eq!(
                    k::ce_conditional_consume(&mut direct, &mut rows, ticket, &mut old).unwrap(),
                    k::ce_cancelled_work(&mut data, &mut control, ticket, &mut original).unwrap()
                );
                assert_eq!(old, original);
            }
            assert_eq!(direct, data);
            assert_eq!(rows, control);
        }
    }
}
