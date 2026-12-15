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
}
