mod shape;
use exact_layout::*;

mod stock {
    include!(env!("LINE_FIXTURE"));
}

fn capture(record: &LineRecord) {
    line_case(std::slice::from_ref(record), 1, true);
    let b = record.bounds();
    println!(
        "{:?}",
        [
            record.origin.x.raw(),
            record.origin.y.raw(),
            record.height.raw(),
            record.used.raw(),
            b.x.raw(),
            b.y.raw(),
            b.width.raw(),
            b.height.raw()
        ]
    );
}

fn main() {
    shape::cases();
    stock::typed_lines_preserve_the_canonical_payload_and_refuse_changed_fields();
    stock::a_hash_that_has_taken_a_part_of_a_glyphless_line_is_not_empty();
    stock::a_poll_of_a_lookup_takes_one_charge_whatever_its_budget();
    line_case(&stock::line(0..600), 1, false);
    line_case(&[], 1, false);
    stock::mixed();
    for n in [0, 1, 253, 254, 255, 256, 257] {
        line_case(&stock::line(0..n), 1, false);
    }
    let mut x = 132749u32;
    let mut unit = || {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        LayoutUnit::from_raw(x as i32)
    };
    shape::debug_cases();
    for n in [8, 9] {
        line_case(&vec![LineRecord::default(); n], 1, false);
    }
    for _ in 0..12 {
        capture(&LineRecord {
            origin: LayoutPoint {
                x: unit(),
                y: unit(),
            },
            used: unit(),
            height: unit(),
            ..Default::default()
        });
    }
}

mod pack;
fn line_case(rows: &[LineRecord], units: u32, encode: bool) {
    let mut bytes = vec![];
    if encode {
        rows[0].encode_into(&mut bytes);
    }
    let hash = LinesHash::of(rows);
    let mut h = LinesHash::default();
    let mut steps = vec![];
    for r in rows {
        let mut left = 1;
        h.add_glyphs(r, &mut left);
        steps.extend([
            h.finish(),
            u64::try_from(left).unwrap(),
            h.is_empty() as _,
            u64::try_from(h.lines()).unwrap(),
        ]);
        for max in [1, 254, 256, 245, 0, u32::MAX] {
            let mut left = max as usize;
            let done = h.add_part(r, &mut left);
            steps.extend([
                h.finish(),
                u64::try_from(left).unwrap(),
                h.is_empty() as _,
                u64::try_from(h.lines()).unwrap(),
            ]);
            if done {
                break;
            }
        }
    }
    assert_eq!(h.finish(), hash.finish());
    let arena = FragmentArena::default();
    let mut trace = vec![];
    for mut job in [
        LineIntern::of(rows.to_vec()),
        LineIntern::new(rows.to_vec(), &hash),
        LineIntern::of(rows.to_vec()),
    ] {
        let mut zero = Budget::new(0);
        assert!(arena.poll_lines(&mut job, &mut zero).is_none());
        loop {
            let mut b = Budget::new(units);
            let id = arena.poll_lines(&mut job, &mut b);
            trace.extend([b.remaining, b.spent, id.map_or(u32::MAX, |x| x.0)]);
            if id.is_some() {
                break;
            }
        }
    }
    for _ in 0..3 {
        arena.release_lines(LinesId(0));
    }
    let drains = arena.release_queue().drain(usize::MAX);
    println!(
        "{{\"data\":{:?},\"bytes\":{:?},\"n\":{},\"units\":{},\"hash\":{},\"steps\":{:?},\"trace\":{:?},\"drains\":{drains}}}",
        pack::pack(rows),
        bytes,
        rows.len(),
        units,
        hash.finish(),
        steps,
        trace
    );
}
