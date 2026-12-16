mod bindings {
    include!(env!("GRID_CELL_BINDINGS"));
}
use bindings::host::Session;

fn main() {
    let mut s = Session::new(1).unwrap();
    let mut checked = 0;
    for row in include_str!("vectors.txt").lines() {
        let Some(row) = row.strip_prefix("cells ") else {
            continue;
        };
        let words: Vec<_> = row
            .split_whitespace()
            .map(|w| w.parse::<i64>().unwrap() as u64)
            .collect();
        let src = &words[..14];
        let mark = words[14] == 1;
        let mut dst = [u64::MAX; 4];
        s.create(0).unwrap();
        assert!(s.create(0).is_err());
        for cell in words[21..].chunks_exact(2) {
            assert!(s.set(0, cell[0] as u32, cell[1] as u32).unwrap());
        }
        assert_eq!(s.scan(0, mark, &src[..13], &mut dst).unwrap(), 3);
        assert_eq!(s.scan(0, mark, src, &mut dst[..3]).unwrap(), 3);
        assert_eq!(dst, [u64::MAX; 4]);
        let code = s.scan(0, mark, src, &mut dst).unwrap();
        assert_eq!(u64::from(code), words[15]);
        if code == 2 {
            assert_eq!(dst, [u64::MAX; 4]);
        } else {
            assert_eq!(dst, &words[17..21]);
        }
        for _ in 0..words[16] {
            assert!(!s.clear_step(0).unwrap());
        }
        assert!(s.clear_step(0).unwrap());
        assert!(!s.set(0, 0, 0).unwrap());
        assert_eq!(s.scan(0, mark, src, &mut dst).unwrap(), 3);
        s.destroy(0).unwrap();
        assert!(s.clear_step(0).is_err());
        checked += 1;
    }
    checked += phases(&mut s);
    println!("{checked}");
}

fn phases(session: &mut Session) -> usize {
    let mut checked = 0;
    for row in include_str!("vectors.txt").lines() {
        let Some(row) = row.strip_prefix("phase ") else {
            continue;
        };
        let v: Vec<_> = row
            .split_whitespace()
            .map(|x| x.parse::<i64>().unwrap() as u64)
            .collect();
        let limit = if v[2] == u64::MAX { 4096 } else { v[2] as u32 };
        let mut dst = [u64::MAX; 8];
        let flags = (v[5] as u32) << 2 | 3; // Other repeat bits must be ignored.
        for cancel in [true, false] {
            session.create(0).unwrap();
            assert_eq!(session.advance(0, &[], 0, &mut dst).unwrap(), 3);
            assert!(!session.item(0, 0, &mut dst).unwrap());
            let status = session
                .init(0, v[0] as i64, v[1] as i64, limit, v[3] != 0, v[4] != 0)
                .unwrap();
            if v[6] != 0 {
                assert_eq!(status, 2);
                session.destroy(0).unwrap();
                continue;
            }
            assert_eq!(status, 0);
            assert_eq!(session.init(0, 0, 0, 0, false, false).unwrap(), 3);
            assert_eq!(session.advance(0, &[], 0, &mut dst[..7]).unwrap(), 3);
            let mut reply = [42, 17];
            assert_eq!(session.coverage(0, 0, 0, &mut reply).unwrap(), 0);
            assert_eq!(reply, [42, 17]);
            let mut key_counts = [0; 2];
            let mut published = false;
            let mut k = 8;
            let mut phase = 0;
            for j in 0..v[7] {
                if cancel && j == v[7] / 2 {
                    break;
                }
                let first = k;
                if phase == 0 {
                    k += if v[k] == 2 { 13 } else { 1 };
                }
                let code = session.advance(0, &v[first..k], flags, &mut dst).unwrap();
                assert_eq!(u64::from(code), v[k]);
                assert_eq!(dst[..7], v[k + 1..k + 8]);
                phase = dst[0];
                k += 8;
                if code == 0 {
                    assert!(!session.item(0, 0, &mut dst).unwrap());
                    continue;
                }
                if code == 2 {
                    assert_eq!(session.coverage(0, 1, 0, &mut reply).unwrap(), 0);
                    assert_eq!(reply, [42, 17]);
                    assert_eq!(session.advance(0, &[], 0, &mut dst).unwrap(), 3);
                    assert!(!session.item(0, 0, &mut dst).unwrap());
                    break;
                }
                assert_eq!(code, 1);
                published = true;
                assert_eq!(session.advance(0, &[], flags, &mut dst).unwrap(), 1);
                let mut out = [0; 7];
                assert!(!session.item(0, 0, &mut out[..6]).unwrap());
                for i in 0..dst[5] {
                    assert!(session.item(0, i as u32, &mut out).unwrap());
                    assert_eq!(out, &v[k..k + 7]);
                    k += 7;
                }
                assert!(!session.item(0, dst[5] as u32, &mut out).unwrap());
                assert!(!session.positioned(0, 0, &mut out[..1]).unwrap());
                for i in 0..dst[6] {
                    assert!(session.positioned(0, i as u32, &mut out).unwrap());
                    assert_eq!(out[..2], v[k..k + 2]);
                    k += 2;
                }
                assert!(!session.positioned(0, dst[6] as u32, &mut out).unwrap());
                assert_eq!(session.coverage(0, 2, 0, &mut reply).unwrap(), 0);
                assert_eq!(session.coverage(0, 0, 0, &mut []).unwrap(), 0);
                assert_eq!(reply, [42, 17]);
                for axis in 0..2 {
                    let n = v[k];
                    key_counts[axis as usize] = u32::try_from(n).unwrap();
                    k += 1;
                    for _ in 0..n {
                        assert_eq!(
                            session.coverage(0, axis, v[k] as i64, &mut reply).unwrap(),
                            2
                        );
                        assert_eq!(reply, [v[k + 1] as i64, 17]);
                        k += 2;
                    }
                    for line in [i64::MIN, i64::MAX] {
                        reply[0] = 42;
                        assert_eq!(session.coverage(0, axis, line, &mut reply).unwrap(), 1);
                        assert_eq!(reply, [0, 17]);
                    }
                }
            }
            if !cancel {
                assert_eq!(k, v.len());
            }
            let mut sizes = [0; 5];
            assert!(session.retire(0, &mut sizes).unwrap());
            if published {
                assert_eq!(sizes[3..], key_counts, "unequal release queue lengths");
            }
            reply[0] = 42;
            assert_eq!(session.coverage(0, 0, 0, &mut reply).unwrap(), 0);
            assert_eq!(reply, [42, 17]);
            session.destroy(0).unwrap();
            assert!(session.advance(0, &[], 0, &mut dst).is_err());
        }
        checked += 1;
    }
    checked
}
