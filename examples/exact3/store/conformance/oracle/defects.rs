pub fn results() {
    drive(&Recording(Directories::default()), Path::new("probe"), 0, 0).unwrap();
    use Defect::*;
    for defect in [
        Reverse,
        Limit,
        Inclusive,
        NoDeletes,
        FirstWrite,
        SortedMany,
        RefusedPrefix,
        Superseded,
        NestedMany,
        TruncatedValue,
        OwesForever,
        GrowsReclaimable,
    ] {
        let mismatch = (0..4)
            .find_map(|seed| {
                let wrong = WrongFactory {
                    defect,
                    directories: Directories::default(),
                };
                drive_with_batch(&&wrong, Path::new("test"), seed, 400, false, |ops| {
                    wrong.batch(ops)
                })
                .err()
            })
            .unwrap();
        println!("defect {defect:?} {mismatch}");
    }
    let wrong = WrongFactory {
        defect: IndependentMany,
        directories: Directories::default(),
    };
    let dir = Path::new("interleave");
    let mut reader = (&wrong).open(dir, 1).unwrap();
    let writer = (&wrong).open(dir, 1).unwrap();
    let mismatch =
        drive_interleaved_many(&mut reader, writer, |reader, keys, mut writer, changes| {
            reader.after_get.replace(Some(Box::new(move || {
                writer.commit(&changes, Durability::Strict)
            })));
            reader.get_many(keys)
        })
        .unwrap_err();
    println!("defect IndependentMany {mismatch}");
    let memory = Directories::default();
    let p = Path::new("stale");
    let mut old = memory.open(p, 42).unwrap();
    let mut new = memory.open(p, 43).unwrap();
    let batch = Batch::new([
        Operation::Put(vec![1], vec![7]),
        Operation::Put(vec![1], vec![8]),
        Operation::Put(vec![2], vec![9]),
    ])
    .unwrap();
    let Err(Refusal::Superseded {
        requested,
        recorded,
    }) = old.commit(&batch, Durability::Strict)
    else {
        panic!()
    };
    new.commit(&batch, Durability::Strict).unwrap();
    let mut values = Vec::new();
    new.range(ALL, &mut |_, v| {
        values.extend_from_slice(v);
        true
    })
    .unwrap();
    println!("model {requested} {recorded} {} {}", values[0], values[1]);
}
