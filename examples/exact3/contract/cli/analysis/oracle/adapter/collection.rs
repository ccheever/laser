use cli_k::collection as k;

/// Publish for the collection port.
pub fn compile_path_ported(path: &Path) -> Result<PortCompiled, Vec<CompileError>> {
    call(
        &mut crate::cx::CompileCx::empty(),
        path,
        0,
        CaptureSites::None,
        false,
        None,
    )
}

/// Publish for the requested platform.
pub fn compile_path_ported_for_target(
    path: &Path,
    target: &str,
) -> Result<PortCompiled, Vec<CompileError>> {
    call(
        &mut crate::cx::CompileCx::empty(),
        path,
        1,
        CaptureSites::None,
        false,
        Some(target),
    )
}

impl PortCompiled {
    #[doc(hidden)]
    pub fn captured(path: &Path, capture: CaptureSites) -> Result<Self, CompileError> {
        call(
            &mut crate::cx::CompileCx::empty(),
            path,
            2,
            capture,
            false,
            None,
        )
        .map_err(first)
    }
}

/// Require a collection result.
pub fn compile_path_collection_mapped(path: &Path) -> Result<CompiledCollection, CompileError> {
    let app = call(
        &mut crate::cx::CompileCx::empty(),
        path,
        3,
        CaptureSites::None,
        false,
        None,
    )
    .map_err(first)?;
    let PortCompiled::Collection(value) = app else {
        unreachable!()
    };
    Ok(value)
}

pub(crate) fn ported_in(
    cx: &mut crate::cx::CompileCx<'_>,
    path: &Path,
    capture: CaptureSites,
    target: Option<&str>,
) -> Result<PortCompiled, Vec<CompileError>> {
    compile_in(cx, path, capture, true, target)
}

pub(crate) fn compile_in(
    cx: &mut crate::cx::CompileCx<'_>,
    path: &Path,
    capture: CaptureSites,
    port: bool,
    target: Option<&str>,
) -> Result<PortCompiled, Vec<CompileError>> {
    call(cx, path, 4, capture, port, target)
}

pub(crate) const CAPTURES: [CaptureSites; 8] = [
    CaptureSites::None,
    CaptureSites::Mapped,
    CaptureSites::WithOmissions,
    CaptureSites::Admission,
    CaptureSites::Verification,
    CaptureSites::Selection,
    CaptureSites::Publication { omissions: false },
    CaptureSites::Publication { omissions: true },
];

fn call(
    cx: &mut crate::cx::CompileCx<'_>,
    path: &Path,
    mode: u32,
    capture: CaptureSites,
    port: bool,
    target: Option<&str>,
) -> Result<PortCompiled, Vec<CompileError>> {
    use contract_lower::LoweredPlan;
    let capture = CAPTURES.iter().position(|&x| x == capture).unwrap() as u32;
    let mut args = [0; 5];
    let none = u32::MAX;
    assert_eq!(
        k::cli_collection_begin(
            mode,
            capture,
            target.map_or(none, |_| 0),
            port.into(),
            &mut args
        )
        .unwrap(),
        4
    );
    let target = if args[2] == none {
        None
    } else {
        Some(target.unwrap())
    };
    let result = lowered::compile_publication_in(
        cx,
        path,
        None,
        CAPTURES[args[0] as usize],
        args[1] != 0,
        target,
        None,
        None,
    );
    let (tag, mapped, count) = match &result {
        Ok((plan, map)) => (matches!(plan, LoweredPlan::Collection(..)) as u32, map.is_some(), 0),
        Err(errors) => (2, false, errors.len()),
    };
    let respond = |errors: usize, directory: bool| {
        let mut reply = [0; 4];
        let status = cli_k::reply::cli_collection_reply(
            args[3], args[4], tag, errors.try_into().unwrap(), mapped, directory, &mut reply,
        ).unwrap();
        assert_eq!(status, reply[0]);
        (status, reply[1] as usize)
    };
    let (mut status, prefix) = respond(count, false);
    let (plan, map) = result.map_err(|mut errors| {
        errors.truncate(prefix);
        errors
    })?;
    let map = map.expect("a mapped compile has a map");
    let mut cells = [0; 13];
    let mut directory = None;
    if status == 4 {
        let root = app_root(path);
        let (next, n) = respond(root.as_ref().err().map_or(0, Vec::len), true);
        directory = Some(root.map_err(|mut errors| {
            errors.truncate(n);
            errors
        })?);
        status = next;
    }
    if status == 1 {
        let mut buf = [0; 128];
        let n = usize::try_from(k::cli_collection_error(&mut buf).unwrap()).unwrap();
        let text = std::str::from_utf8(&buf[..n]).unwrap();
        let mut parts = text.split('\0');
        assert_eq!(parts.next(), Some("lower"));
        return Err(vec![CompileError {
            pass: "lower",
            id: parts.next().unwrap().into(),
            message: parts.next().unwrap().into(),
            span: Span::default(),
            file: Some(path.into()),
            related: Box::new([]),
        }]);
    }
    assert_eq!(status, 0);
    let root = directory.as_ref().map_or(none, |_| 3);
    assert_eq!(k::cli_collection_finish(args[4], tag, 0, 1, 2, root, &mut cells).unwrap(), 0);
    match (cells[1], plan) {
        (0, LoweredPlan::Ordinary(plan)) => {
            assert_eq!(&cells[8..10], &[0, 1]);
            Ok(PortCompiled::Ordinary(plan, map))
        }
        (1, LoweredPlan::Collection(plan, envelope)) => {
            assert_eq!(&cells[8..], &[1, 2, 0, 1, 3]);
            Ok(PortCompiled::Collection(CompiledCollection {
                envelope,
                plan,
                map,
                directory: directory.unwrap(),
            }))
        }
        _ => unreachable!(),
    }
}
