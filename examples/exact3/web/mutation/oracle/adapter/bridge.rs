include!(env!("BINDINGS"));

pub fn checked(n: i64) -> Result<usize, String> {
    if n >= 0 {
        return Ok(n as usize);
    }
    let mut bytes = vec![0; 512];
    let len = usize::try_from(web_mutation_error(n, &mut bytes).unwrap())
        .unwrap_or_else(|_| panic!("invalid mutation ABI status {n}"));
    bytes.truncate(len);
    Err(String::from_utf8(bytes).unwrap())
}

pub fn write(size: usize, mut call: impl FnMut(&mut [u8]) -> Result<i64,LaserError>)
    -> Result<String,String>
{
    let mut bytes=vec![0; size.clamp(32,u32::MAX as usize)];
    loop {
        let n=call(&mut bytes).unwrap();
        if n<=-100 {
            bytes.truncate((-100-n) as usize);
            return Err(String::from_utf8(bytes).unwrap());
        }
        if n != -1 {
            let len=checked(n)?;
            assert!(len<=bytes.len());
            bytes.truncate(len);
            return Ok(String::from_utf8(bytes).unwrap());
        }
        assert!(bytes.len()<u32::MAX as usize);
        bytes.resize(bytes.len().saturating_mul(2).min(u32::MAX as usize),0);
    }
}

// Test instrumentation only. Record the return from the actual generated
// call, including failures, before converting its status into a Rust Result.
pub fn trace(name: &str) {
    use std::io::Write;
    if let Ok(path) = std::env::var("MUTATION_CALLS") {
        let thread = std::thread::current();
        let line = format!("{}\t{}\n",thread.name().unwrap_or("?"),name);
        std::fs::OpenOptions::new().append(true).open(path).unwrap()
            .write_all(line.as_bytes()).unwrap();
    }
}

pub fn bypass(name:&str)->bool {
    if std::env::var("MUTATION_BYPASS").as_deref()==Ok(name) {
        eprintln!("bypassed {name}");
        return true;
    }
    false
}
