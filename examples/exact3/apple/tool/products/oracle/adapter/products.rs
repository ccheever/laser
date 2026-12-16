use super::*;
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};

pub(super) mod k {
    include!(concat!(env!("PRODUCTS_LIB"), "/abi/products.rs"));
}

// The generated binding checks slice widths and status. K either writes
// the complete answer or requests the exact space for a second call.
pub(super) fn bytes(mut write: impl FnMut(&mut [u8]) -> i64) -> Vec<u8> {
    let mut data = Vec::new();
    let n = write(&mut data);
    if n < 0 {
        let len = u32::try_from(-n).expect("product exceeds the K byte window");
        data.resize(len as usize, 0);
        assert_eq!(write(&mut data), -n);
    }
    data
}

fn path(bytes: Vec<u8>) -> PathBuf {
    OsString::from_vec(bytes).into()
}

pub fn product_directory(name: &str) -> PathBuf {
    let shared = std::env::var_os("EXACT_HOURLY_SHARED_PRODUCTS").unwrap_or_default();
    let private = std::env::var_os("EXACT_HOURLY_PRODUCTS");
    let p = private.as_deref().unwrap_or(OsStr::new("")).as_bytes();
    let needs_root = k::at_products_need_root(shared.as_bytes(), name.as_bytes(), private.is_some())
        .unwrap();
    let base = needs_root.then(root).unwrap_or_default();
    path(bytes(|dst| {
        k::at_product_directory(
            base.as_os_str().as_bytes(),
            name.as_bytes(),
            &[],
            p,
            !needs_root,
            dst,
        )
        .unwrap()
    }))
}

fn source(r: u32, app: &str) -> PathBuf {
    let base = root();
    path(bytes(|dst| {
        k::at_products_source(r, base.as_os_str().as_bytes(), app.as_bytes(), dst).unwrap()
    }))
}

pub(super) fn default_app() -> String {
    String::from_utf8(bytes(|dst| k::at_products_default(dst).unwrap())).unwrap()
}

pub(super) fn tag(action: &BuildAction<'_>) -> u32 {
    match action {
        BuildAction::Compile => 0,
        BuildAction::Link => 1,
        BuildAction::LinkWithLaunchAudit(_) => 2,
        BuildAction::LinkOwn(_) => 3,
        BuildAction::LinkObserved(_) => 4,
        BuildAction::LinkOrigin => 5,
        BuildAction::LinkOriginProbe(_) => 6,
        #[cfg(test)]
        BuildAction::OriginLinkSeed { .. } => 7,
        BuildAction::LinkImageFieldProbe => 8,
        BuildAction::LinkScrollOnlyAutomationSeed => 9,
        BuildAction::RecordSwift { .. } => 10,
        BuildAction::PrepareAndLink(_) => 11,
    }
}

fn finish(r: u32, answer: Result<Option<Product>>) -> Result<Option<Product>> {
    let mut message = [0; 64];
    let n = k::at_products_finish(
        r,
        answer.is_err(),
        matches!(answer, Ok(Some(_))),
        &mut message,
    )
    .unwrap();
    match n {
        0 | 2 => answer,
        1 => Ok(None),
        len => Err(
            std::str::from_utf8(&message[..usize::try_from(len).unwrap()])
                .unwrap()
                .into(),
        ),
    }
}

fn invoke(r: u32, options: Options, app: &str, supplied: Option<&Path>) -> Result<Option<Product>> {
    let default;
    let app = if r & 128 != 0 {
        default = default_app();
        &default
    } else {
        app
    };
    let generated;
    let src = if r & 64 != 0 {
        generated = source(r, app);
        &generated
    } else {
        supplied.unwrap()
    };
    let action = match r & 15 {
        0 => BuildAction::Compile,
        1 => BuildAction::Link,
        8 => BuildAction::LinkImageFieldProbe,
        _ => unreachable!(),
    };
    finish(
        r,
        build_at(
            options,
            (app, src),
            r & 16 != 0,
            r & 32 != 0,
            None,
            action,
            None,
        ),
    )
}

pub fn build(options: Options) -> Result<Product> {
    invoke(k::at_build().unwrap(), options, "", None).map(Option::unwrap)
}
pub fn build_app(options: Options, app: &str) -> Result<Product> {
    invoke(k::at_build_app().unwrap(), options, app, None).map(Option::unwrap)
}
pub fn build_app_from(options: Options, app: &str, src: &Path) -> Result<Product> {
    invoke(k::at_build_app_from().unwrap(), options, app, Some(src)).map(Option::unwrap)
}
pub fn build_image_field_probe(options: Options, app: &str, src: &Path) -> Result<Product> {
    invoke(
        k::at_build_image_field_probe().unwrap(),
        options,
        app,
        Some(src),
    )
    .map(Option::unwrap)
}
pub fn compile_app(options: Options, app: &str) -> Result<()> {
    invoke(k::at_compile_app().unwrap(), options, app, None).map(drop)
}
pub fn compile_app_from(options: Options, app: &str, src: &Path) -> Result<()> {
    invoke(k::at_compile_app_from().unwrap(), options, app, Some(src)).map(drop)
}
fn stamp(
    r: u32,
    session: &str,
    out: &Path,
    supplied: Option<&Path>,
) -> Result<resident::Publication> {
    assert_eq!(r & 15, 12);
    let generated;
    let src = if r & 64 != 0 {
        generated = source(r, "");
        &generated
    } else {
        supplied.unwrap()
    };
    prebuilt::stamp(session, out, src)
}
pub fn build_resident(session: &str, out: &Path) -> Result<resident::Publication> {
    stamp(k::at_build_resident().unwrap(), session, out, None)
}
pub fn build_resident_from(session: &str, out: &Path, src: &Path) -> Result<resident::Publication> {
    stamp(
        k::at_build_resident_from().unwrap(),
        session,
        out,
        Some(src),
    )
}
pub(super) fn app_product(
    options: Options,
    app: &str,
    transport: bool,
    unused: bool,
) -> Result<Product> {
    invoke(
        k::at_app_product(transport, unused).unwrap(),
        options,
        app,
        None,
    )
    .map(Option::unwrap)
}
pub(super) fn app_product_at(
    options: Options,
    source: (&str, &Path),
    transport: bool,
    unused: bool,
    resident: Option<(&str, &Path, ResidentKind)>,
    action: BuildAction<'_>,
    canvas: Option<&canvas::CanvasProduct>,
) -> Result<Product> {
    let r = k::at_app_product_at(
        tag(&action),
        transport,
        unused,
        resident.is_some(),
        canvas.is_some(),
    )
    .unwrap();
    assert_eq!(r & 15, tag(&action));
    finish(
        r,
        build_at(
            options,
            source,
            r & 16 != 0,
            r & 32 != 0,
            resident.filter(|_| r & 256 != 0),
            action,
            canvas.filter(|_| r & 512 != 0),
        ),
    )
    .map(Option::unwrap)
}
