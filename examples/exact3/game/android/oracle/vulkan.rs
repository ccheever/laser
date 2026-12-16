use exact_game_android::*;
use exact_game_mount::Closure;
use exact_gpu_device::{Capabilities, SurfaceId};
use std::cell::Cell;
use std::io::Write;

struct Device(u8, Cell<u16>);
impl DetachDevice for Device {
    fn is_lost(&self) -> bool {
        let after = self.1.get() == 34;
        self.1.set(self.1.get() * 10 + if after { 5 } else { 3 });
        self.0 & (if after { 8 } else { 2 }) != 0
    }
    fn detach_surface(&mut self, id: SurfaceId) -> Result<(), String> {
        assert_eq!(id, SurfaceId(1));
        self.1.set(self.1.get() * 10 + 4);
        if self.0 & 4 != 0 {
            Err("device refused".into())
        } else {
            Ok(())
        }
    }
}
pub fn answers() {
    let mut dst = std::fs::File::create("vulkan.bin").unwrap();
    for bits in 0..16 {
        let mut d = Device(bits, Cell::new(0));
        let mut attached = bits & 1 != 0;
        let reply = match detach_surface(&mut attached, &mut d) {
            Ok(Closure::Released) => 0,
            Ok(Closure::DeviceLost) => 1,
            Err(e) => {
                assert_eq!(e.0, "device refused");
                2
            }
        };
        dst.write_all(&[
            bits & 1,
            bits & 2,
            bits & 4,
            bits & 8,
            reply,
            attached as u8,
        ])
        .unwrap();
        dst.write_all(&d.1.get().to_le_bytes()).unwrap();
    }
    let mut seed = 4;
    for bits in [0, 1257, 2027, u32::MAX]
        .into_iter()
        .chain((0..32).map(|i| 1 << i))
        .chain((0..64).map(|_| super::random(&mut seed)))
    {
        dst.write_all(&bits.to_le_bytes()).unwrap();
        dst.write_all(&select_capabilities(Capabilities(bits)).0.to_le_bytes())
            .unwrap();
    }
}
