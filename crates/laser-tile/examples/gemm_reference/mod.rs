//! GEMM-specific CPU oracle, preserving the tile interpreter's summation order.
use laser_tile::*;
mod serial;

pub fn reference(instance: &Instance, buffers: &Buffers) -> Result<Buffers> {
    let f16 = parse(include_str!("../gemm.tile"))?;
    let bf16 = parse(include_str!("../gemm_bf16.tile"))?;
    if instance.kernel() != &f16 && instance.kernel() != &bf16 {
        return Err(Diagnostic {
            code: "E_UNSUPPORTED",
            message: "tune_gemm accepts the GEMM example or its bf16 variant".into(),
        });
    }
    let widen = |buffer: &Buffer| -> Vec<f32> {
        match buffer {
            Buffer::F16(v) => v.iter().map(|b| f16_to_f32(*b)).collect(),
            Buffer::BF16(v) => v.iter().map(|b| bf16_to_f32(*b)).collect(),
            _ => unreachable!(),
        }
    };
    let [m, k] = instance.buffer_types()["A"].shape;
    let n = instance.buffer_types()["B"].shape[1];
    let c = serial::product(&widen(&buffers["A"]), &widen(&buffers["B"]), m, n, k);
    Ok(Buffers::from([("C".into(), Buffer::F32(c))]))
}
