use std::io::{Read, Write};
use ts_k_ffi::cli::ffi as k;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = Vec::new();
    io::stdin().lock().read_to_end(&mut bytes)?;
    let mut data = vec![0; bytes.len()];
    let mut parts = vec![0; 8 + bytes.len()];
    let mode = k::ts_request(&bytes, &mut vec![0; bytes.len()], &mut data, &mut parts).unwrap();
    let text =
        |i: usize| std::str::from_utf8(&data[parts[i] as usize..parts[i + 1] as usize]).unwrap();
    let mode = match mode {
        -3 => return Err("skipping type checking requires a development build".into()),
        -2 => {
            // Preserve serde's diagnostic position and category on malformed input.
            serde_json::from_reader::<_, Request>(&bytes[..])?;
            return Err("K rejected a valid request".into());
        }
        0 => BuildMode::Release,
        1 | 2 => BuildMode::Development {
            skip_typecheck: mode == 2,
        },
        _ => return Err("request exceeds slice capacity".into()),
    };
    let sources = (0..parts[7] as usize)
        .map(|i| text(8 + 2 * i).to_string())
        .collect::<Vec<_>>();
    let result = build_with_default_tools(&BuildRequest {
        app_dir: std::path::Path::new(text(0)),
        entry_file: "app.ts",
        contract_dts: text(2),
        expected_sources: &sources,
        dep_root: (parts[6] != 0).then(|| std::path::Path::new(text(4))),
        grants: Default::default(),
        mode,
    })
    .and_then(|built| {
        let ibc = compile_to_ibc(&built)?;
        Ok((built, ibc))
    });
    let (a, b, ibc, loc) = match &result {
        Ok((built, ibc)) => (
            built.bundle_mjs.as_bytes(),
            built.manifest_json.as_bytes(),
            &ibc[..],
            None,
        ),
        Err(e) => (
            e.code.as_bytes(),
            e.message.as_bytes(),
            &[][..],
            e.location.as_ref(),
        ),
    };
    let file = loc.map_or("", |x| x.file.to_str().expect("UTF-8 location"));
    let mut out = vec![0; 512];
    loop {
        let n = k::ts_response(
            result.is_ok(),
            a,
            b,
            ibc,
            loc.is_some(),
            file.as_bytes(),
            loc.map_or(0, |x| x.line),
            loc.map_or(0, |x| x.col),
            &mut out,
        )
        .unwrap();
        if n < 0 {
            out.resize(out.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        io::stdout().lock().write_all(&out[..n as usize])?;
        return Ok(());
    }
}
