use super::publication_k::{ffi as k, walk};
use super::*;
use exact_session_host::{BuildInput, BuildRecord};

pub(super) fn add_launch_sources(
    sources: &mut Vec<PathBuf>,
    out: &Path,
    options: Options,
    launch_marks: bool,
    audit_launch: Option<&Path>,
) -> Result<()> {
    let mut action = 0;
    loop {
        action = k::at_publication_sources(
            action,
            options.reference,
            options.simulator,
            launch_marks,
            audit_launch.is_some(),
        )
        .unwrap();
        match action {
            0 => return Ok(()),
            1 => fs::write(
                out.join("Links.swift"),
                swift_hooks::launch_hooks(false, false, false, false, options.simulator),
            )
            .map_err(|e| e.to_string())?,
            2 => sources.push(out.join("Links.swift")),
            3 => sources.push(root().join("apple/development/LaunchObservation.swift")),
            4 => sources.push(audit_launch.unwrap().to_owned()),
            90 => {
                return Err(
                    "a launch audit requires a simulator development app with transport".into(),
                )
            }
            _ => unreachable!(),
        }
    }
}

#[doc(hidden)]
pub fn build_app_with_launch_audit(
    options: Options,
    app: &str,
    source: &Path,
    audit: &Path,
) -> Result<Product> {
    app_product_at(
        options,
        (app, source),
        true,
        false,
        None,
        BuildAction::LinkWithLaunchAudit(audit),
        None,
    )
}

#[derive(Serialize)]
#[serde(transparent)]
pub struct Publication {
    product: Product,
    #[serde(skip)]
    build: BuildRecord,
    #[serde(skip)]
    data_app: PathBuf,
    #[serde(skip)]
    _output: fs::File,
    #[serde(skip)]
    manifest: contract::Manifest,
}
pub(super) struct Output<'a> {
    pub(super) path: &'a Path,
    lock: fs::File,
}
impl<'a> Output<'a> {
    pub(super) fn claim(path: &'a Path) -> Result<Self> {
        let mut action = 0;
        let mut file = None;
        let mut error = None;
        loop {
            action = k::at_publication_claim(action, error.is_none()).unwrap();
            match action{
                0=>return Ok(Self{path,lock:file.unwrap()}),
                1=>error=fs::create_dir_all(path).err().map(|e|e.to_string()),
                2=>match fs::File::open(path){Ok(f)=>file=Some(f),Err(e)=>error=Some(e.to_string())},
                3=>error=file.as_ref().unwrap().try_lock().err().map(|e|format!("resident output {} is unavailable: {e}; wait for its owning session or use another output directory", path.display())),
                4=>{drop(file.take());return Err(error.unwrap().into())}
                90=>return Err(error.unwrap().into()),
                _=>unreachable!(),
            }
        }
    }
}
impl std::ops::Deref for Publication {
    type Target = Product;
    fn deref(&self) -> &Product {
        &self.product
    }
}
impl Publication {
    pub(super) fn new(
        product: Product,
        build: BuildRecord,
        output: Output<'_>,
        data_app: &Path,
        manifest: contract::Manifest,
    ) -> Self {
        Self {
            product,
            build,
            data_app: data_app.to_owned(),
            _output: output.lock,
            manifest,
        }
    }
    pub fn build(&self) -> &BuildRecord {
        &self.build
    }
    pub fn manifest(&self) -> &contract::Manifest {
        &self.manifest
    }
    pub fn replace(
        &self,
        session: &str,
        out: &Path,
        source: &Path,
        input: Option<BuildInput>,
    ) -> Result<Self> {
        self.replace_in(None, session, out, source, input)
    }
    pub fn replace_in(
        &self,
        compile_session: Option<&mut contract::CompileSession>,
        session: &str,
        out: &Path,
        source: &Path,
        input: Option<BuildInput>,
    ) -> Result<Self> {
        let mut req = [0; 7];
        let opt = |present| if present { 0 } else { u32::MAX };
        let paths = [out, source, &self.data_app];
        assert!(k::at_publication_replace_in(
            0,
            0,
            2,
            0,
            0,
            1,
            opt(compile_session.is_some()),
            opt(input.is_some()),
            &mut req
        )
        .unwrap());
        prebuilt::stamp_with_session(
            compile_session.filter(|_| req[0] == 0),
            [session][req[1] as usize],
            || Output::claim(paths[req[2] as usize]),
            paths[req[3] as usize],
            paths[req[4] as usize],
            |_| Ok(()),
            Some([self][req[5] as usize]),
            input.filter(|_| req[6] == 0),
        )
    }
}
pub(super) fn supports_multiple_scenes(plan: &exact_plan::Plan) -> bool {
    let mut pool = Vec::new();
    let mut ends = Vec::new();
    for i in 0..plan.strings.len() {
        pool.extend_from_slice(plan.str(exact_plan::StrId(i as u32)).as_bytes());
        ends.push(pool.len().try_into().unwrap());
    }
    let pairs: Vec<_> = plan
        .bindings
        .iter()
        .flat_map(|b| [b.kind as u32, b.id as u32])
        .collect();
    k::at_publication_scenes(
        !plan.route_windows.is_empty(),
        plan.router.is_some(),
        &pool,
        &ends,
        &pairs,
        exact_plan::BindingKind::Prop as u32,
        exact_schema::PropId::Target as u32,
    )
    .unwrap()
}

