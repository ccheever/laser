use cl_abi::ffi;
use exact_core_link as link;
use std::{fs, io::Write, path::Path};

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mut pool = String::new();
    let mut ends = vec![0];
    for a in &args {
        pool.push_str(a);
        ends.push(u32::try_from(pool.len()).unwrap());
    }
    let mut out = vec![0; 2 * ends.len()];
    let mut state = [0; 6];
    let mut bytes = vec![];
    let mut plan = exact_plan::Plan::default();
    let mut detail = String::new();
    let mut result = 0;
    loop {
        let request = ffi::cl_step(pool.as_bytes(), &ends, result, &mut state, &mut out).unwrap();
        let arg = args.get(state[1] as usize).map_or("", String::as_str);
        let p = &plan;
        let response: Result<bool, String> = match request {
            1 => fs::read(arg)
                .map(|v| {
                    bytes = v;
                    false
                })
                .map_err(|e| e.to_string()),
            2 => exact_plan::Plan::decode(&bytes)
                .map(|v| {
                    plan = v;
                    false
                })
                .map_err(|e| e.to_string()),
            3 => Ok(link::serialize_custom_font_stacks(p)
                .map(|v| bytes = v)
                .is_some()),
            4 => match state[3] {
                0 => link::emit(p),
                1 => link::emit_images(p),
                2 => link::emit_tier2(p),
                3 => link::emit_images_tier2(p),
                4..=7 => link::emit_module_development(p, state[3] & 1 != 0, state[3] & 2 != 0),
                _ => unreachable!(),
            }
            .map(|v| {
                bytes = v.into_bytes();
                false
            }),
            5 => fs::write(arg, &bytes)
                .map(|()| false)
                .map_err(|e| e.to_string()),
            6 => {
                std::io::stdout()
                    .write_all(&out[..state[4] as usize])
                    .unwrap();
                Ok(false)
            }
            7 | 10..=16 => {
                let mut buf = vec![0; 1024 + arg.len() + detail.len()];
                let n =
                    ffi::cl_message(request, arg.as_bytes(), detail.as_bytes(), &mut buf).unwrap();
                eprintln!("{}", std::str::from_utf8(&buf[..n as usize]).unwrap());
                Ok(false)
            }
            9 => std::process::exit(state[5] as i32),
            20 => Ok(link::plan_uses_images(p)),
            21 => Ok(exact_core_plan::never_wakes(p)),
            22 => Ok(link::plan_uses_video(p)),
            23 => Ok(link::plan_uses_android_transforms(p)),
            24 => Ok(exact_core_plan::presentation::uses_layout_motion(p)),
            25 => link::app_clipboard_writer(p, Path::new(&arg[state[3] as usize..])),
            26 => Ok(link::plan_uses_hrefs(p)),
            27 => Ok(exact_core_plan::has_app_sources(p)),
            28 => Ok(link::plan_uses_vectors(p)),
            29 => Ok(link::plan_uses_custom_fonts(p)),
            30 => Ok(link::plan_uses_android_typography(p)),
            31 => Ok(link::plan_uses_color_scheme(p)),
            32 => Ok(link::plan_uses_accent_color(p)),
            33 => Ok(link::plan_uses_colour_roles(p)),
            34 => Ok(link::plan_uses_dialogs(p)),
            35 => Ok(link::plan_uses_paragraphs(p)),
            36 => Ok(p.router.is_some()),
            37 => Ok(link::plan_needs_tier2_text(p)),
            38 => {
                let v = link::plan_tier2_text_promotions(p);
                detail = link::format_tier2_promotion_diagnostic(&v);
                Ok(!v.is_empty())
            }
            _ => panic!("invalid request {request}"),
        };
        result = match response {
            Ok(v) => v as u32,
            Err(s) => {
                detail = s;
                2
            }
        };
    }
}
