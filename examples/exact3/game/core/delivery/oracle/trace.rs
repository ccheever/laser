// Only the fixture harvest is instrumented. Compare the native adapter's
// observations separately from running the original suite without tracing.
use crate::{data, Cue, Data, Message};
use std::io::{BufWriter, Write};

thread_local! {
    static TRACE: Option<std::cell::RefCell<BufWriter<std::fs::File>>> = {
        let path = std::env::var_os("GC_TRACE");
        let thread = std::thread::current();
        thread.name().and_then(|name| {
            path.map(|folder| {
                let file = std::path::Path::new(&folder).join(name.replace("::", "_"));
                std::cell::RefCell::new(BufWriter::new(std::fs::File::create(file).unwrap()))
            })
        })
    };
}

pub fn emit(tag: u8, previous: u64, digest: u64, steps: u64, value: &impl Data) {
    TRACE.with(|trace| {
        if let Some(trace) = trace {
            let mut out = trace.borrow_mut();
            let bytes = data::encode(value);
            out.write_all(&[tag]).unwrap();
            for n in [previous, digest, steps] {
                out.write_all(&n.to_le_bytes()).unwrap();
            }
            out.write_all(&u32::try_from(bytes.len()).unwrap().to_le_bytes()).unwrap();
            out.write_all(&bytes).unwrap();
        }
    })
}

pub fn take(confirmed: u64, digest: u64, m: &Vec<Message>, c: &Vec<Cue>) {
    emit(3, confirmed, digest, m.len() as u64, m);
    emit(4, confirmed, digest, c.len() as u64, c);
}
