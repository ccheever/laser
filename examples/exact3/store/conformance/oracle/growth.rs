// A private reference directory can receive more than the generator's
// usual key pool. Compare both directions with the real memory store.
#[cfg(test)]
mod reference_growth {
    use super::*;
    fn exercise(count: u32, length: usize) {
        let path = Path::new("reference");
        let model = reference::Directory::default();
        let stock = Directories::default();
        let mut a = model.open(path, 1).unwrap();
        let mut b = stock.open(path, 1).unwrap();
        for start in [0, count] {
            let batch = Batch::new((start..start + count).map(|i| {
                Operation::Put(i.to_be_bytes().to_vec(), vec![i.to_le_bytes()[0]; length])
            }))
            .unwrap();
            let expected = b.commit(&batch, Durability::Strict);
            assert_eq!(a.commit(&batch, Durability::Strict), expected);
            expected.unwrap();
            for reverse in [false, true] {
                for limit in [279, 280, 281, usize::MAX] {
                    let r = Range {
                        reverse,
                        limit,
                        ..ALL
                    };
                    let collect = |s: &dyn Store| {
                        let mut v = Vec::new();
                        s.range(r, &mut |k, b| {
                            v.push((k.to_vec(), b.to_vec()));
                            true
                        })
                        .unwrap();
                        v
                    };
                    let (actual, want) = (collect(&a), collect(&b));
                    assert_eq!(actual.len(), want.len());
                    assert_eq!(actual, want);
                }
            }
        }
    }

    #[test]
    fn large_value() {
        exercise(1, 131073);
    }

    #[test]
    fn many_rows() {
        exercise(281, 1);
    }

    #[test]
    fn loan_pages() {
        let mut keys = KeyLoans::default();
        let original: Vec<_> = (0..257u32).map(u32::to_be_bytes).collect();
        for key in &original {
            keys.append(key);
        }
        assert_eq!(keys.0.len(), 2);
        for _ in 0..5 {
            keys.append(&[7; 1024]);
        }
        assert_eq!(keys.0.len(), 3);
        let found = keys.keys();
        assert_eq!(found[..257], original);
        assert_eq!(found[257..], [&[7u8; 1024][..]; 5]);

        let mut tape = Tape::default();
        let value = vec![3; 65536 - 13];
        tape.append(b"a", &value, Ok(vec![]));
        assert!(tape.pages.is_empty());
        tape.append(b"b", &[], Ok(vec![]));
        assert_eq!(tape.pages.len(), 1);
        tape.append(b"c", &value, Ok(vec![]));
        let got = tape.finish(Ok(()), |k, v, _| (k[0], v.len())).unwrap();
        assert_eq!(got, [(b'a', value.len()), (b'b', 0), (b'c', value.len())]);

        let mut tape = Tape::default();
        tape.append(b"a", &value, Ok(vec![]));
        tape.append(b"b", &[], Err(Refusal::Busy));
        tape.append(b"c", &value, Err(Refusal::Full));
        assert_eq!(tape.finish(Ok(()), |_, _, _| ()), Err(Refusal::Busy));
    }
}
