//! Compiler artifact export; native all-stage replay is bench/tile/prefill_reference.mm.
use laser_tile::{buffer_from_bytes, layer, prefill};
use std::{env, path::Path};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    if args.iter().any(|x| x == "--enumerate") {
        let space = laser_tile::tune::SearchSpace {
            fixed: Default::default(),
            axes: vec![
                ("BM".into(), vec!["32".into(), "64".into()]),
                ("BN".into(), vec!["32".into(), "64".into()]),
                ("BK".into(), vec!["64".into(), "128".into()]),
            ],
        };
        for values in space.enumerate()? {
            println!("{} {} {}", values["BM"], values["BN"], values["BK"]);
        }
        return Ok(());
    }
    let fixture = Path::new(
        args.get(1)
            .map(String::as_str)
            .unwrap_or("bench/tile/.build/prefill-fixture"),
    );
    let dir = Path::new(
        args.get(2)
            .map(String::as_str)
            .unwrap_or("bench/tile/.build/tc-prefill"),
    );
    let value = |flag: &str, default: usize| -> usize {
        args.iter()
            .position(|x| x == flag)
            .map(|i| args[i + 1].parse().unwrap())
            .unwrap_or(default)
    };
    let mut s = prefill::Schedule {
        fused_q4: args.iter().any(|s| s == "--fused"),
        flash: !args.iter().any(|s| s == "--simple-attention"),
        bm: value("--bm", 64),
        bn: value("--bn", 32),
        bk: value("--bk", 64),
    };
    if let Some(i) = args.iter().position(|x| x == "--checked-schedule") {
        let (loaded, program) = laser_tile::tune::load_checked(Path::new(&args[i + 1]))?;
        program.check()?;
        if loaded.options.matmul != laser_tile::lowered::MatmulLowering::Mpp
            || loaded.options.threads_per_threadgroup != 128
            || loaded.parameters["M"] != 512
        {
            return Err("checked schedule must be M=512/four-group MPP".into());
        }
        s.bm = loaded.parameters["BM"] as usize;
        s.bn = loaded.parameters["BN"] as usize;
        s.bk = loaded.parameters["BK"] as usize;
        eprintln!(
            "loaded checked MPP schedule {:?}; layer shapes are separately re-lowered and TC3 checked",
            s
        );
    }
    let plan = prefill::lower(s)?;
    eprintln!("TC3 {:?}", layer::check_plan(&plan)?);
    let b = prefill::read_fixture(fixture)?;
    if args.iter().any(|s| s == "--reference-check") {
        let mut reference = b.clone();
        prefill::interpret(&mut reference)?;
        let mut count = 0;
        for name in [
            "norm1", "qkv_raw", "q", "attn", "o_raw", "resid", "norm2", "gu_raw", "ff", "down_raw",
            "out",
        ] {
            let expected = buffer_from_bytes(
                laser_tile::ElementType::F32,
                &std::fs::read(fixture.join(format!("gold-{name}.f32")))?,
            )?;
            let (laser_tile::Buffer::F32(a), laser_tile::Buffer::F32(g)) =
                (&reference[name], expected)
            else {
                unreachable!()
            };
            if a.len() != g.len() || a.iter().zip(&g).any(|(a, b)| a.to_bits() != b.to_bits()) {
                return Err(format!("C++ reference bit mismatch {name}").into());
            }
            count += a.len();
            println!("C++ definition {name}: {} bit-identical outputs", a.len());
        }
        println!("total C++/Rust reference coordinates={count}");
        return Ok(());
    }
    if args.iter().any(|s| s == "--check-existing") {
        let mut actual = b.clone();
        for resident in &plan.residents {
            let ty = plan
                .dispatches
                .iter()
                .flat_map(|d| &d.kernel.device_buffers)
                .find(|x| x.binding == resident.name)
                .unwrap()
                .element;
            actual.insert(
                resident.name.clone(),
                buffer_from_bytes(
                    ty,
                    &std::fs::read(dir.join(format!("{}.bin", resident.name)))?,
                )?,
            );
        }
        println!("{:?}", prefill::compare_layer(&plan, &b, &actual)?);
        return Ok(());
    }
    println!("manifest={}", layer::export(&plan, &b, dir)?.display());
    println!("driver={}", layer::build_driver()?.display());
    Ok(())
}
