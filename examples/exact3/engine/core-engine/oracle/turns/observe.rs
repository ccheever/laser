// Test-only observer. One file per libtest thread, no shared call order.
std::thread_local! {
    static TAPE: std::cell::RefCell<std::io::BufWriter<std::fs::File>> = {
        let path = std::path::PathBuf::from(std::env::var_os("CE_TURNS").unwrap())
            .join(std::thread::current().name().unwrap());
        std::cell::RefCell::new(std::io::BufWriter::new(std::fs::File::create_new(path).unwrap()))
    };
}

fn ce_record(bits: &[bool], path: u32) {
    use std::io::Write;
    let row = bits.iter().enumerate().fold(path << 9, |n, (i,b)| n | ((*b as u32) << i));
    TAPE.with(|out| out.borrow_mut().write_all(&row.to_le_bytes()).unwrap());
}
