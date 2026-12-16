// ABI-level differential checks on flat plan tables. These cases exercise
// projections, not complete publications. Original web tests run separately.
include!(env!("JOINED_ABI"));
fn main() {
    let mut rng = 0xa72d5b13u32;
    let mut next = || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let none = u32::MAX;
    let mut missing = 0;
    let mut literals = 0;
    let mut dynamic = 0;
    let mut short = 0;
    for _ in 0..1_000_000 {
        let id = next();
        let prop = next() % 16;
        let kind = next() % 4 == 0;
        let offset = next() % 3;
        let length = if next() % 5 == 0 { next() % 12 } else { 6 };
        let mut code = [0u8; 8];
        let start = offset as usize;
        code[start] = if next() % 3 == 0 { 1 } else { 2 };
        code[start + 1..start + 5].copy_from_slice(&id.to_le_bytes());
        code[start + 5] = if next() % 4 == 0 { 39 } else { 40 };
        let nodes = [0, none, none, 0, 0, 3, 0, 0];
        let bindings = [
            1,
            prop,
            0,
            0,
            0,
            kind as u32,
            prop,
            offset,
            length,
            0,
            0,
            prop + 1,
            0,
            0,
            0,
        ];
        let expected = if kind {
            missing += 1;
            -1
        } else {
            let arg = if length == 6 && code[start] == 2 && code[start + 5] == 40 {
                literals += 1;
                id
            } else {
                dynamic += 1;
                none
            };
            (1i64 << 32) + i64::from(arg)
        };
        assert_eq!(
            web_derives_property(&nodes, &bindings, &code, 0, prop).unwrap(),
            expected
        );
        let counts = [next() % 7, next() % 4, next() % 3];
        let clean = next() % 512;
        let mut actions = [0; 15];
        let mut cursor = clean + 1;
        let mut reference = [0; 6];
        for (i, n) in counts.into_iter().enumerate() {
            actions[i * 5 + 2] = n;
            reference[i * 2] = cursor;
            cursor += n;
            reference[i * 2 + 1] = cursor;
            cursor += 1;
        }
        let mut frames = [none; 6];
        let size = if next() % 7 == 0 {
            short += 1;
            5
        } else {
            6
        };
        let answer = web_derives_frames(&actions, clean, &mut frames[..size]).unwrap();
        if size == 5 {
            assert_eq!(answer, -1);
        } else {
            assert_eq!(answer, i64::from(cursor));
            assert_eq!(frames, reference);
        }
        let handlers = [0, 1, 0, 0, 1, counts[0], id, counts[2]];
        let mut out = [0; 3];
        assert_eq!(web_derives_handler(&handlers, 1, &mut out).unwrap(), 3);
        assert_eq!(out, [counts[0], id, counts[2]]);
        let page = next() % 2 == 1;
        let args = [1, 2, 3, 4, u64::from(id), 6];
        let a = counts[0];
        let rows = [0, 0, a, 0, 0, 0, 0, 1, 4, 1, 0, 0, 0, 0];
        let pages = [if page { 1 } else { 2 }, 7, 8];
        let mut ends = [0; 2];
        let mut spans = [0; 9];
        let result =
            web_derives_resources(&rows, &args, &pages, &mut [0; 6], &mut spans, &mut ends)
                .unwrap();
        let mut want = args[..a as usize].to_vec();
        want.push(u64::from(id));
        if page {
            want.extend([7, 8]);
        }
        assert_eq!(result, want.len() as i64);
        assert_eq!(&spans[..want.len()], want.as_slice());
        assert_eq!(ends, [a, want.len() as u32]);
        let component = next() % 2 == 0;
        let same = next() % 2 == 0;
        let first = next() % 2 == 0;
        let table = [
            0,
            none,
            none,
            0,
            0,
            3,
            0,
            0,
            0,
            0,
            if same { none } else { 0 },
            0,
            0,
            0,
            0,
            0,
        ];
        let regions = [0, if first { 0 } else { 1 }, none, 0, 0, 0, 0, 0, 0, 0];
        let mut dst = [0; 6];
        assert_eq!(
            web_derives_children(
                &table,
                &bindings,
                &regions,
                &[],
                &[none],
                &[component as u8],
                &[8, 0],
                prop,
                &mut dst
            )
            .unwrap(),
            2
        );
        let flags = 8 + (!kind) as u32 + 2 * same as u32 + 4 * (first && !component) as u32;
        assert_eq!(
            dst,
            [
                0,
                0,
                flags,
                1,
                (!same) as u32,
                4 * (!first && !component && same) as u32
            ]
        );
    }
    println!("{missing} {literals} {dynamic} {short}");
}
