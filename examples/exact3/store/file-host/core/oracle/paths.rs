// Appended only to the stock name observer, so tally and its helpers
// are exactly the implementations used by the reference build.
#[test]
fn fh_core_paths() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    fn path(b: &[u8]) -> &Path {
        Path::new(OsStr::from_bytes(b))
    }
    fn sample(seed: &mut u64) -> usize {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (*seed >> 32) as usize
    }
    fn component(seed: &mut u64, dst: &mut Vec<u8>) {
        let parts: &[&[u8]] = &[
            b"",
            b".",
            b"..",
            b"...",
            b"../.",
            b".x",
            b"..x",
            b"file.ext",
            b"///",
            b"selector",
            b"urandom",
            b"0",
            b"0123456789abcdef0123456789abcdef",
            b"r01",
            b"l0",
            b"m+1",
            b"m4294967296",
            b"l4294967295",
            b"r4294967296",
            b"\xff",
            b"\x00",
            b"\x7f",
            b"\n",
            b"\xc0\x80",
            b"\xe8\xb7\xaf",
        ];
        match sample(seed) % 10 {
            0..=4 => dst.extend_from_slice(parts[sample(seed) % parts.len()]),
            5..=6 => {
                dst.push(b"mlr"[sample(seed) % 3]);
                dst.extend_from_slice(sample(seed).to_string().as_bytes());
            }
            7 => {
                for _ in 0..32 {
                    dst.push(b"0123456789abcdef"[sample(seed) % 16]);
                }
            }
            _ => {
                let n = sample(seed) % 33;
                for _ in 0..n {
                    dst.push(sample(seed) as u8);
                }
            }
        }
    }

    fn one(a: &[u8], b: &[u8], seq: usize) {
        let p = path(a);
        let q = path(b);
        let rust = p.with_extension("stage");
        let mut dst = vec![0xa5; a.len() + 6];
        let n = fh_k::fh_stage_path(a, &mut dst).unwrap() as usize;
        assert_eq!(&dst[..n], rust.as_os_str().as_bytes(), "stage #{seq} {a:?}");
        let end = fh_k::fh_parent_len(a).unwrap();
        let parent = (end != u32::MAX).then(|| &a[..end as usize]);
        assert_eq!(
            parent,
            p.parent().map(|s| s.as_os_str().as_bytes()),
            "parent #{seq} {a:?}"
        );
        assert_eq!(
            fh_k::fh_same_path(a, b).unwrap(),
            p == q,
            "same #{seq} {a:?} {b:?}"
        );

        let leaf = p.file_name().unwrap_or_default().as_bytes();
        let dir = p
            .parent()
            .and_then(Path::file_name)
            .unwrap_or_default()
            .as_bytes();
        let kind = fh_k::fh_name_class(leaf, dir).unwrap() as usize;
        let op = seq % 6;
        tally(
            p,
            [
                Op::Open,
                Op::Read(seq),
                Op::Length,
                Op::Listing,
                Op::Create,
                Op::Unlink,
            ][op],
        );
        let stock = take_work();
        let mut c = fh_k::FhCount::default();
        assert!(fh_k::fh_tally(&mut c, op as u32, seq as u64).unwrap());
        let mut expected = Work::default();
        expected.by[kind] = Count {
            opens: c.opens,
            reads: c.reads,
            read_bytes: c.read_bytes,
            lengths: c.lengths,
            listings: c.listings,
            creates: c.creates,
            unlinks: c.unlinks,
        };
        assert_eq!(stock, expected, "tally #{seq} {a:?}");

        let mut state = fh_k::FhNames {
            made: 1,
            ..Default::default()
        };
        let mut order = [u32::MAX; 2];
        let data = [a, b].concat();
        let mut offsets = vec![0, a.len() as u32, data.len() as u32];
        let action = [2, 9, 11][seq % 3];
        if action == 11 {
            offsets.push(data.len() as u32);
        }
        assert!(fh_k::fh_made(&mut state, action, &data, &offsets, &mut order).unwrap());
        let wanted: &[u32] = match action {
            2 => &[0, 1],
            9 if p == q => &[],
            11 if p == q => &[2],
            _ => &[0],
        };
        assert_eq!(
            &order[..state.made as usize],
            wanted,
            "made #{seq} {a:?} {b:?}"
        );
    }

    let mut seed = 0x903b_a887_2672_1f41;
    let mut count = 0;
    take_work();
    for i in 0..1_000_000 {
        let mut a = Vec::new();
        let mut b = Vec::new();
        if i < 256 {
            a.push(i as u8);
        } else if i % 8192 == 0 {
            a.resize(4096, b'.');
        } else {
            let depth = sample(&mut seed) % 7;
            for j in 0..depth {
                if j > 0 {
                    a.extend_from_slice([b"/".as_slice(), b"//", b"/./"][sample(&mut seed) % 3]);
                }
                component(&mut seed, &mut a);
            }
        }
        match sample(&mut seed) % 4 {
            0 => b.extend_from_slice(&a),
            1 => {
                b.extend_from_slice(&a);
                b.extend_from_slice(b"//./");
            }
            2 => {
                b.extend_from_slice(b"./");
                b.extend_from_slice(&a);
            }
            _ => component(&mut seed, &mut b),
        }
        one(&a, &b, i);
        count += 1;
    }
    fs::write(
        std::env::var_os("FH_GENERATED_PATHS").unwrap(),
        count.to_string(),
    )
    .unwrap();
}
