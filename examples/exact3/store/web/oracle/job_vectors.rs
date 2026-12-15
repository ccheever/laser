pub(super) fn cases() {
    use super::super::parts::table::Sums;
    use super::{case, example, Fixture, Run, RunFile};
    use crate::format::checksum;
    let mut index = 0;
    for (total, duplicate) in [
        (1, false),
        (2, false),
        (4, false),
        (7, false),
        (1, true),
        (2, true),
        (4, true),
        (7, true),
    ] {
        let mut native = example();
        let p = native.parts.as_mut().unwrap();
        let mut files = Fixture::new();
        let mut bytes = super::super::run_header(0, 123, false);
        bytes.resize(4096, 0);
        let mut refs = vec![];
        for j in 0..total {
            let mut image = vec![0; PAGE];
            image[2] = 1;
            image[60..66].copy_from_slice(&[1, 0, j, 1, 0, j]);
            let sum = checksum(&[&image[..PAGE - 4]]);
            image[PAGE - 4..].copy_from_slice(&sum.to_le_bytes());
            let at = Ref {
                file: 9,
                offset: bytes.len() as u64,
                checksum: sum,
            };
            refs.push(at);
            bytes.extend(image);
            bytes.resize(bytes.len() + 7 * PAGE, 0);
        }
        let len = bytes.len() as u64;
        files.bytes.borrow_mut().insert(9, bytes);
        p.files.insert(9, RunFile::stated(9, 123, len, 0));
        for (i, &at) in refs.iter().rev().enumerate() {
            p.list.push(Run::new(at, Sums::default(), None));
            if duplicate && i % 2 == 0 {
                p.list.push(Run::new(at, Sums::default(), None));
            }
        }
        for room in [0u64, 4095, 4096, 4159, 4160, 8192, 524288] {
            let mut job = p.job_pages.borrow_mut();
            job.clear();
            drop(job);
            p.checked.borrow_mut().clear();
            *p.pages.borrow_mut() = Default::default();
            p.read.set(524288 - room);
            p.call_from = 0;
            p.read_stalled.set(false);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                p.prepare_tables(&mut files)
            }));
            let panicked = result.is_err();
            let done = match result {
                Ok(answer) => answer.unwrap(),
                Err(error) => {
                    let msg = error
                        .downcast_ref::<String>()
                        .map(String::as_str)
                        .or_else(|| error.downcast_ref::<&str>().copied())
                        .unwrap();
                    assert!(duplicate && msg.contains("already borrowed"), "{msg}");
                    false
                }
            };
            let job = p.job_pages.borrow();
            case("jobpin", index);
            index += 1;
            println!("\tvar state: FixedArray[u32,3]=fixed_new()\n\tvar pins: FixedArray[u64,32]=fixed_new()\n\tvar stack: FixedArray[u64,64]=fixed_new()\n\tvar request: FixedArray[u64,5]=fixed_new()");
            println!("\tif sw_job_pin(edit state: state.as_mut_slice(), edit pins: pins.as_mut_slice(), file: 9, offset: 0)!=SW_NONE: return false");
            println!("\tif not sw_job_reset(edit state: state.as_mut_slice(), start: true): return false");
            for run in p.list.iter().rev() {
                let at = run.root;
                println!("\tif not sw_job_push(edit state: state.as_mut_slice(), edit stack: stack.as_mut_slice(), file: {}, offset: {}, sum: {}, expected: SW_NONE): return false",at.file,at.offset,at.checksum);
            }
            println!("\tlet op=sw_test_job_pages(edit state: state.as_mut_slice(), edit pins: pins.as_mut_slice(), stack: stack.as_slice(), edit request: request.as_mut_slice(), room: {room})");
            println!(
                "\tif (op==1)!={panicked} or (op==0)!={done} or state[1]!={} or state[2]!={}: return false",
                job.pages.len(),
                job.pending.len()
            );
            if let Some((at, _)) = job.pending.last() {
                println!("\tif request[0]!={} or request[1]!={} or request[2]!={} or request[3]!=4294967295: return false",at.file,at.offset,at.checksum);
            }
            for at in &refs {
                println!("\tif (sw_job_lookup(state: state.as_slice(), pins: pins.as_slice(), file: {}, offset: {})!=SW_NONE)!={}: return false",at.file,at.offset,job.get(*at).unwrap().is_some());
            }
            println!("\treturn sw_job_reset(edit state: state.as_mut_slice(), start: false) and state[0]==0 and state[1]==0 and state[2]==0");
        }
    }
}
