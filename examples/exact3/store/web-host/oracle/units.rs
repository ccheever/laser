// Alternate valid, short, stale, torn and forward-layout units against
// the original pool's classifier. Cache one borrowed raw page per trial.
#[path = "store/web-host/src/pool.rs"]
mod adapted;
#[path = "original_pool.rs"]
mod reference;
use exact_store_files::{FileInventory, FileLayer, Refusal};
#[derive(Clone, Copy)]
struct Page<'a>(&'a [u8; 4096], u64);
impl FileLayer for Page<'_> {
    fn len(&mut self, _: u32) -> Result<u64, Refusal> {
        Ok(self.1)
    }
    fn read(&mut self, f: u32, at: u64, out: &mut [u8]) -> Result<(), Refusal> {
        assert_eq!((f, at, out.len()), (2, 0, 4096));
        out.copy_from_slice(self.0);
        Ok(())
    }
    fn write(&mut self, _: u32, _: u64, _: &[u8]) -> Result<(), Refusal> {
        unreachable!()
    }
    fn truncate(&mut self, _: u32, _: u64) -> Result<(), Refusal> {
        unreachable!()
    }
    fn flush(&mut self, _: u32) -> Result<(), Refusal> {
        unreachable!()
    }
}
fn main() {
    let mut seed = 31u64;
    let mut unit = [0; 4096];
    let mut results = [0u32; 3];
    for i in 0..1_000_000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let number = match i % 10 {
            0 => 0,
            1 => 1,
            2 => u32::MAX,
            _ => (seed >> 32) as u32,
        };
        let version = if i % 11 == 0 { number } else { 1 };
        unit[..8].copy_from_slice(b"ExPF\r\n\x1a\0");
        unit[8..12].copy_from_slice(&version.to_le_bytes());
        unit[12..16].copy_from_slice(&number.to_le_bytes());
        let mut crc = !0u32;
        for b in &unit[..16] {
            crc ^= *b as u32;
            for _ in 0..8 {
                crc = (crc >> 1) ^ (0x82f63b78 & (crc & 1).wrapping_neg());
            }
        }
        unit[16..20].copy_from_slice(&(!crc).to_le_bytes());
        let length = match i % 13 {
            0 => 0,
            1 => 1,
            2 => 4095,
            3 => 4097,
            _ => 4096,
        };
        let bit = if i % 3 == 0 {
            (seed % 32768) as usize
        } else {
            (seed % 160) as usize
        };
        let mask = if i % 7 < 3 { 1 << (bit % 8) } else { 0 };
        unit[bit / 8] ^= mask;
        let page = Page(&unit, length);
        let a = reference::Pool::new(page, 8192);
        let b = adapted::Pool::new(page, 8192);
        let left = a.scan(1);
        assert_eq!(left, b.scan(1), "trial {i} bit {bit} length {length}");
        assert_eq!(a.held(), b.held());
        let held = a.present();
        assert_eq!(held, b.present(), "trial {i}");
        results[if left.is_err() {
            0
        } else if held.len() == 2 {
            1
        } else {
            2
        }] += 1;
        unit[bit / 8] ^= mask;
    }
    println!("{results:?}");
}
