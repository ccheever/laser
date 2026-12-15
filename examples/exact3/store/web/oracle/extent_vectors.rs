fn extent_vectors() {
    use crate::space::literal;
    let mut store = example();
    let p = store.parts.as_mut().unwrap();
    let mut files = Fixture::new();
    p.store = 0;
    let f = RunFile::stated(9, 123, 64, 12);
    let mut j = 0;
    for length in [0u64, 63, 64, 65, 112] {
        for allocated in [12, 64, 150] {
            for (prev, charged) in [(0, 0), (88, 55), (64, 200)] {
                p.lengths.borrow_mut().insert(9, prev);
                p.allocations.borrow_mut().insert(9, charged);
                files.bytes.borrow_mut().insert(9, vec![0; length as usize]);
                files.allocated.set(Some(allocated));
                let ok = p.measure(&mut files, &f).is_ok();
                let seen = p.lengths.borrow()[&9];
                let kept = p.allocations.borrow()[&9];
                case("runextent", j);
                j += 1;
                println!("\tvar known: FixedArray[u64,2]=fixed_new()\n\tknown[0]={prev}\n\tknown[1]={charged}");
                println!("\tif sw_extent_measure(edit known: known.as_mut_slice(), published: 64, length: {length}, allocated: {allocated})!={ok}: return false");
                println!("\treturn known[0]=={seen} and known[1]=={kept}");
            }
        }
    }
    files.allocated.set(None);
    for (i, (available, length, fail)) in [
        (false, 0, 0),
        (true, 0, 0),
        (true, 1, 0),
        (true, 16, 0),
        (true, 0, 3),
    ]
    .into_iter()
    .enumerate()
    {
        files.fail.set(fail);
        files.bytes.borrow_mut().remove(&9);
        if available {
            files.bytes.borrow_mut().insert(9, vec![0; length]);
        }
        let status = match ready(&mut files, 9) {
            Ok(false) => 0,
            Ok(true) => 1,
            Err(Refusal::CannotRecover(_)) => 2,
            Err(Refusal::HostFailure(_)) => 3,
            _ => unreachable!(),
        };
        case("runready", i);
        println!(
            "\treturn sw_extent_ready(error: {}, length: {length})=={status}",
            if fail != 0 {
                2
            } else {
                usize::from(!available)
            }
        );
    }
    let mut i = 0;
    for mode in 0..10 {
        for values in [false, true] {
            for ask in [None, Some(false), Some(true)] {
                let mut files = Fixture::new();
                let mut bytes = super::run_header(0, if mode == 7 { 100 } else { 123 }, values);
                if mode == 6 {
                    bytes[4] ^= 1;
                }
                if mode == 5 || mode == 9 {
                    bytes.pop();
                }
                files.bytes.borrow_mut().insert(9, bytes.clone());
                p.files.clear();
                if mode != 1 {
                    p.files.insert(9, RunFile { values, ..f });
                }
                p.measuring = mode != 2 && mode != 9;
                p.checked.borrow_mut().clear();
                p.lengths.borrow_mut().clear();
                p.allocations.borrow_mut().clear();
                if mode == 3 || mode == 8 {
                    p.checked.borrow_mut().insert(9);
                }
                if mode == 4 || mode == 8 {
                    p.lengths.borrow_mut().insert(9, 64);
                }
                p.read.set(7);
                for _ in 0..2 {
                    files.calls.borrow_mut().clear();
                    files.singles.borrow_mut().clear();
                    let checked = p.checked.borrow().contains(&9);
                    let measured = p.lengths.borrow().contains_key(&9);
                    let before = p.read.get();
                    let status = match p.check(&mut files, 9, ask) {
                        Ok(()) => 0,
                        Err(Refusal::CannotRecover(reason)) => match reason.as_str() {
                            "a table names a run file the root does not" => 5,
                            "a read names a run file of the other kind" => 6,
                            "a run file is shorter than its published end" => 1,
                            "required file bytes are missing" => 2,
                            _ => 3,
                        },
                        _ => unreachable!(),
                    };
                    case("runcheck", i);
                    i += 1;
                    println!("\treturn sw_test_extent_check(header: {}, named: {}, values: {values}, kind: {}, measuring: {}, measured: {measured}, checked: {checked}, before: {before}, reads: {}, queries: {}, status: {status}, charge: {}, known: {}, pinned: {})",literal(&bytes),mode!=1,ask.map_or(0,|v|1+u32::from(v)),p.measuring,files.singles.borrow().len(),files.calls.borrow().len(),p.read.get(),p.lengths.borrow().contains_key(&9),p.checked.borrow().contains(&9));
                }
            }
        }
    }
    let mut i = 0;
    for count in [0, 1, 63, 64, 65, 70, 128, 129] {
        for stride in [1, 3, 7] {
            let mut files = Fixture::new();
            p.measuring = true;
            p.tails = Some(4);
            p.files.clear();
            p.checked.borrow_mut().clear();
            p.lengths.borrow_mut().clear();
            for j in 0..count {
                let number = 4 + 2 * j;
                if j % 5 == 1 {
                    p.lengths.borrow_mut().insert(number, 64);
                }
                p.files.insert(
                    number,
                    RunFile {
                        number,
                        referenced: u64::from(j % stride != 0),
                        ..f
                    },
                );
                files
                    .bytes
                    .borrow_mut()
                    .insert(number, super::run_header(0, 123, false));
            }
            while let Some(from) = p.tails {
                files.calls.borrow_mut().clear();
                files.singles.borrow_mut().clear();
                let done = p.count_tails(&mut files).unwrap();
                let calls = files
                    .calls
                    .borrow()
                    .iter()
                    .map(|n| ((n - 4) / 2) as u8)
                    .collect::<Vec<_>>();
                case("runtails", i);
                i += 1;
                println!("\treturn sw_test_extent_pass(start: {}, count: {count}, stride: {stride}, want: {}, headers: {}, done: {done}, next: {})",(from-4)/2,literal(&calls),files.singles.borrow().len(),p.tails.unwrap_or_default());
            }
        }
    }
}
