use crate::{commands, k::*};
use exact_gpu_painter::*;
pub fn aliased(
    r: [f32; 4],
    t: Transform,
    [w, y]: [u32; 2],
    left: &mut Allowance,
) -> Result<Path, Exhausted> {
    let mut h = vec![0; 512];
    cp_new(&mut h, w, y, false).unwrap();
    h[11] = left.0 as u64;
    let mut q = r.map(|v| v.to_bits() as u64).to_vec();
    q.extend(t.0.map(|v| f64::from(v).to_bits()));
    loop {
        match cp_clear(&mut h, &q).unwrap() {
            0 => {
                left.0 = h[11] as usize;
                return Ok(commands::path(&h, h[85] as usize));
            }
            1000 => {
                crate::translate::grow(&mut h)?;
                cp_new(&mut h, w, y, false).unwrap();
                h[11] = left.0 as u64;
            }
            _ => return Err(Exhausted),
        }
    }
}
