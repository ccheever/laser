fn bulk() {
    for (total, distinct, pad) in [
        (5500u64, false, "x".repeat(4096)),
        (1000, true, "short".into()),
        (8000, true, "short".into()),
    ] {
        let mut store = AbandonedStore::default();
        let stride = if distinct { 1 } else { 10 };
        println!("pub fn test_ses_archive_churn_{total}() -> bool:");
        println!("\tfacets fuel\n\tvar a: FixedArray[u64,27200]=fixed_new()\n\tvar f: FixedArray[u64,80000]=fixed_new()");
        println!("\tif not ses_archive_new(edit s: a.as_mut_slice(), ram: SES_ARCHIVE_RAM, disk: SES_ARCHIVE_DISK, session: 42, epoch: 5): return false");
        println!(
            "\tvar length: u64=0\n\tvar seq: u64=0\n\tfor j in 0..<{total}:\n\t\tlet i=as_u64(j)+1"
        );
        if distinct {
            println!("\t\tlet owner=i");
        } else {
            println!("\t\tlet owner: u64=7");
        }
        let mut previous = 0;
        for i in 1..=total {
            let mut e = make_entry(i, i * stride, &pad);
            if distinct {
                e.capability.owner = i;
            }
            let last = store.active_segment;
            let bytes = store.segments[last].bytes;
            store.insert(e);
            let current = store.active_segment;
            let len = store.segments[current].bytes - if current == last { bytes } else { 0 };
            if len != previous {
                println!("\t\tif i=={i}: length={len}");
                previous = len;
            }
        }
        println!("\t\tif i>1024: seq+=1");
        println!("\t\tif not ses_archive_trace_put(edit s: a.as_mut_slice(), edit files: f.as_mut_slice(), ticket: i, gen: i*{stride}, owner:, length:, seq:, tomb: false): return false");
        println!("\t\tif ses_archive_ram_len(a.as_slice())>1024 or ses_archive_disk_bytes(a.as_slice())>16777216: return false");
        println!("\tif ses_archive_ram_len(a.as_slice())!={} or ses_archive_disk_bytes(a.as_slice())!={} or ses_archive_expired_count(a.as_slice())!={}: return false",
            store.ram_ring.len(),store.segments[0].bytes+store.segments[1].bytes,store.expired_count);
        for (t, g, session, owner) in if distinct {
            vec![(1, 1, 42, 1), (total, total, 42, total)]
        } else {
            vec![
                (1, 10, 42, 7),
                (1, 15, 42, 7),
                (1, 10, 999, 7),
                (1, 10, 42, 999),
            ]
        } {
            let c = CapabilityInfo {
                session,
                owner,
                ticket: t,
                generation: g,
                kind: Kind::OneShot,
            };
            let found = store.get_ram(t, g).is_some_and(|x| x.capability == c)
                || store.is_evicted_holder(&c);
            println!("\tif ses_archive_check(s: a.as_slice(), session: {session}, generation: {g}, owner: {owner}, kind: 0, ticket: {t}, include_ram: true)!={found}: return false");
        }
        if !distinct {
            for (t, g) in [(1, 10), (1, 15), (5500, 55000), (4000, 40000)] {
                let (tag, uncertain) = match store.lookup_why(t, Some(g)) {
                    AbandonedLookup::Found(q) => {
                        assert_eq!(q.ticket, t);
                        (0, false)
                    }
                    AbandonedLookup::Expired(x) => (1, x.uncertain),
                    AbandonedLookup::NotFound => (3, false),
                    _ => panic!("stock read failed"),
                };
                let seq = if tag == 0 && store.get_ram(t, g).is_none() {
                    t
                } else {
                    0
                };
                println!("\tif not ses_archive_trace_find(edit s: a.as_mut_slice(), edit files: f.as_mut_slice(), ticket: {t}, gen: {g}, exact: true, fault: 0, tag: {tag}, uncertain: {uncertain}, reference: {}, seq: {seq}): return false",store.has_reference(t,g));
            }
        }
        println!(
            "\treturn ses_archive_trace_close(edit s: a.as_mut_slice(), dir: {})",
            store.spill.is_some()
        );
    }
}
