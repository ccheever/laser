use crate::icon_svg::Svg;
use asset_ffi as k;
pub(crate) use confined::ordinary;
use std::path::PathBuf;

fn pack<'a>(it: impl Iterator<Item = &'a String>) -> (String, Vec<u32>) {
    let mut s = String::new();
    let ends = it
        .map(|x| {
            s.push_str(x);
            u32::try_from(s.len()).expect("asset offset exceeds u32")
        })
        .collect();
    (s, ends)
}
fn string(size: usize, f: impl FnOnce(&mut [u8]) -> Result<u32, k::LaserError>) -> String {
    let mut dst = vec![0; size + 256];
    let n = f(&mut dst).unwrap();
    assert!(n as usize <= dst.len());
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
impl Resolved {
    pub fn form(&self) -> String {
        string(
            self.sf.len() + self.view_box.len() + self.path.len() + self.svg.len(),
            |d| {
                k::cl_icons_form(
                    self.sf.as_bytes(),
                    self.view_box.as_bytes(),
                    self.path.as_bytes(),
                    self.svg.as_bytes(),
                    d,
                )
            },
        )
    }
}
/// File ownership for a declaration.
#[derive(Debug, Clone, Copy)]
pub struct Home<'a> {
    /// Authoring directory.
    pub root: Option<&'a Path>,
    /// Package, if this is a package declaration.
    pub package: Option<&'a str>,
}

