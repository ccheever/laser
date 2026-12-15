use super::*;

fn write(mut fill: impl FnMut(&mut [u8]) -> u64) -> String {
    let mut dst = vec![0; 256];
    let len = fill(&mut dst) as usize;
    if len > dst.len() {
        dst.resize(len, 0);
        assert_eq!(fill(&mut dst) as usize, len);
    }
    dst.truncate(len);
    String::from_utf8(dst).unwrap()
}
fn word(id: u32) -> String {
    write(|dst| at_word(id, dst).unwrap())
}
pub fn carrier_bindings(prefix: &str) -> (String, String) {
    let part = |alias| write(|dst| at_binding(prefix.as_bytes(), alias, dst).unwrap());
    (part(false), part(true))
}
pub fn select(
    plan: &exact_plan::Plan,
    out: &Path,
    sdk: &str,
    triple: &str,
    development: bool,
    selected: Option<&str>,
    force: bool,
    sources: &mut Vec<PathBuf>,
) -> Result<()> {
    drive(
        out,
        sdk,
        triple,
        development,
        selected,
        false,
        force,
        !plan.fetches.is_empty(),
        sources,
    )
}
pub fn archive(out: &Path, sdk: &str, triple: &str, development: bool) -> Result<PathBuf> {
    let mut paths = vec![];
    drive(
        out,
        sdk,
        triple,
        development,
        None,
        true,
        false,
        false,
        &mut paths,
    )?;
    Ok(paths.pop().unwrap())
}
fn drive(
    out: &Path,
    sdk: &str,
    triple: &str,
    dev: bool,
    selected: Option<&str>,
    archive: bool,
    force: bool,
    fetches: bool,
    sources: &mut Vec<PathBuf>,
) -> Result<()> {
    let mut header = String::new();
    let mut args = vec![];
    let mut result = Ok(());
    let mut state = 0;
    loop {
        state = at_build(
            state,
            result.is_ok(),
            selected.is_some(),
            archive,
            force,
            fetches,
        )
        .unwrap();
        result = match state {
            0 | 10 => return result,
            1 => fs::copy(root().join(word(31)), out.join(word(30)))
                .map(drop)
                .map_err(|e| e.to_string()),
            2 => fs::read_to_string(root().join(word(31)))
                .map(|s| header = s)
                .map_err(|e| e.to_string()),
            3 => fs::write(
                out.join(word(30)),
                header.clone() + &carrier_bindings(selected.unwrap()).0,
            )
            .map_err(|e| e.to_string()),
            4 | 5 => {
                for i in if state == 4 { 0..21 } else { 21..30 } {
                    let arg = match at_arg(i, selected.is_some(), dev).unwrap() {
                        99 => continue,
                        101 => sdk.into(),
                        102 => triple.into(),
                        103 => out.join(word(30)).display().to_string(),
                        104 => root().join(word(31)).display().to_string(),
                        105 => out.to_str().unwrap().into(),
                        110 => {
                            source_paths(&mut args, out, sdk);
                            continue;
                        }
                        id @ (20 | 25) => root().join(word(id)).to_str().unwrap().into(),
                        id @ (24 | 27 | 29) => out.join(word(id)).display().to_string(),
                        id => word(id),
                    };
                    args.push(arg)
                }
                Ok(())
            }
            6 => fs::write(out.join(word(24)), carrier_bindings(selected.unwrap()).1)
                .map_err(|e| e.to_string()),
            7 => run_swift(&args, out).map(drop),
            8 => {
                sources.push(out.join(word(29)));
                Ok(())
            }
            9 => {
                sources.push(root().join(word(32)));
                Ok(())
            }
            _ => unreachable!(),
        }
    }
}
pub fn byte_specimens(options: Options) -> Result<(Product, Product, Product, Product)> {
    let mut products = vec![];
    let mut status = Ok(());
    loop {
        let code = at_specimen(products.len() as u32, status.is_ok()).unwrap();
        if code == 0 {
            break;
        }
        status = app_product(options, &word(code & 255), code & 256 != 0, code & 512 != 0)
            .map(|p| products.push(p));
    }
    status?;
    Ok(<[Product;4]>::try_from(products).ok().unwrap().into())
}
