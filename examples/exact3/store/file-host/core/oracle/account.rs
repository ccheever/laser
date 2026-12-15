#[test]
fn fh_core_account() {
    use std::io::Write;
    let mut out = fs::File::create(std::env::var_os("FH_ACCOUNT_TRACE").unwrap()).unwrap();
    for base in [0, 17, u64::MAX] {
        for injected in [false, true] {
            for op in [9, 11, 13, 17, 22, 23, 103] {
                for amount in [0, 1, 512, 513] {
                    let root = tempfile::tempdir().unwrap();
                    let src = root.path().join("one");
                    let dst = root.path().join("two");
                    let file = File::create(&src).unwrap();
                    let mut n = Names::default();
                    n.io = Io {
                        renames: base,
                        unlinks: base,
                        directory_syncs: base,
                        sync_calls: base,
                        write_calls: base,
                        write_bytes: base,
                        fill_log_bytes: base,
                        run_allocations: base,
                        run_allocated_bytes: base,
                        ..Default::default()
                    };
                    if injected {
                        n.inject(|_| Some(io::ErrorKind::PermissionDenied));
                    }
                    let start = if op == 23 { amount / 2 } else { 0 };
                    let _result = match op {
                        9 => n.unlink(&src),
                        11 => n.rename(&src, &dst),
                        13 => n.put(&file, start, &vec![3; amount as usize]),
                        17 => n.barrier(&file),
                        22 => n.directory(root.path()),
                        23 => n.reserve_run(&file, start, amount),
                        103 => n.try_fill(&file, start, amount),
                        _ => unreachable!(),
                    };
                    let io = n.io;
                    writeln!(
                        out,
                        "account {op} {base} {start} {amount} {} {} {} {} {} {} {} {} {} {}",
                        u8::from(injected),
                        io.renames,
                        io.unlinks,
                        io.directory_syncs,
                        io.sync_calls,
                        io.write_calls,
                        io.write_bytes,
                        io.fill_log_bytes,
                        io.run_allocations,
                        io.run_allocated_bytes
                    )
                    .unwrap();
                }
            }
        }
    }
}
