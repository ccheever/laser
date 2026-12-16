        let (entry, _) = self.saved_column(id)?;
        // saved_column already invokes the factory for the shape. As in
        // Rust, construct a store only for a nonempty run, before budgets.
        let store = (n != 0).then(|| {
            exact_game_store::Store::new(64, vec![(ListId(0), vec![(entry.kind)(64)])])
        });
        let (payload, offset) = store.as_ref().map_or((0, 0), |store| {
            let kind = store.columns()[0].kind();
            let (stride, rows, class, owned, drops, codec, layout) = kind.schema_layout();
            let saved = crate::gc::gc_schema_kind(kind.id(), stride, rows, class, owned, drops,
                                                   codec, &layout).unwrap();
            assert_eq!(saved.rows, 64);
            (saved.size - saved.offset, saved.offset)
        });
        let mut header = [0; 12];
        let plan = crate::gc::gc_registration_plan_rows(
            n, bytes.len() as u64, payload, offset, &mut header,
        ).unwrap();
        if plan.code != 0 {
            assert_eq!(plan.code, 2);
            let what = match plan.why {
                7 => "no row",
                9 => "table row count exceeds remaining input bytes",
                10 => "table allocation exceeds remaining input budget",
                _ => panic!("bad run plan"),
            };
            return Some(Err(DecodeError::Invalid { at: plan.at as usize, what }));
        }
        if plan.written == 0 { return Some(Ok(0)); }
        let run = &header[..plan.written as usize];
        // Feed the registered codec the original stream exactly once. A
        // structural pre-read could mask a custom error in an earlier row.
        let store = store.expect("nonempty K run");
        let mut made = Writer::new();
        made.u32(n);
        made.raw(run);
        for _ in 0..n { made.u32(0); }
        made.raw(run);
        Some((|| {
            let mut loaded = store.decode_allocator(&mut Reader::new(made.as_bytes()))?;
            let input = [run, bytes].concat();
            let mut reader = Reader::new(&input);
            store.decode_column(&mut loaded, 0, &mut reader)?;
            reader.finish()?;
            let mut column = Writer::new();
            let opened = exact_game_store::Store::open(&loaded);
            opened.columns()[0].encode(&mut column, std::panic::Location::caller());
            to.raw(&column.as_bytes()[run.len()..]);
            Ok(reader.position() - run.len())
        })())
