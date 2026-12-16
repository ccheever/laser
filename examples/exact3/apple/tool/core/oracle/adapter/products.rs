fn products<const N: usize>(
    id: u32,
    options: Options,
    app: &str,
    source: &Path,
) -> Result<[Product; N]> {
    let mut job = [0; 3];
    let base = root();
    let flags = bits(&[options.simulator, options.development, options.reference]);
    let mut products = Vec::with_capacity(N);
    loop {
        let data = output(|dst| {
            k::at_core_next(
                id,
                flags,
                base.as_os_str().as_bytes(),
                app.as_bytes(),
                source.as_os_str().as_bytes(),
                &mut job,
                dst,
            )
        });
        if job[1] & 4 != 0 {
            return Err(Failure::usage(
                exact_diag::ids::CLI_UNEXPECTED_ARGUMENT,
                text(data),
            ));
        }
        let options = Options {
            simulator: job[1] & 1 != 0,
            development: job[1] & 2 != 0,
            reference: job[1] & 4 != 0,
        };
        let args = frames(&data);
        let name = std::str::from_utf8(args[0]).unwrap();
        let path = Path::new(OsStr::from_bytes(args[1]));
        let tag = own(job[0]).unwrap();
        let action = if job[0] & 8 != 0 {
            BuildAction::LinkObserved(tag)
        } else {
            BuildAction::LinkOwn(tag)
        };
        products.push(app_product_at(
            options,
            (name, path),
            true,
            false,
            None,
            action,
            None,
        )?);
        if job[2] == 0 {
            return Ok(products.try_into().ok().unwrap());
        }
    }
}
fn request(id: u32, options: Options, app: &str, source: &Path) -> Result<Product> {
    let [one] = products(id, options, app, source)?;
    Ok(one)
}
pub fn build_core(o: Options) -> Result<Product> {
    request(0, o, "", Path::new(""))
}
pub fn build_core_seed(o: Options) -> Result<Product> {
    request(1, o, "", Path::new(""))
}
pub fn build_tier2(o: Options) -> Result<Product> {
    request(2, o, "", Path::new(""))
}
pub fn build_app_core(o: Options, a: &str) -> Result<Product> {
    request(3, o, a, Path::new(""))
}
pub fn build_app_core_from(o: Options, a: &str, s: &Path) -> Result<Product> {
    request(4, o, a, s)
}
pub fn build_app_core_seed(o: Options, a: &str) -> Result<Product> {
    request(5, o, a, Path::new(""))
}
fn empty() -> Options {
    Options {
        simulator: false,
        development: false,
        reference: false,
    }
}
pub fn build_dev_device() -> Result<Product> {
    request(6, empty(), "", Path::new(""))
}
pub fn build_observed_pair() -> Result<[Product; 2]> {
    products(7, empty(), "", Path::new(""))
}
