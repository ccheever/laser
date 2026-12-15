// Additional cases for a scratch copy of scheduling/confirmation.rs.
#[test]
fn across_reply_pages() {
    for n in [63, 64, 65, 127, 128, 129, 257] {
        for faulted in [false, true] {
            for reverse in [false, true] {
                let (mut h, pending) = unacknowledged_picture();
                let fallback =
                    reply_to(pending, ReplyBody::Presentation(Presentation::NotReported));
                h.replies(&[fallback]);
                let at = P + 17;
                let shown = reply_to(
                    pending,
                    ReplyBody::Presentation(Presentation::Presented { at }),
                );
                let ack = if faulted {
                    fault(pending)
                } else {
                    reply_to(pending, ReplyBody::Committed)
                };
                let mut batch = vec![ack];
                for i in 1..n - 1 {
                    batch.push(reply_to(
                        pending,
                        ReplyBody::Readback {
                            id: i,
                            width: 1,
                            height: 1,
                            format: Format::Rgba8Unorm,
                            bytes: vec![i as u8, 0, 0, 255],
                        },
                    ));
                }
                batch.push(shown);
                if reverse {
                    batch.reverse();
                }
                let before = h.trace.borrow().delivered.len();
                h.replies(&batch);
                assert_eq!(h.measurements, [(HostTime(P), HostTime(at))]);
                let t = h.trace.borrow();
                let delivered = &t.delivered[before..];
                let reads = |xs: &[Reply]| {
                    xs.iter()
                        .filter_map(|r| match r.body {
                            ReplyBody::Readback { id, .. } => Some(id),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                };
                assert_eq!(reads(delivered), reads(&batch));
                println!(
                    "pages {n} {faulted} {reverse} {delivered:?} {:?}",
                    h.measurements
                );
            }
        }
    }
}
