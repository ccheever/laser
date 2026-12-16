// The original main is inserted verbatim. Only its effects are observed.
// Use real OS arguments and file reads. Supply a device result and stop
// at the boundary of the separate measurements crate.
mod host {
    pub use std::path;
    pub mod env {
        pub struct Args(std::env::ArgsOs, bool);
        pub fn args_os() -> Args { Args(std::env::args_os(), true) }
        impl Iterator for Args {
            type Item = std::ffi::OsString;
            fn next(&mut self) -> Option<Self::Item> {
                let item = self.0.next();
                if !self.1 { eprintln!("EFFECT arg {}", item.is_some()); }
                self.1 = false;
                item
            }
        }
    }
    pub mod fs {
        pub fn read(path: std::path::PathBuf) -> std::io::Result<Vec<u8>> {
            let result = std::fs::read(&path);
            eprintln!("EFFECT read {} {}", result.is_ok(), path.file_name().unwrap().to_str().unwrap());
            result
        }
    }
}
mod example {
    use crate::host as std;
    mod exact_gpu_wgpu {
        pub struct WgpuDevice;
        impl WgpuDevice {
            pub fn new(_: ()) -> Result<Self, &'static str> {
                let ok = ::std::env::var_os("WG_FAIL_OPEN").is_none();
                eprintln!("EFFECT open {ok}");
                if ok { Ok(Self) } else { Err("open failed") }
            }
        }
    }
    mod pollster { pub fn block_on<T>(value: T) -> T { value } }
    mod quads {
        pub fn check(_: &mut super::exact_gpu_wgpu::WgpuDevice, bytes: &[u8]) {
            assert_eq!(bytes, b"fixture");
            eprintln!("EFFECT check false");
        }
    }
    // ORIGINAL_MAIN
    pub fn run() { main() }
}
fn main() { example::run() }
