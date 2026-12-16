include!(env!("BINDINGS"));
use std::{env, fs, path::PathBuf};
fn word(index: u32, field: u32) -> String {
    let mut dst = [0; 128];
    let len = ffi::cp_fixture(index, field, &mut dst).unwrap();
    String::from_utf8(dst[..len as usize].to_vec()).unwrap()
}
fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut lengths = [0; 4];
    let (mut src, mut binary, mut link, mut watch) = ([0; 736], [0; 27], [0; 32], [0; 128]);
    for cursor in 0.. {
        let job = ffi::cp_job(
            cursor,
            &mut lengths,
            &mut src,
            &mut binary,
            &mut link,
            &mut watch,
        )
        .unwrap();
        if job == 0 {
            break;
        }
        let [a, b, c, d] = lengths.map(|n| n as usize);
        let input = std::str::from_utf8(&src[..a]).unwrap();
        let mut plan = match job {
            1 => {
                println!("{}", std::str::from_utf8(&watch[..d]).unwrap());
                contract::compile(&fs::read_to_string(input).unwrap())
            }
            3 => {
                let dir = output.join(word(24, 0));
                fs::create_dir_all(&dir).unwrap();
                let app = dir.join(word(24, 1));
                fs::write(&app, input).unwrap();
                fs::write(dir.join(word(25, 0)), word(20, 0)).unwrap();
                contract::compile_path(&app)
            }
            _ => contract::compile(input),
        }
        .unwrap();
        match job {
            4 | 7 => {
                let mut builder = exact_plan::builder::PlanBuilder::from_plan(plan);
                if job == 4 {
                    builder.theme_entry(&word(21, 0), "", &word(21, 1));
                } else {
                    builder.theme_token(&word(22, 0), "", &word(22, 1), 1, &[]);
                }
                plan = builder.finish().unwrap();
            }
            5 | 6 => {
                if job == 6 {
                    let mut words = Vec::new();
                    let ends: Vec<u32> = plan
                        .strings
                        .iter()
                        .map(|s| {
                            words.extend_from_slice(s.as_bytes());
                            words.len().try_into().unwrap()
                        })
                        .collect();
                    let at = ffi::cp_find(&words, &ends).unwrap();
                    plan.strings.set(at as usize, &word(23, 1));
                }
                let rows = plan.bindings.to_mut();
                let ids: Vec<_> = rows.iter().map(|b| u32::from(b.id)).collect();
                let kinds: Vec<_> = rows.iter().map(|b| b.kind as u32).collect();
                let mut written: Vec<_> = rows.iter().map(|b| b.written as u8).collect();
                assert!(ffi::cp_bindings(
                    &ids,
                    &kinds,
                    exact_schema::StyleId::MarginLeft as u32,
                    exact_plan::BindingKind::Style as u32,
                    &mut written
                )
                .unwrap());
                for (binding, flag) in rows.iter_mut().zip(written) {
                    binding.written = flag != 0;
                }
            }
            _ => {}
        }
        fs::write(
            output.join(std::str::from_utf8(&link[..c]).unwrap()),
            exact_core_link::emit(&plan).unwrap(),
        )
        .unwrap();
        if b != 0 {
            fs::write(
                output.join(std::str::from_utf8(&binary[..b]).unwrap()),
                plan.encode(),
            )
            .unwrap();
        }
    }
}
