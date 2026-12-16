// Exercise the private, unmodified Apple reference alongside K, including
// request tags, terminal refusal, proof results and the lazy bound cache.
#![allow(dead_code)]
use exact_text_coretext::ffi;
use laser_ct::ffi::*;
mod certify;
use certify::*;

fn drive(font: &ffi::CtFont) -> Option<Vec<u64>> {
    let mut tables = [None, None, None, None];
    let mut job = [0; 2];
    let mut found = false;
    for (i, tag) in [
        *b"morx", *b"mort", *b"kerx", *b"cmap", *b"kern", *b"GPOS", *b"GSUB",
    ]
    .into_iter()
    .enumerate()
    {
        let request = ct_face_step(&mut job, found, false).unwrap();
        assert_eq!((request as u32).to_be_bytes(), tag);
        if i < 3 {
            assert_eq!(request >> 32, 1);
            found = font.has_table(tag);
            if found {
                assert_eq!(ct_face_step(&mut job, true, false).unwrap(), 0);
                return None;
            }
        } else {
            assert_eq!(request >> 32, 2);
            tables[i - 3] = font.table(tag);
            found = tables[i - 3].is_some();
        }
    }
    assert_eq!(ct_face_step(&mut job, found, false).unwrap() >> 32, 3);
    let [c, k, p, s] = tables
        .each_ref()
        .map(|t| t.as_ref().map_or(&[][..], |v| v.bytes()));
    let mut state = vec![0; ct_face_slots().unwrap() as usize];
    ct_face_finish(&mut job, c, k, p, s, &mut state)
        .unwrap()
        .then_some(state)
}
fn main() {
    let (mut faces, mut published, mut queries, mut bounds) = (0, 0, 0, 0);
    for name in [
        "system",
        "Georgia",
        "HelveticaNeue",
        "GeezaPro",
        "NotoNastaliqUrdu",
        "KohinoorDevanagari-Regular",
        "Thonburi",
        "PingFangSC-Regular",
        "AppleColorEmoji",
        "Menlo-Regular",
        "TimesNewRomanPSMT",
    ] {
        let font = if name == "system" {
            ffi::CtFont::system(16.)
        } else {
            ffi::CtFont::named(&ffi::CfString::of(name), 16.).unwrap()
        };
        let mut r = FaceCert::analyze(&font);
        let state = drive(&font);
        assert_eq!(
            state.is_some(),
            matches!(&r.safety, FaceSafety::OpenType { .. }),
            "{name}"
        );
        faces += 1;
        published += usize::from(state.is_some());
        let a = state.as_deref().unwrap_or_default();
        let sp = r.opentype_safe_space_gid();
        assert_eq!(ct_proof(a, 5, 0, 0).unwrap(), sp.map_or(65536, u32::from));
        let hy = font
            .table(*b"cmap")
            .and_then(|d| cmap_gid(d.bytes(), 45))
            .unwrap_or(45);
        for g in 0..=u16::MAX {
            for (op, p, c, expected) in [
                (0, 0, g, r.is_glyph_untouched(g)),
                (
                    1,
                    g,
                    sp.unwrap_or(0),
                    r.is_space_pair_safe(g, sp.unwrap_or(0), true),
                ),
                (
                    2,
                    sp.unwrap_or(0),
                    g,
                    r.is_space_pair_safe(sp.unwrap_or(0), g, false),
                ),
                (3, hy, g, r.is_hyphen_right_safe(hy, g)),
                (3, hy ^ 1, g, r.is_hyphen_right_safe(hy ^ 1, g)),
                (4, 0, g, r.is_clean_base_barrier(g)),
            ] {
                assert_eq!(
                    ct_proof(a, op, p.into(), c.into()).unwrap(),
                    u32::from(expected),
                    "{name} {op} {g}"
                );
                queries += 1;
            }
        }
        let mut flags = Vec::new();
        for gid in [0u16, 1, 32, 45, 32, 500, 0, 65535, 7, 1] {
            let ids = [u32::from(gid)];
            let op = ct_bound_step(&flags, &ids, true).unwrap();
            assert_eq!(
                op as u32,
                r.cached_zero_left_overhang(gid)
                    .map_or(3, |b| if b { 1 } else { 2 })
            );
            if op as u32 == 3 {
                if op >> 32 != 0 {
                    flags.resize((op >> 32) as usize, 0);
                }
                let x = font.bounding_rects(&[gid])[0].origin.x;
                assert!(ct_bounds_commit(&ids, &[x.to_bits()], &mut flags).unwrap());
            }
            assert_eq!(
                ct_bound_step(&flags, &ids, true).unwrap() == 1,
                r.has_zero_left_overhang(&font, gid)
            );
            bounds += 1;
        }
    }
    let mut scalars = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        assert_eq!(ct_cjk(c as u32).unwrap(), is_safe_cjk_or_kana_slice(c));
        assert_eq!(ct_thai(c as u32).unwrap(), is_safe_thai_base(c));
        assert_eq!(ct_neighbor(c as u32).unwrap(), is_safe_space_neighbor(c));
        scalars += 1;
    }
    println!("faces {faces} published {published} refused {} proofs {queries} bounds {bounds} scalars {scalars}",faces-published);
}
