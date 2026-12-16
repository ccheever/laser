fn request(
    id: u32,
    completed: u32,
    mut options: Options,
    app: &str,
    source: &Path,
) -> Result<Product> {
    let mut job = [0; 3];
    let data = output(|dst| {
        k::at_core_product(
            id,
            completed,
            options.reference,
            app.as_bytes(),
            source.as_os_str().as_bytes(),
            &mut job,
            dst,
        )
    });
    match job[1] {
        1 => {
            return Err(Failure::usage(
                exact_diag::ids::CLI_UNEXPECTED_ARGUMENT,
                text(data),
            ))
        }
        2 | 3 => {
            options = Options {
                simulator: false,
                development: job[0] & 32 != 0,
                reference: false,
            }
        }
        _ => {}
    }
    let args = frames(&data);
    let name = std::str::from_utf8(args[0]).unwrap();
    let source = Path::new(OsStr::from_bytes(args[1]));
    let path = if id == 4 {
        source.to_owned()
    } else {
        root().join(source)
    };
    let tag = own(job[0]).unwrap();
    let action = if job[0] & 8 != 0 {
        BuildAction::LinkObserved(tag)
    } else {
        BuildAction::LinkOwn(tag)
    };
    app_product_at(options, (name, &path), true, false, None, action, None)
}
pub fn build_core(o: Options) -> Result<Product> {
    request(0, 0, o, "", Path::new(""))
}
pub fn build_core_seed(o: Options) -> Result<Product> {
    request(1, 0, o, "", Path::new(""))
}
pub fn build_tier2(o: Options) -> Result<Product> {
    request(2, 0, o, "", Path::new(""))
}
pub fn build_app_core(o: Options, a: &str) -> Result<Product> {
    request(3, 0, o, a, Path::new(""))
}
pub fn build_app_core_from(o: Options, a: &str, s: &Path) -> Result<Product> {
    request(4, 0, o, a, s)
}
pub fn build_app_core_seed(o: Options, a: &str) -> Result<Product> {
    request(5, 0, o, a, Path::new(""))
}
fn empty() -> Options {
    Options {
        simulator: false,
        development: false,
        reference: false,
    }
}
pub fn build_dev_device() -> Result<Product> {
    request(6, 0, empty(), "", Path::new(""))
}
pub fn build_observed_pair() -> Result<[Product; 2]> {
    Ok([
        request(7, 0, empty(), "", Path::new(""))?,
        request(7, 1, empty(), "", Path::new(""))?,
    ])
}