fn resolve<'a>(
    icon: &forma::Icon,
    app: Option<&'a Path>,
    packages: &'a [DesignSource],
    params: &'a [crate::params::ParamToken],
) -> Home<'a> {
    let mut roots = vec![app];
    let mut names = vec![None];
    let mut row = |p: Option<&'a str>, r: Option<&'a str>| {
        roots.push(r.map(Path::new));
        names.push(p);
        let index = u32::try_from(roots.len() - 1).unwrap();
        [
            if r.is_some() { index } else { u32::MAX },
            if p.is_some() { index } else { u32::MAX },
        ]
    };
    let a: Vec<_> = packages
        .iter()
        .flat_map(|p| row(p.package.as_deref(), p.root.as_deref()))
        .collect();
    let b: Vec<_> = params
        .iter()
        .flat_map(|p| row(p.package.as_deref(), p.root.as_deref()))
        .collect();
    let id = k::cl_icons_home_of(icon.written, 0, &a, &b).unwrap();
    Home {
        root: roots.get((id >> 32) as usize).copied().flatten(),
        package: names
            .get(u32::try_from(id & u64::from(u32::MAX)).unwrap() as usize)
            .copied()
            .flatten(),
    }
}
/// Package name and root for the source of an icon.
pub fn written_in<'a>(
    icon: &forma::Icon,
    packages: &'a [DesignSource],
    params: &'a [crate::params::ParamToken],
) -> Option<(&'a str, Option<&'a str>)> {
    let h = resolve(icon, None, packages, params);
    Some((h.package?, h.root.and_then(Path::to_str)))
}
impl<'a> Home<'a> {
    /// Resolve an icon against app, package and parameter roots.
    pub fn of(
        icon: &forma::Icon,
        app: Option<&'a Path>,
        packages: &'a [DesignSource],
        params: &'a [crate::params::ParamToken],
    ) -> Self {
        resolve(icon, app, packages, params)
    }
    fn action(&self) -> u32 {
        k::cl_assets_home_action(self.root.is_some(), self.package.is_some()).unwrap()
    }
    /// Absolute or app-relative SVG path.
    pub fn svg(&self, file: &str) -> Option<PathBuf> {
        use std::os::unix::ffi::OsStringExt;
        if self.action() == 0 {
            return None;
        }
        let root = self.root.unwrap().as_os_str().as_encoded_bytes();
        let mut data = vec![0; root.len() + file.len() + 10];
        let n = k::cl_icons_home_svg(root, file.as_bytes(), &mut data).unwrap();
        data.truncate(n as usize);
        Some(std::ffi::OsString::from_vec(data).into())
    }
    /// Test confinement using the same read protocol.
    pub fn leaves(&self, path: &Path) -> bool {
        let mut reason = 0;
        if self.action() == 2 {
            let root = self.root.unwrap();
            if let Err(Unread::Leaves) = read_confined(path, root) {
                reason = 2
            }
        }
        k::cl_icons_home_leaves(self.package.is_some(), self.root.is_some(), reason).unwrap()
    }
    pub(crate) fn read(&self, file: &str) -> Result<Vec<u8>, String> {
        let owner = self.package.unwrap_or("");
        let fail = |reason, detail: &str| {
            string(owner.len() + file.len() + detail.len(), |d| {
                k::cl_icons_home_read(
                    self.package.is_some(),
                    owner.as_bytes(),
                    file.as_bytes(),
                    reason,
                    detail.as_bytes(),
                    d,
                )
            })
        };
        let path = self.svg(file).ok_or_else(|| fail(4, ""))?;
        if self.action() == 2 {
            confined::execute(&path, self.root, true).map_err(|e| match e {
                Unread::Leaves => fail(2, ""),
                Unread::Missing(e) => fail(1, &e.to_string()),
                Unread::Failed(e) => fail(3, &e.to_string()),
            })
        } else {
            ordinary(&path).map_err(|e| fail(3, &e.to_string()))
        }
    }
}
fn svg_of(
    icon: &forma::Icon,
    home: Home,
    paths: Option<&mut Vec<PathBuf>>,
) -> Result<Option<Svg>, String> {
    let file = icon.svg.as_deref().unwrap_or("");
    let owner = home.package.unwrap_or("");
    let phase = |step, size, template| {
        k::cl_assets_svg_phase(
            icon.svg.is_some(),
            home.root.is_some(),
            home.package.is_some(),
            file.as_bytes(),
            step,
            size,
            template,
        )
        .unwrap()
    };
    let message = |code, why: &str, fix: &str| {
        string(
            512 + icon.name.len() + file.len() + owner.len() + why.len() + fix.len(),
            |d| {
                k::cl_assets_svg_message(
                    code,
                    icon.name.as_bytes(),
                    home.package.is_some(),
                    owner.as_bytes(),
                    file.as_bytes(),
                    why.as_bytes(),
                    fix.as_bytes(),
                    d,
                )
            },
        )
    };
    match phase(0, 0, false) {
        0 => return Ok(None),
        3 => {}
        code => return Err(message(code, "", "")),
    }
    if let Some(p) = paths {
        p.extend(home.svg(file))
    }
    let b = home
        .read(file)
        .map_err(|s| message(phase(1, 0, false), &s, ""))?;
    let len = u64::try_from(b.len()).unwrap();
    let v = crate::bundled::asset_text(&b)
        .and_then(crate::icon_svg::read)
        .map_err(|e| message(phase(2, len, false), &e, ""))?;
    let code = phase(3, len, v.not_template.is_none());
    if code != 0 {
        return Err(message(
            code,
            v.not_template.as_deref().unwrap_or(""),
            &v.fix,
        ));
    }
    Ok(Some(v))
}
fn kind(svg: Option<&Svg>) -> u32 {
    match svg {
        None => 0,
        Some(s) => 1 + u32::from(s.not_template.is_some()),
    }
}
/// Per-target source selections.
pub fn draws(icon: &forma::Icon, root: &Path, home: Home) -> Vec<(String, Option<&'static str>)> {
    let svg = svg_of(icon, home, None).ok().flatten();
    shipped_targets(root)
        .into_iter()
        .map(|name| {
            let rc =
                k::cl_icons_draws(name.as_bytes(), icon.sf.is_some(), kind(svg.as_ref())).unwrap();
            (name, [None, Some("sf"), Some("svg")][rc as usize])
        })
        .collect()
}
/// Ordered target names from the selected app manifest.
pub fn shipped_targets(root: &Path) -> Vec<String> {
    targets(Some(root), None)
        .into_iter()
        .map(|t| t.name)
        .collect()
}
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Target {
    pub name: String,
    pub from: Vec<String>,
}
impl Target {
    pub fn described(&self) -> String {
        let (s, ends) = pack(self.from.iter());
        string(s.len() + self.name.len() + ends.len() * 2, |d| {
            k::cl_icons_described(self.name.as_bytes(), s.as_bytes(), &ends, d)
        })
    }
}
// Borrow the keys of the three object levels used by the manifest.
// Neither recursion nor storage depends on depth below this projection.
fn admitted_keys(value: &serde_json::Value) -> Vec<u8> {
    fn lend(value: &serde_json::Value, depth: u32, keys: &mut String, events: &mut Vec<u32>) {
        let end = u32::try_from(keys.len()).expect("asset offset exceeds u32");
        if let Some(map) = value.as_object().filter(|_| depth < 3) {
            events.extend([end, 1]);
            for (key, child) in map {
                keys.push_str(key);
                lend(child, depth + 1, keys, events);
            }
            events.extend([u32::try_from(keys.len()).unwrap(), 0]);
        } else {
            events.extend([end, if value.is_null() { 3 } else { 2 }]);
        }
    }
    let (mut keys, mut events) = (String::new(), Vec::new());
    lend(value, 0, &mut keys, &mut events);
    let mut dst = vec![0; keys.len() * 6 + events.len() * 5];
    let n = k::cl_assets_admitted(keys.as_bytes(), &events, &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    dst
}
pub(crate) fn targets(root: Option<&Path>, admitted: Option<&serde_json::Value>) -> Vec<Target> {
    let mut dirs = 0;
    if let Some(root) = root {
        for i in 0..4 {
            let dir = string(0, |d| k::cl_assets_dir(i, d));
            if root.join(dir).join("Cargo.toml").is_file() {
                dirs |= 1 << i;
            }
        }
    }
    let parse = |input: &[u8]| {
        let mut text = vec![0; input.len() + 32];
        let mut rows = vec![0; 3 * (input.len() + 4)];
        let n = if admitted.is_some() {
            k::cl_icons_targets(input, true, dirs, &mut text, &mut rows)
        } else {
            k::cl_icons_shipped_targets(input, dirs, &mut text, &mut rows)
        }
        .unwrap();
        if n == u32::MAX - 1 {
            return None;
        }
        Some(
            rows[..3 * n as usize]
                .chunks_exact(3)
                .map(|r| {
                    let name = std::str::from_utf8(&text[r[0] as usize..r[1] as usize]).unwrap();
                    let from = [1, 2, 4, 8]
                        .into_iter()
                        .filter(|&bit| r[2] & bit != 0)
                        .map(|bit| {
                            string(name.len(), |d| k::cl_assets_origin(name.as_bytes(), bit, d))
                        })
                        .collect();
                    Target {
                        name: name.into(),
                        from,
                    }
                })
                .collect(),
        )
    };
    let mut attempt = 0;
    loop {
        let mut path = [0; 16];
        let cmd =
            k::cl_assets_manifest(attempt, admitted.is_some(), root.is_some(), &mut path).unwrap();
        attempt += 1;
        let input = match cmd >> 32 {
            0 => return vec![],
            1 => admitted_keys(admitted.unwrap()),
            2 => {
                let file = std::str::from_utf8(
                    &path[..u32::try_from(cmd & u64::from(u32::MAX)).unwrap() as usize],
                )
                .unwrap();
                let Ok(bytes) = ordinary(&root.unwrap().join(file)) else {
                    continue;
                };
                bytes
            }
            _ => unreachable!(),
        };
        if let Some(selected) = parse(&input) {
            return selected;
        }
    }
}
pub(crate) fn without(name: &str) -> Option<String> {
    let s = string(name.len(), |d| k::cl_icons_without(name.as_bytes(), d));
    (!s.is_empty()).then_some(s)
}
fn select(cx: &LowerCx, others: bool) -> Vec<Target> {
    let (s, ends) = pack(cx.targets.iter().map(|t| &t.name));
    let mut ids = vec![0; ends.len()];
    let n = if others {
        k::cl_icons_non_apple_targets(s.as_bytes(), &ends, &mut ids)
    } else {
        k::cl_icons_shipped(s.as_bytes(), &ends, false, &mut ids)
    }
    .unwrap();
    ids[..n as usize]
        .iter()
        .map(|&i| cx.targets[i as usize].clone())
        .collect()
}
pub(crate) fn non_apple_targets(cx: &LowerCx) -> Vec<Target> {
    select(cx, true)
}
pub(crate) fn shipped(cx: &LowerCx) -> Vec<Target> {
    select(cx, false)
}
pub(crate) fn named(cx: &LowerCx, name: &str) -> Option<Resolved> {
    let (s, ends) = pack(cx.icons.iter().map(|r| &r.name));
    let (sf, labels) = pack(cx.icons.iter().map(|r| &r.sf));
    let i = k::cl_icons_named(
        s.as_bytes(),
        &ends,
        sf.as_bytes(),
        &labels,
        name.as_bytes(),
        &vec![0; ends.len()],
        &mut vec![0; 2 * ends.len() + 1],
        &mut vec![0; 8 * ends.len() + 2],
    )
    .unwrap();
    cx.icons.get(i as usize).cloned()
}
pub(crate) fn role_or_accessory(cx: &LowerCx, name: &str) -> Option<&'static str> {
    let symbol_role = |s: &str| {
        let i = k::cl_assets_symbol_role(s.as_bytes()).unwrap();
        exact_kernel_style::generated::SYMBOL_ROLES
            .get(i as usize)
            .copied()
    };
    let direct = symbol_role(name);
    let role = direct.or_else(|| symbol_role(&named(cx, name)?.sf))?;
    k::cl_icons_role_or_accessory(direct.is_some(), role.as_bytes())
        .unwrap()
        .then_some(role)
}
pub(crate) fn mark_refused(cx: &mut LowerCx, names: impl IntoIterator<Item = String>) {
    let incoming: Vec<_> = names.into_iter().collect();
    let (s, ends) = pack(incoming.iter());
    let mut text = vec![0; s.len()];
    let mut ranges = vec![0; ends.len() * 2];
    let count = k::cl_assets_append_refused(s.as_bytes(), &ends, &mut text, &mut ranges).unwrap();
    cx.icons_refused.extend(
        ranges[..count as usize * 2]
            .chunks_exact(2)
            .map(|r| String::from_utf8(text[r[0] as usize..r[1] as usize].to_vec()).unwrap()),
    );
}
pub(crate) fn is_refused(cx: &LowerCx, name: &str) -> bool {
    let (s, e) = pack(cx.icons_refused.iter());
    k::cl_icons_is_refused(
        s.as_bytes(),
        &e,
        name.as_bytes(),
        &mut vec![0; 2 * e.len() + 1],
        &mut vec![0; 4 * e.len() + 2],
    )
    .unwrap()
}
pub(crate) fn used(cx: &mut LowerCx, name: &str) {
    let (s, e) = pack(cx.icons_used.iter());
    if k::cl_icons_used(
        s.as_bytes(),
        &e,
        name.as_bytes(),
        &mut vec![0; 2 * e.len() + 1],
        &mut vec![0; 4 * e.len() + 2],
    )
    .unwrap()
    {
        cx.icons_used.push(name.into())
    }
}
pub(crate) fn kept(cx: &LowerCx) -> Vec<Resolved> {
    let (s, e) = pack(cx.icons_used.iter());
    let (names, labels) = pack(cx.icons.iter().map(|r| &r.name));
    let mut selected = vec![0; labels.len()];
    let n = k::cl_icons_kept(
        s.as_bytes(),
        &e,
        cx.icons_computed,
        names.as_bytes(),
        &labels,
        &vec![0; labels.len()],
        &mut selected,
        &mut vec![0; 2 * labels.len() + 1],
        &mut vec![0; 8 * labels.len() + 2],
    )
    .unwrap();
    selected[..n as usize]
        .iter()
        .map(|&i| cx.icons[i as usize].clone())
        .collect()
}
fn header(cx: &LowerCx) -> [u32; 4] {
    [
        u32::try_from(cx.icons.len()).expect("asset offset exceeds u32"),
        u32::try_from(cx.icons_refused.len()).expect("asset offset exceeds u32"),
        u32::try_from(cx.icons_used.len()).expect("asset offset exceeds u32"),
        u32::from(cx.icons_computed),
    ]
}
pub(crate) fn computed(cx: &mut LowerCx) {
    let mut h = header(cx);
    assert!(k::cl_icons_computed(&mut h).unwrap());
    cx.icons_computed = h[3] != 0;
}
pub(crate) fn clear(cx: &mut LowerCx, targets: Vec<Target>) {
    let mut h = header(cx);
    assert!(k::cl_icons_clear(&mut h, true).unwrap());
    cx.icons.truncate(h[0] as usize);
    cx.icons_refused.truncate(h[1] as usize);
    cx.icons_used.truncate(h[2] as usize);
    cx.icons_computed = h[3] != 0;
    cx.targets = targets;
}
pub(crate) fn declare<'a>(
    cx: &mut LowerCx,
    icons: &[forma::Icon],
    home: &dyn Fn(&forma::Icon) -> Home<'a>,
    span: &dyn Fn(u32, u32) -> Span,
    exported: &dyn Fn(&str) -> bool,
) -> Vec<LowerError> {
    let others = non_apple_targets(cx);
    let (blank, others_end) = pack(others.iter().map(|t| &t.name));
    let (mut text, mut ends, mut lines, mut names) =
        (String::new(), vec![], vec![], Vec::<&str>::new());
    let (mut result, mut errors) = (vec![], vec![]);
    let mut slots = vec![0; 2 * icons.len() + 1];
    for icon in icons {
        let at = span(icon.line, icon.col);
        let house = home(icon);
        let svg = match svg_of(icon, house, cx.icon_paths.as_mut()) {
            Ok(v) => v,
            Err(message) => {
                errors.push(LowerError {
                    id: "forma-icon-svg",
                    span: at,
                    message,
                });
                continue;
            }
        };
        let svg = svg.as_ref();
        let path = svg.map_or("", |x| x.path.as_str());
        let path = string(path.len(), |d| {
            k::cl_assets_resolve(
                kind(svg) == 1,
                svg.is_some_and(|v| v.even_odd),
                path.as_bytes(),
                d,
            )
        });
        let row = Resolved {
            name: icon.name.clone(),
            sf: icon.sf.clone().unwrap_or_default(),
            view_box: svg.map(|s| s.view_box.clone()).unwrap_or_default(),
            path,
            svg: icon.svg.clone().unwrap_or_default(),
        };
        let form = row.form();
        let i = k::cl_icons_declare(
            text.as_bytes(),
            &ends,
            &lines,
            icon.line,
            icon.written,
            form.as_bytes(),
            &mut slots,
        )
        .unwrap();
        if i == u32::MAX - 1 {
            text.push_str(&form);
            ends.push(u32::try_from(text.len()).expect("asset offset exceeds u32"));
            lines.push(icon.written);
            names.push(&icon.name);
        } else if let Some(first) = names.get(i as usize) {
            let message = string(2 * (first.len() + icon.name.len()), |d| {
                k::cl_assets_duplicate(first.as_bytes(), icon.name.as_bytes(), d)
            });
            errors.push(LowerError {
                id: "forma-icon-duplicate",
                span: at,
                message,
            });
        }
        let owner = house.package.unwrap_or("");
        let why = svg.and_then(|s| s.not_template.as_deref()).unwrap_or("");
        let fix = svg.map_or("", |s| &*s.fix);
        let role = icon
            .sf
            .as_deref()
            .and_then(crate::symbols::role_by_apple_name)
            .unwrap_or("");
        for t in &cx.targets {
            let mut buf = vec![
                0;
                2048 + why.len()
                    + fix.len()
                    + 4 * (owner.len()
                        + t.name.len()
                        + row.name.len()
                        + row.svg.len()
                        + row.sf.len()
                        + blank.len()
                        + role.len()
                        + others_end.len())
            ];
            let v = k::cl_assets_missing(
                row.name.as_bytes(),
                t.name.as_bytes(),
                icon.sf.is_some(),
                row.sf.as_bytes(),
                role.as_bytes(),
                kind(svg),
                house.package.is_some(),
                owner.as_bytes(),
                row.svg.as_bytes(),
                why.as_bytes(),
                fix.as_bytes(),
                blank.as_bytes(),
                &others_end,
                &mut buf,
            )
            .unwrap();
            if v != 0 {
                let id = if v >> 32 == 1 {
                    "forma-icon-missing"
                } else {
                    "forma-icon-svg"
                };
                assert_ne!(u32::try_from(v & u64::from(u32::MAX)).unwrap(), u32::MAX);
                buf.truncate(u32::try_from(v & u64::from(u32::MAX)).unwrap() as usize);
                errors.push(LowerError {
                    id,
                    span: at,
                    message: String::from_utf8(buf).unwrap(),
                });
            }
        }
        result.push(row);
    }
    let (names, ends) = pack(icons.iter().map(|i| &i.name));
    let (s, labels) = pack(result.iter().map(|r| &r.name));
    let exported: Vec<_> = result.iter().map(|r| u8::from(exported(&r.name))).collect();
    let mut h = header(cx);
    let mut refused = vec![0; ends.len()];
    let mut kept = vec![0; labels.len()];
    assert!(
        k::cl_assets_icon_commit(
            names.as_bytes(),
            &ends,
            s.as_bytes(),
            &labels,
            &exported,
            &mut refused,
            &mut kept,
            &mut h,
            &mut slots,
            &mut vec![0; 8 * (labels.len() + ends.len()) + 2]
        )
        .unwrap()
    );
    let n = h[1] as usize - cx.icons_refused.len();
    cx.icons_refused
        .extend(refused[..n].iter().map(|&i| icons[i as usize].name.clone()));
    cx.icons_used = kept[..h[2] as usize]
        .iter()
        .map(|&i| result[i as usize].name.clone())
        .collect();
    cx.icons = result;
    cx.icons_computed = h[3] != 0;
    errors
}
