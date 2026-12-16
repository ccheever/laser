// Appended to sizing/oracle/sweep.rs. Keep the caller's slices alive when
// either implementation unwinds. The ordinary sweep drops them on panic.
pub fn probe_modes() {
    std::panic::set_hook(Box::new(|_| {}));
    let a = catch_unwind(|| tracks::share(2, i128::MAX, 1)).ok();
    let b = catch_unwind(|| crate::adapter_track::share(2, i128::MAX, 1)).ok();
    println!("share {a:?} {b:?}");

    macro_rules! edge {
        ($module:ident) => {
            catch_unwind(|| {
                $module::AxisSizing::new(
                    10..12,
                    LayoutUnit::ZERO,
                    None,
                    [LayoutUnit::ZERO; 2],
                    false,
                    ContentAlign::Start,
                )
                .positioned_edge(i64::MIN, true)
            })
            .ok()
        };
    }
    println!("edge {:?} {:?}", edge!(sizing), edge!(candidate));

    let mut rng = Rng(0x6a09e667f3bcc909);
    let (mut replies, mut states, mut rust_panics, mut k_panics) = (0, 0, 0, 0);
    for id in 0..4096 {
        let Simple {
            input,
            gap,
            basis,
            lo,
            hi,
            align,
        } = simple_input(&mut rng, id);
        let mut ts = simple_tracks(&input);
        let mut ks = simple_tracks(&input);
        macro_rules! finish {
            ($module:ident, $rows:ident) => {
                catch_unwind(AssertUnwindSafe(|| {
                    let raw = LayoutUnit::from_raw;
                    $module::finalize_simple_tracks(
                        &mut $rows,
                        raw(gap),
                        basis.map(raw),
                        raw(lo),
                        raw(hi),
                        align,
                    )
                }))
                .ok()
            };
        }
        let a = finish!(sizing, ts);
        let b = finish!(candidate, ks);
        rust_panics += usize::from(a.is_none());
        k_panics += usize::from(b.is_none());
        if a != b {
            if replies == 0 {
                println!("first_reply {id} {a:?} {b:?}");
            }
            replies += 1;
        } else if let Some(at) = ts
            .iter()
            .map(row)
            .zip(ks.iter().map(row))
            .position(|(a, b)| a != b)
        {
            if states == 0 {
                println!(
                    "first_state {id} track {at} {:?} {:?}",
                    row(&ts[at]),
                    row(&ks[at])
                );
            }
            states += 1;
        }
    }
    println!("cases 4096\nrust_panics {rust_panics}\nk_panics {k_panics}");
    println!("reply_mismatches {replies}\nstate_mismatches_on_equal_reply {states}");
}