pub(super) fn app_url_scheme(id: &str) -> String {
    let mut dst = vec![0; (id.len() + 10).min(u32::MAX as usize)];
    let n = k::at_publication_scheme(id.as_bytes(), &mut dst).unwrap();
    assert!(n > 0);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
#[cfg(test)]
pub(super) fn plist(id: &str, images: bool) -> String {
    plist_for_world(id, images, false)
}
#[cfg(test)]
pub(super) fn plist_for_world(id: &str, images: bool, high: bool) -> String {
    plist_with_network(id, "Hello", images, high, false)
}
#[cfg(test)]
pub(super) fn plist_with_network(
    id: &str,
    name: &str,
    images: bool,
    high: bool,
    multiple: bool,
) -> String {
    let mut scratch = vec![0; id.len() + 10];
    let mut dst = vec![0; 4096];
    loop {
        let n = k::at_publication_plist(
            id.as_bytes(),
            name.as_bytes(),
            b"{}",
            b"",
            images,
            high,
            multiple,
            &mut scratch,
            &mut dst,
        )
        .unwrap();
        assert_ne!(n, 0);
        if n < 0 {
            dst.resize((-n) as usize, 0);
            continue;
        }
        dst.truncate(n as usize);
        return String::from_utf8(dst).unwrap();
    }
}
// The typed stamp builder remains the external consumer of options.
pub(super) fn plist_options(
    identifier: &str,
    name: &str,
    images: bool,
    high_refresh: bool,
    multiple_scenes: bool,
    app_fonts: Vec<String>,
    manifest: &contract::Manifest,
) -> exact_apple_stamp::plist::PlistOptions {
    use exact_apple_stamp::plist::{AlternativeName, PlistOptions};
    let source = serde_json::to_vec(&manifest.json).unwrap();
    let mut scratch = vec![0; source.len().max(identifier.len() + 10)];
    let mut fields = vec![0; 256];
    loop {
        let n = k::at_publication_preferences(
            identifier.as_bytes(),
            name.as_bytes(),
            &source,
            images,
            high_refresh,
            multiple_scenes,
            &mut scratch,
            &mut fields,
        )
        .unwrap();
        assert_ne!(n, 0);
        if n > 0 {
            fields.truncate(n as usize);
            break;
        }
        fields.resize((-n) as usize, 0);
    }
    let mut p = PlistOptions::minimal("", "");
    p.url_schemes.clear();
    p.app_fonts = app_fonts;
    p.status_bar_hidden = fields[0] & 1 != 0;
    p.multiple_scenes = fields[0] & 2 != 0;
    p.allows_local_networking = fields[0] & 4 != 0;
    p.high_refresh = fields[0] & 16 != 0;
    let mut at = 1;
    while at < fields.len() {
        let tag = fields[at];
        let n = u32::from_le_bytes(fields[at + 1..at + 5].try_into().unwrap()) as usize;
        at += 5;
        let value = String::from_utf8(fields[at..at + n].to_vec()).unwrap();
        at += n;
        match tag {
            1 => p.bundle_id = value,
            2 => p.executable_name = value,
            3 => p.bundle_name = value,
            5 => p.build_version = value,
            6 => p.short_version = value,
            7 => p.alternative_names.push(AlternativeName {
                name: value,
                pronunciation: None,
            }),
            8 => p.alternative_names.last_mut().unwrap().pronunciation = Some(value),
            9 => p.minimum_os = value,
            12 => p.url_schemes.push(value),
            19 => p.orientations.push(value),
            22 => p.query_schemes.push(value),
            _ => unreachable!(),
        }
    }
    p
}

pub(super) fn worlds(manifest: &serde_json::Value) -> Result<BTreeMap<String, String>> {
    let input = serde_json::to_vec(manifest).unwrap();
    let mut scratch = vec![0; input.len()];
    let mut dst = Vec::new();
    let mut size = [0];
    loop {
        let n = k::at_publication_worlds(&input, &mut scratch, &mut size, &mut dst).unwrap();
        match n {
            -2 => {
                dst.resize(size[0] as usize, 0);
                continue;
            }
            -1 => return Err(String::from_utf8(dst).unwrap().into()),
            ..=-3 => return Err("cannot transport manifest".into()),
            _ => {}
        }
        let mut result = BTreeMap::new();
        let mut at = 0;
        let mut read = |tag| {
            assert_eq!(dst[at], tag);
            let count = u32::from_le_bytes(dst[at + 1..at + 5].try_into().unwrap()) as usize;
            at += 5;
            let s = std::str::from_utf8(&dst[at..at + count])
                .unwrap()
                .to_owned();
            at += count;
            s
        };
        for _ in 0..n {
            result.insert(read(1), read(2));
        }
        return Ok(result);
    }
}
pub(super) fn launch_link(manifest: &serde_json::Value) -> Result<bool> {
    let input = serde_json::to_vec(manifest).unwrap();
    let mut scratch = vec![0; input.len()];
    match k::at_publication_launch_link(&input, &mut scratch).unwrap() {
        0 => Ok(false),
        1 => Ok(true),
        2 => Err("apple must be an object; use {\"launchLink\": false} to opt out".into()),
        3 => Err("apple.launchLink must be true or false; use false to opt out".into()),
        _ => Err("cannot transport manifest".into()),
    }
}
pub fn outcome(product: &Product) -> Result<Outcome> {
    let mut result = Outcome::new(
        serde_json::to_value(product).unwrap(),
        "The Apple bundle is linked.",
    );
    let mut action = 0;
    let mut exists = false;
    loop {
        action = k::at_outcome(action, exists).unwrap();
        let path = match action {
            0 => return Ok(result),
            1 => product.executable.clone(),
            2 => product.bundle.join("Info.plist"),
            3 => product.bundle.parent().unwrap().join("link.map"),
            4 => {
                exists = product.bundle.join("hello.plan").exists();
                continue;
            }
            5 => product.bundle.join("hello.plan"),
            _ => unreachable!(),
        };
        result.artifacts.push(artifact(&path)?);
    }
}

pub(super) fn record_product(
    out: &Path,
    bundle: PathBuf,
    executable: PathBuf,
    identifier: String,
) -> Result<Product> {
    let executable_bytes = fs::metadata(&executable).map_err(|e| e.to_string())?.len();
    let ledger = ledger::of_bundle(&out.join("link.map"), &bundle, &executable)?;
    let bundle_bytes = directory_bytes(&bundle)?;
    let mut total = [0];
    if !k::at_publication_record(
        bundle_bytes,
        &ledger.values().copied().collect::<Vec<_>>(),
        &mut total,
    )
    .unwrap()
    {
        return Err(Failure::Internal(format!(
            "the ledger attributes {} of the bundle's {bundle_bytes} bytes",
            total[0]
        )));
    }
    let product = Product {
        bundle,
        executable,
        identifier,
        bundle_bytes,
        executable_bytes,
        ledger,
    };
    fs::write(
        out.join("product.json"),
        product_bytes(&product),
    )
    .map_err(|e| e.to_string())?;
    Ok(product)
}
pub(super) fn directory_bytes(path: &Path) -> Result<u64> {
    walk::drive(path, None, false).map_err(Into::into)
}
// MARKER_LAYOUT

pub(super) fn verify_executable_markers(
    symbols: &str,
    binary: &[u8],
    e: MarkerExpectations<'_>,
) -> Result<()> {
    let flags = [
        e.development,
        e.reference,
        e.resident,
        e.launch_marks,
        e.notes_checks,
        e.observed,
        e.own_observed,
        e.admits_canvas,
    ]
    .map(u8::from);
    let names = [
        "exact_host_create",
        "--open-own-url",
        "ownURL",
        "org.exact.launch",
        e.sites_symbol,
        "accessibility automation entry unavailable",
        "revisionWork",
        "sceneDidBecomeActive",
        "org.exact.skeleton",
        "exact-launch-mark",
        "exact_snapshot_admits_canvas",
    ];
    let miss = k::at_publication_markers(
        symbols.as_bytes(),
        binary,
        e.sites_symbol.as_bytes(),
        &flags,
    )
    .unwrap();
    if miss == 0 {
        return Ok(());
    }
    check_executable_markers(
        e.flavor,
        e.platform,
        &[(names[miss.unsigned_abs() as usize - 1], miss > 0, miss < 0)],
    )
}
// MARKER_DIAGNOSTIC

pub(super) fn prepare_bundle(bundle: &Path) -> Result<()> {
    let mut step = 0;
    let mut found = false;
    loop {
        step = k::at_publication_prepare(step, found).unwrap();
        match step {
            0 => return Ok(()),
            1 => found = bundle.is_symlink(),
            2 => found = bundle.join("ExactModules.json").is_file(),
            3 => found = bundle.join("Frameworks").is_dir(),
            4 => fs::remove_dir_all(bundle).map_err(|e| e.to_string())?,
            5 => fs::create_dir_all(bundle).map_err(|e| e.to_string())?,
            91 => return Err("product bundle cannot be a symlink".into()),
            _ => unreachable!(),
        }
    }
}
pub(super) fn finalize_bundle(
    out: &Path,
    bundle: PathBuf,
    executable: PathBuf,
    identifier: String,
    plist: &str,
    simulator: bool,
) -> Result<Product> {
    let mut step = 0;
    loop {
        step = k::at_publication_finalize(step, simulator).unwrap();
        match step {
            1 => {
                crate::run("xcrun", &["strip".into(), executable.display().to_string()])?;
            }
            2 => fs::write(bundle.join("Info.plist"), plist).map_err(|e| e.to_string())?,
            3 => native_views::sign_frameworks(&bundle, "-", false)?,
            4 => {
                crate::run(
                    "/usr/bin/codesign",
                    &[
                        "--force".into(),
                        "--sign".into(),
                        "-".into(),
                        bundle.display().to_string(),
                    ],
                )?;
            }
            5 => return record_product(out, bundle, executable, identifier),
            _ => unreachable!(),
        }
    }
}

fn product_bytes(product: &Product) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    let mut text = Vec::new();
    let mut ends = Vec::new();
    let mut numbers = vec![product.executable_bytes, product.bundle_bytes];
    let mut longest = 0;
    let mut field = |s: &[u8]| {
        longest = longest.max(s.len());
        text.extend_from_slice(s);
        ends.push(u32::try_from(text.len()).unwrap());
    };
    field(product.bundle.as_os_str().as_bytes());
    field(product.executable.as_os_str().as_bytes());
    field(product.identifier.as_bytes());
    for (key, &n) in &product.ledger {
        field(key.as_bytes());
        numbers.push(n);
    }
    let mut scratch = vec![0; longest * 6 + 2];
    let mut output = vec![0; 512];
    loop {
        let n = k::at_publication_json(&text, &ends, &numbers, &mut scratch, &mut output).unwrap();
        assert_ne!(n, 0);
        if n > 0 {
            output.truncate(n as usize);
            return output;
        }
        output.resize((-n) as usize, 0);
    }
}
