//! Generate checked candidate MSL; timing stays in bench/tile/gemv_bench.mm.
use laser_tile::gemv::{GemvSchedule, lower_with_schedule};
use laser_tile::lowered::MatmulLowering;
use laser_tile::*;
use std::fmt::Write;
use std::path::PathBuf;

fn main() -> Result<()> {
    let directory = PathBuf::from(std::env::args().nth(1).expect("candidate directory"));
    std::fs::create_dir_all(&directory).unwrap();
    let kernel = parse(include_str!("q4_matvec.tile"))?;
    let mut manifest = String::new();
    for (m, k) in [(2048, 2048), (512, 2048), (8192, 2048), (2048, 8192)] {
        for threads in [64, 128, 256] {
            for rows in [1, 2, 4] {
                for unroll in [1, 2, 4] {
                    let inst = instantiate(
                        &kernel,
                        &[
                            ("M", m),
                            ("Q", k / 32),
                            ("BM", threads / 32 * rows),
                            ("BB", 8),
                        ]
                        .into_iter()
                        .map(|(n, v)| (n.into(), v))
                        .collect(),
                    )?;
                    let program = lower_with_schedule(
                        &inst,
                        LoweringOptions {
                            threads_per_threadgroup: threads as usize,
                            matmul: MatmulLowering::Simdgroup,
                        },
                        GemvSchedule {
                            rows_per_simdgroup: rows as usize,
                            unroll: unroll as usize,
                        },
                    )?;
                    let file = format!("m{m}-k{k}-t{threads}-r{rows}-u{unroll}.metal");
                    let source = emit(&program)?;
                    std::fs::write(directory.join(&file), source).unwrap();
                    writeln!(manifest, "{m} {k} {threads} {rows} {unroll} {file}").unwrap();
                }
            }
        }
    }
    std::fs::write(directory.join("manifest.txt"), manifest).unwrap();
    Ok(())
}
