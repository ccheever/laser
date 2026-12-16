use crate::{ffi, hex};
use exact_gpu_manifest::{MetalMathMode, MetalTarget};
use std::path::PathBuf;
include!(concat!(env!("S"), "/projection_original.rs"));
pub fn run(n: usize, emit: bool) {
    let root = PathBuf::from(env!("S")).join("instruments");
    let env = |key: &str| {
        Some(
            if key == "EXACT_METAL_TOOLCHAIN" {
                root.clone()
            } else {
                root.join("calls")
            }
            .into_os_string(),
        )
    };
    let mut seed = 79931u32;
    for i in 0..n {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let count = if emit {
            i / 2
        } else {
            (seed >> 16) as usize % 20
        };
        let full = i % 2 == 1;
        let mut ops = Vec::new();
        let libraries = if emit {
            let sources = vec!["source".to_owned(); count];
            let value = crate::compiler::compile_in(
                &sources,
                MetalTarget::MacOs,
                MetalMathMode::Safe,
                &env,
            )
            .unwrap();
            if full {
                value.1
            } else {
                project(Ok(value)).unwrap()
            }
        } else {
            let value = ((), vec![Vec::new(); count]);
            if full {
                value.1
            } else {
                project(Ok(value)).unwrap()
            }
        };
        for _ in libraries {
            ops.push(1);
        }
        if full {
            ops.push(2);
        }
        ops.push(3);
        if emit {
            println!("projection {count} {full} {}", hex(&ops));
        } else {
            let mut job = [8, 0, 17, 0];
            for (j, &expected) in ops.iter().enumerate() {
                assert_eq!(
                    ffi::gb_project(&mut job, count as u32, full).unwrap(),
                    expected as u32,
                    "{count} {full} {j}"
                );
                if expected == 1 {
                    assert_eq!(job[1], j as u32);
                }
            }
            assert_eq!(job[0], 13);
        }
    }
    if !emit {
        println!("result_projection {n}");
    }
}
