use crate::{
    build::io,
    ffi,
    sdk::{run, Sdk},
    Product, Result, MIN_SDK,
};
use exact_module_schema::BundleContribution;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn bytes(mut emit: impl FnMut(&mut [u8]) -> i64) -> String {
    let mut dst = vec![0; 128];
    loop {
        let n = emit(&mut dst);
        if n == -1 {
            // Grow to the u32 slice limit, the binding's own, and no further.
            let next = (dst.len() * 2).min(u32::MAX as usize);
            assert!(next > dst.len(), "K output exceeds the u32 slice limit");
            dst.resize(next, 0);
            continue;
        }
        dst.truncate(usize::try_from(n).unwrap());
        return String::from_utf8(dst).unwrap();
    }
}
fn text(op: u32) -> String {
    bytes(|dst| ffi::at_class_text(op, dst).unwrap())
}
fn template(product: Product, part: u32) -> String {
    bytes(|dst| ffi::at_activity(product as u32, part, dst).unwrap())
}
pub(crate) fn manifest(product: Product, modules: &[BundleContribution]) -> Result<String> {
    crate::at_manifest(&template(product, 0), modules)
}
pub(crate) fn compile_activity(
    sdk: &Sdk,
    stage: &Path,
    product: Product,
    java: &[PathBuf],
    modules: &[BundleContribution],
) -> Result<()> {
    let manifest = manifest(product, modules)?;
    drive(
        sdk,
        stage,
        &template(product, 2),
        &manifest,
        &[],
        java,
        MIN_SDK,
        Some(product),
    )
}
pub(crate) fn compile_classes(
    sdk: &Sdk,
    stage: &Path,
    label: &str,
    manifest: &str,
    staged: &[&str],
    java: &[PathBuf],
    min_api: u32,
) -> Result<()> {
    drive(sdk, stage, label, manifest, staged, java, min_api, None)
}
fn drive(
    sdk: &Sdk,
    stage: &Path,
    label: &str,
    manifest: &str,
    staged: &[&str],
    java: &[PathBuf],
    min_api: u32,
    activity: Option<Product>,
) -> Result<()> {
    let count = java.len().try_into().map_err(|_| "too many Java sources")?;
    let step = |state, ok| ffi::at_class_step(activity.is_some(), count, state, ok).unwrap();
    let mut state = step(0, true);
    let mut sources: Vec<_> = staged.iter().map(|s| s.to_string()).collect();
    let mut failed = None;
    loop {
        let op = state as u32;
        if op == 0 {
            return Ok(());
        }
        if op >= 17 {
            return Err(failed.unwrap());
        }
        let result = (|| -> Result<()> {
            let why = text(op + 16);
            match op {
                1 => {
                    let name = text(op);
                    io(
                        fs::write(stage.join(&name), template(activity.unwrap(), 1)),
                        &why,
                    )?;
                    sources.push(name);
                }
                2 => io(fs::create_dir_all(stage.join(text(op))), &why)?,
                3 => io(
                    fs::write(
                        stage.join(text(op)),
                        bytes(|dst| ffi::at_strings_xml(label.as_bytes(), dst).unwrap()),
                    ),
                    &why,
                )?,
                4 => io(fs::write(stage.join(text(op)), manifest), &why)?,
                7 => {
                    let p = &java[(state >> 32) as usize];
                    let encoded = p.as_os_str().as_encoded_bytes();
                    let span = ffi::at_java_file(encoded).unwrap();
                    let name = encoded
                        .get((span >> 32) as usize..span as u32 as usize)
                        .and_then(|b| std::str::from_utf8(b).ok())
                        .ok_or_else(|| format!("{}{}", text(op), p.display()))?;
                    io(fs::copy(p, stage.join(name)), &why)?;
                    sources.push(name.to_owned());
                }
                5 | 6 | 8 | 9 => {
                    let args = text(op);
                    let mut args = args.split('\0');
                    let tool = match args.next().unwrap() {
                        "aapt2" => &sdk.aapt2,
                        "javac" => &sdk.javac,
                        "d8" => &sdk.d8,
                        _ => unreachable!(),
                    };
                    let mut cmd = sdk.command(tool);
                    cmd.current_dir(stage);
                    for arg in args {
                        match arg {
                            "@jar" => cmd.arg(&sdk.jar),
                            "@min" => cmd.arg(min_api.to_string()),
                            "@sources" => cmd.args(&sources),
                            "@classes" => cmd.args(sources.iter().map(|s| {
                                bytes(|dst| ffi::at_class_name(s.as_bytes(), dst).unwrap())
                            })),
                            _ => cmd.arg(arg),
                        };
                    }
                    run(&mut cmd, &why)?;
                }
                _ => unreachable!(),
            }
            Ok(())
        })();
        failed = result.err();
        state = step(state, failed.is_none());
    }
}
