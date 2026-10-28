//! Offline compiler/reference/device entry for the complete decode graph.
use laser_tile::{ElementType, buffer_bytes, buffer_from_bytes, layer};
use std::{env, fs, path::Path};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = env::args().collect::<Vec<_>>();
    let fixture = Path::new(
        args.get(1)
            .map(String::as_str)
            .unwrap_or("bench/tile/.build/decode-fixture"),
    );
    let directory = Path::new(
        args.get(2)
            .map(String::as_str)
            .unwrap_or("bench/tile/.build/tc-layer"),
    );
    let plan = layer::lower(&layer::reference_ops(), layer::Schedule::default())?;
    let reports = layer::check_plan(&plan)?;
    eprintln!("TC3 {reports:?}");
    let input = layer::read_fixture(fixture)?;
    let mut reference = input.clone();
    layer::interpret_layer(&layer::reference_ops(), &mut reference)?;
    for n in ["q", "attn", "resid", "norm1", "norm2", "ff", "out"] {
        if let Ok(bytes) = fs::read(fixture.join(format!("gold-{n}.f32"))) {
            let expected = buffer_from_bytes(ElementType::F32, &bytes)?;
            let (laser_tile::Buffer::F32(a), laser_tile::Buffer::F32(b)) =
                (&reference[n], expected)
            else {
                unreachable!()
            };
            let max = a
                .iter()
                .zip(&b)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0, f32::max);
            if max > 1e-5 {
                return Err(format!("C++ reference mismatch {n}: {max}").into());
            }
            eprintln!("C++ reference {n}: maximum absolute difference {max}");
        }
    }
    if args.iter().any(|s| s == "--check-existing") {
        let mut actual = input.clone();
        for r in &plan.residents {
            let ty = plan
                .dispatches
                .iter()
                .flat_map(|d| &d.kernel.device_buffers)
                .find(|b| b.binding == r.name)
                .unwrap()
                .element;
            actual.insert(
                r.name.clone(),
                buffer_from_bytes(ty, &fs::read(directory.join(format!("{}.bin", r.name)))?)?,
            );
        }
        println!("{:?}", layer::compare_layer(&plan, &input, &actual)?);
        return Ok(());
    }
    let manifest = layer::export(&plan, &input, directory)?;
    println!("manifest={}", manifest.display());
    println!("driver={}", layer::build_driver()?.display());
    for n in ["out", "kc", "vc"] {
        fs::write(
            directory.join(format!("reference-{n}.bin")),
            buffer_bytes(&reference[n]),
        )?;
    }
    if args.iter().any(|s| s == "--device") {
        let mut actual = input.clone();
        println!("{}", layer::run_device(&plan, &mut actual)?);
        let agreement = layer::compare_layer(&plan, &input, &actual)?;
        println!("{agreement:?}");
    }
    Ok(())
}
