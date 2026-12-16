#[path = "bridge.rs"]
pub(super) mod k;
#[path = "world_audit.rs"]
mod world_audit;
use super::*;
use std::{collections::BTreeMap, process::Command};
#[cfg(test)]
use world_audit::WorldRendererPolicy;

#[cfg(test)]
const TABLE_PACKAGE: &str = "exact-apple-world-table";
#[cfg(test)]
fn header() -> String {
    k::as_text(k::bytes(|d| k::at_world_header(0, d)).unwrap())
}
pub(super) fn contact_surfaces(
    manifest: &serde_json::Value,
    worlds: &BTreeMap<String, String>,
) -> Result<Vec<String>> {
    let s = serde_json::to_vec(manifest).map_err(|e| e.to_string())?;
    contacts(&s, worlds)
}
fn contacts(s: &[u8], worlds: &BTreeMap<String, String>) -> Result<Vec<String>> {
    let keys = k::frame(worlds.keys());
    Ok(k::strings(&k::tape(s.len(), |e, t, d| {
        k::at_world_contacts(s, &keys, e, t, d)
    })?))
}
pub(super) fn attach(
    root: &Path,
    worlds: &BTreeMap<String, String>,
    captured: bool,
    two: bool,
    bridge: &mut String,
    sources: &mut Vec<PathBuf>,
) {
    let data = k::bytes(|d| k::at_world_attach(!worlds.is_empty(), captured, two, d)).unwrap();
    let mut parts = k::strings(&data).into_iter();
    if let Some(text) = parts.next() {
        bridge.push_str(&text);
    }
    sources.extend(parts.map(|s| root.join(s)));
}
pub(super) fn link_if_selected(
    root: &Path,
    app: &Path,
    worlds: &BTreeMap<String, String>,
    sim: bool,
    out: &Path,
    args: &mut Vec<String>,
) -> Result<()> {
    let data = k::bytes(|d| k::at_world_link(!worlds.is_empty(), sim, d))?;
    let mut items = k::strings(&data).into_iter();
    if let Some(target) = items.next() {
        args.push(
            build_archive(root, app, worlds, &target, out)?
                .display()
                .to_string(),
        );
        args.extend(items);
    }
    Ok(())
}
fn hooks(
    out: &mut String,
    view: bool,
    canvas: bool,
    worlds: bool,
    surface: Option<&str>,
    contacts: &[String],
) {
    let list = k::frame(contacts);
    let text = k::bytes(|d| {
        k::at_world_hooks(
            view,
            canvas,
            worlds,
            surface.is_some(),
            surface.unwrap_or_default().as_bytes(),
            &list,
            d,
        )
    })
    .unwrap();
    out.push_str(&k::as_text(text))
}
pub(super) fn emit_view_hooks(out: &mut String, s: &super::swift_hooks::SwiftHooks) {
    hooks(
        out,
        true,
        s.canvas,
        s.worlds,
        s.world_surface.as_deref(),
        &s.contact_surfaces,
    )
}
pub(super) fn emit_swift_hooks(
    out: &mut String,
    worlds: bool,
    surface: Option<&str>,
    contacts: &[String],
) {
    hooks(out, false, false, worlds, surface, contacts)
}
type Map = BTreeMap<String, String>;
#[cfg(test)]
fn table_source(w: &Map) -> Result<String> {
    table_source_with_shaders(w, &Map::new(), &Map::new())
}
#[cfg(test)]
fn table_source_with_shaders(w: &Map, shaders: &Map, assets: &Map) -> Result<String> {
    let optional = |v: Option<&String>| {
        let mut data = vec![v.is_some() as u8];
        if let Some(s) = v {
            data.extend(s.as_bytes());
        }
        data
    };
    let fields = w.iter().flat_map(|(name, pkg)| {
        [
            name.as_bytes().to_vec(),
            pkg.as_bytes().to_vec(),
            optional(shaders.get(name)),
            optional(assets.get(name)),
        ]
    });
    let data = k::frame(fields);
    Ok(k::as_text(k::bytes(|d| k::at_world_source(&data, d))?))
}
#[cfg(test)]
fn table_crate(root: &Path, app: &Path, w: &Map, out: &Path) -> Result<PathBuf> {
    table_crate_with_dirs(root, app, w, out).map(|(p, _)| p)
}
#[cfg(test)]
fn table_crate_with_dirs(
    root: &Path,
    app: &Path,
    w: &Map,
    out: &Path,
) -> Result<(PathBuf, BTreeMap<String, PathBuf>)> {
    use std::os::unix::ffi::OsStringExt;
    let (path, data) = stage_table(root, app, &world_pairs(w)?, out)?;
    let entries = k::frames(data.lend())
        .into_iter()
        .map(|s| PathBuf::from(std::ffi::OsString::from_vec(s.to_vec())));
    Ok((path, w.keys().cloned().zip(entries).collect()))
}
// The Rust map is an input loan. Both jobs now consume the same K frames.
fn world_pairs(w: &Map) -> Result<k::Storage> {
    let mut pairs = k::Storage::default();
    for (surface, package) in w {
        pairs.capture(surface.as_bytes())?;
        pairs.capture(package.as_bytes())?;
    }
    Ok(pairs)
}
fn stage_table(
    root: &Path,
    app: &Path,
    w: &k::Storage,
    out: &Path,
) -> Result<(PathBuf, k::Storage)> {
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    let os = |p: &Path| p.as_os_str().as_bytes().to_vec();
    let paths = k::bytes(|d| k::at_world_paths(&os(root), &os(app), &os(out), d))?;
    let paths: Vec<_> = k::frames(&paths)
        .into_iter()
        .map(|p| PathBuf::from(std::ffi::OsString::from_vec(p.to_vec())))
        .collect();
    let [path, game, workspace, core, dir, manifest, lib, app_lock, game_lock, lock] =
        paths.as_slice()
    else {
        unreachable!()
    };
    let mut doc = String::new();
    let mut ws = String::new();
    let mut dirs = k::Storage::default();
    let mut fields = k::Storage::default();
    let mut j = [0; 17];
    j[0] = 1;
    let mut c = [0; 8];
    let mut failure = None;
    loop {
        let status = k::at_world_stage(&mut j, &c, w.pair_count()).unwrap();
        if status != 0 {
            return Err(failure.unwrap());
        }
        if j[8] != 0 {
            return Ok((manifest.clone(), dirs));
        }
        c = [0; 8];
        c[..4].copy_from_slice(&j[9..13]);
        let result: Result<()> = (|| {
            match j[12] {
                1 => c[4] = path.is_file() as u64,
                2 => {
                    doc = fs::read_to_string(path).map_err(|e| {
                        k::bytes(|d| {
                            k::at_world_refusal(
                                12,
                                false,
                                b"",
                                b"",
                                &k::display(path),
                                e.to_string().as_bytes(),
                                d,
                            )
                        })
                        .unwrap_err()
                    })?
                }
                3 => ws = fs::read_to_string(workspace).unwrap_or_default(),
                4 => {
                    let surface = w.read(2 * j[6] as u32)?;
                    let pkg = w.read(2 * j[6] as u32 + 1)?;
                    let resolve = |s: &str, base: &Path, stage| {
                        k::tape(s.len(), |e, t, d| {
                            k::at_world_resolve(
                                s.as_bytes(),
                                &os(app),
                                &os(base),
                                &surface,
                                &pkg,
                                stage,
                                e,
                                t,
                                d,
                            )
                        })
                    };
                    let mut lookup = [0; 17];
                    lookup[0] = 1;
                    let mut response = [0; 8];
                    let mut reply = vec![];
                    let mut members = vec![];
                    let mut member = PathBuf::new();
                    let mut contents = String::new();
                    let resolved = loop {
                        let path = k::bytes(|d| {
                            k::at_world_lookup(&mut lookup, &response, &reply, &members, d)
                        })?;
                        response = [0; 8];
                        response[..4].copy_from_slice(&lookup[9..13]);
                        match lookup[11] {
                            0 => break PathBuf::from(std::ffi::OsString::from_vec(path)),
                            8 => {
                                member = PathBuf::from(std::ffi::OsString::from_vec(path));
                                if let Ok(text) = fs::read_to_string(member.join("Cargo.toml")) {
                                    contents = text;
                                    response[4] = 1;
                                }
                            }
                            19 => {
                                let (text, base) = match lookup[12] {
                                    0 => (doc.as_str(), app),
                                    1 => (ws.as_str(), game.as_path()),
                                    2 => (contents.as_str(), member.as_path()),
                                    3 => ("", game.as_path()),
                                    _ => unreachable!(),
                                };
                                reply = resolve(text, base, lookup[12] as u32)?;
                                if reply[0] == 2 {
                                    members = reply[1..].to_vec();
                                }
                            }
                            _ => unreachable!(),
                        }
                    };
                    fields.capture(&pkg)?;
                    fields.capture(&k::display(&resolved))?;
                    dirs.capture(resolved.as_os_str().as_bytes())?;
                }
                5 => fs::create_dir_all(dir).map_err(|e| {
                    k::bytes(|d| {
                        k::at_world_refusal(
                            30,
                            false,
                            b"",
                            b"",
                            &k::display(dir),
                            e.to_string().as_bytes(),
                            d,
                        )
                    })
                    .unwrap_err()
                })?,
                6 => {
                    let names = fields.lend();
                    let text = k::tape(doc.len(), |e, t, d| {
                        k::at_world_table(
                            doc.as_bytes(),
                            &k::display(app),
                            &k::display(core),
                            &names,
                            e,
                            t,
                            d,
                        )
                    })?;
                    fs::write(manifest, text).map_err(|e| e.to_string())?;
                }
                7 => fs::write(lib, w.source(&vec![0; w.pair_count() as usize])?)
                    .map_err(|e| e.to_string())?,
                8 => c[4] = app_lock.is_file() as u64,
                9 => c[4] = game_lock.is_file() as u64,
                10 => c[4] = lock.exists() as u64,
                11 => {
                    fs::copy(if j[16] == 1 { app_lock } else { game_lock }, lock)
                        .map_err(|e| e.to_string())?;
                }
                _ => unreachable!(),
            }
            Ok(())
        })();
        if let Err(e) = result {
            c[5] = 1;
            failure = Some(e);
        }
    }
}
fn darwin_platform(
    target: &str,
) -> Option<(&'static str, &'static str, &'static str, &'static str)> {
    let raw = k::bytes(|d| k::at_world_platform(target.as_bytes(), d)).unwrap();
    let values = k::strings(&raw);
    let word = |i: usize| -> &'static str {
        match values[i].as_str() {
            "arm64" => "arm64",
            "x86_64" => "x86_64",
            "ios" => "ios",
            "ios-simulator" => "ios-simulator",
            "16.0" => "16.0",
            "13.0" => "13.0",
            "macos" => "macos",
            "iphoneos" => "iphoneos",
            "iphonesimulator" => "iphonesimulator",
            "macosx" => "macosx",
            _ => unreachable!(),
        }
    };
    (!values.is_empty()).then(|| (word(0), word(1), word(2), word(3)))
}
fn ld_r_args(
    archive: &Path,
    isolated: &Path,
    arch: &str,
    platform: &str,
    minimum: &str,
    sdk: &str,
) -> Vec<String> {
    k::strings(
        &k::bytes(|d| {
            k::at_world_ld(
                &k::display(archive),
                &k::display(isolated),
                arch.as_bytes(),
                platform.as_bytes(),
                minimum.as_bytes(),
                sdk.as_bytes(),
                d,
            )
        })
        .unwrap(),
    )
}
#[cfg(test)]
#[path = "world_tests.rs"]
mod tests;
