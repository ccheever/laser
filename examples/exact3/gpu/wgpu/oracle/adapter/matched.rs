#[path = "../../measurements/quads.rs"]
mod quads;

fn main() {
    let mut device = None;
    let mut args = None;
    let mut dir = None;
    let mut bytes = None;
    let mut after = 0;
    let mut present = false;
    let mut text = [0; 64];
    loop {
        let request = wgpu_ffi::wg_example(after, present, &mut text).unwrap();
        after = request as u32;
        let value = std::str::from_utf8(&text[..(request >> 32) as usize]).unwrap();
        match after {
            0 => return,
            1 => {
                let opened = pollster::block_on(exact_gpu_wgpu::WgpuDevice::new(Default::default()));
                present = opened.is_ok();
                device = Some(opened);
            }
            2 => {
                let mut argv = std::env::args_os().skip(1);
                dir = argv.next().map(std::path::PathBuf::from);
                present = dir.is_some();
                args = Some(argv);
            }
            3 => present = args.as_mut().unwrap().next().is_some(),
            4 => {
                let read = std::fs::read(dir.as_ref().unwrap().join(value));
                present = read.is_ok();
                bytes = Some(read);
            }
            5 => quads::check(device.as_mut().unwrap().as_mut().unwrap(), bytes.as_ref().unwrap().as_ref().unwrap()),
            8 => { device.take().unwrap().unwrap(); }
            9 => { bytes.take().unwrap().unwrap(); }
            6 | 7 => panic!("{value}"),
            _ => unreachable!(),
        }
    }
}
