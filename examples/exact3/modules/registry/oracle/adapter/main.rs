use exact_module_registry::{k, write_declarations};
fn main() {
    let argc = std::env::args_os().len().try_into().unwrap();
    let mut dst = vec![0; 128];
    let mut finished = false;
    let mut errors = String::new();
    loop {
        match k::mr_main(argc, finished, errors.as_bytes(), &mut dst).unwrap() {
            -1 => {
                errors =
                    exact_module_registry::messages(write_declarations().err().unwrap_or_default());
                finished = true;
            }
            -2 => exact_module_registry::grow(&mut dst),
            0 => return,
            n => {
                eprint!("{}", std::str::from_utf8(&dst[..n as usize]).unwrap());
                std::process::exit(1)
            }
        }
    }
}
