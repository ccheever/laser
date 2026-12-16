// Keep the original compiler's values pinned while K selects the next provider.
enum Independent {
    Surface(SurfaceFindings),
    Clocks(Vec<CompileError>),
}

fn independent(path: &Path, kind: u32) -> Found<Independent> {
    let mut op = k::cli_advice_begin(kind).unwrap();
    let mut text = None;
    let mut root = None;
    let mut loaded = None;
    let mut result = None;
    loop {
        let response = match op {
            22 => read_source(path)
                .map(|value| text = Some(value))
                .map_err(|error| vec![error]),
            21 => app_root(path).map(|dir| root = Some(dir)),
            26 => sources::load(path, text.as_ref().unwrap(), root.as_ref().unwrap())
                .map(|pair| loaded = Some(pair)),
            27 => {
                let (file, sources) = loaded.as_ref().unwrap();
                contract_lower::check_collection_port(file)
                    .map_err(|error| vec![sources.resolve(error.into())])
            }
            28 => {
                let (file, sources) = loaded.as_ref().unwrap();
                surface_advice(root.as_ref().unwrap(), file, sources)
                    .map(|value| result = Some(Independent::Surface(value)))
            }
            29 => {
                let (file, sources) = loaded.as_ref().unwrap();
                result = Some(Independent::Clocks(clock_advice(file, sources)));
                Ok(())
            }
            _ => unreachable!(),
        };
        op = k::cli_advice_resume(kind, op, response.is_err().into(), false, false, false).unwrap();
        if op == 1 {
            return Err(response.unwrap_err());
        }
        response.unwrap();
        if op == 0 {
            return Ok(result.unwrap());
        }
    }
}

/// Collect surface findings for an independently loaded program.
pub fn surface_findings(path: &Path) -> Found<SurfaceFindings> {
    let Independent::Surface(value) = independent(path, 2)? else {
        unreachable!()
    };
    Ok(value)
}

/// Collect resource-clock warnings for an independently loaded program.
pub fn resource_clock_warnings(path: &Path) -> Found<Vec<CompileError>> {
    let Independent::Clocks(value) = independent(path, 3)? else {
        unreachable!()
    };
    Ok(value)
}
