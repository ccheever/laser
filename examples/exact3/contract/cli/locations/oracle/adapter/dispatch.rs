fn loc_files_of(errors: &[CompileError]) -> Vec<u32> {
    errors
        .iter()
        .enumerate()
        .map(|(i, e)| e.file.as_ref().map_or(u32::MAX, |_| i as u32))
        .collect()
}
fn loc_errors(errors: &[CompileError], first: bool) -> Vec<CompileError> {
    let mut words = vec![0; errors.len() * 6];
    let n = cli_k::cli_loc_errors(&loc_files_of(errors), first, &mut words).unwrap();
    words[..usize::try_from(n).unwrap() * 6]
        .chunks_exact(6)
        .map(|r| CompileError {
            pass: errors[r[0] as usize].pass,
            id: errors[r[1] as usize].id.clone(),
            message: errors[r[2] as usize].message.clone(),
            span: errors[r[3] as usize].span,
            file: if r[4] == u32::MAX {
                None
            } else {
                errors[r[4] as usize].file.clone()
            },
            related: errors[r[5] as usize].related.clone(),
        })
        .collect()
}
impl SourceMap {
    fn loc_graph(&self, absent: &[&Path]) -> crate::SourceGraph {
        let mut graph = self.graph_base.tail_with_design(self.compiled_design());
        // Intern OS paths by Path equality, as required by the graph ABI.
        let mut paths = Vec::<std::path::PathBuf>::new();
        let mut intern = |p: &Path| -> u32 {
            if let Some(id) = paths.iter().position(|x| x == p) {
                return id as u32;
            }
            paths.push(p.to_path_buf());
            (paths.len() - 1) as u32
        };
        let sources: Vec<_> = graph.sources.iter().map(|s| intern(&s.path)).collect();
        let read: Vec<_> = graph.consulted.iter().map(|s| intern(s)).collect();
        let packages: Vec<_> = graph
            .packages
            .iter()
            .flat_map(|p| [intern(&p.root), intern(&p.manifest)])
            .collect();
        let owners: Vec<_> = graph
            .owners
            .iter()
            .flat_map(|p| [intern(&p.root), intern(&p.manifest)])
            .collect();
        let exclude: Vec<_> = absent.iter().map(|s| intern(s)).collect();
        let mut dst = vec![0; 5 + sources.len() + read.len() + graph.owners.len()];
        let n = cli_k::cli_loc_graph(
            &sources,
            &read,
            &packages,
            &owners,
            &loc_files_of(&graph.errors),
            &exclude,
            &mut dst,
        )
        .unwrap();
        let cut = 5 + dst[0] as usize;
        graph.sources = dst[5..cut]
            .iter()
            .map(|&i| graph.sources[i as usize].clone())
            .collect();
        graph.consulted = dst[cut..usize::try_from(n).unwrap()]
            .iter()
            .map(|&i| paths[i as usize].clone())
            .collect();
        graph.packages.truncate(dst[1] as usize);
        graph.errors = loc_errors(&graph.errors[..dst[3] as usize], false);
        graph.owners.truncate(dst[4] as usize);
        graph
    }
    /// Captured source graph.
    pub fn source_graph(&self) -> crate::SourceGraph {
        self.loc_graph(&[])
    }
    /// Inputs contributing bytes to this publication.
    pub fn publication_graph(&self) -> crate::SourceGraph {
        self.loc_graph(
            &self
                .sources
                .absent_package_designs
                .iter()
                .map(|p| p.as_path())
                .collect::<Vec<_>>(),
        )
    }
}

fn loc_context<'a>() -> crate::cx::CompileCx<'a> {
    let mut dst = [0; 8];
    assert!(cli_k::cli_loc_context(&mut dst).unwrap());
    let [
        0,
        u32::MAX,
        u32::MAX,
        u32::MAX,
        u32::MAX,
        u32::MAX,
        u32::MAX,
        u32::MAX,
    ] = dst
    else {
        panic!("unexpected producer handle for empty context")
    };
    crate::cx::CompileCx::default()
}
fn loc_compile(
    path: &Path,
    source: Option<&str>,
    capture: CaptureSites,
    inline: bool,
) -> Result<(exact_plan::Plan, Option<SourceMap>), Vec<CompileError>> {
    let supplied = source.is_some();
    let mapped = capture.is_mapped();
    let mut dst = [0; 5];
    let mut stage =
        cli_k::cli_loc_compile(supplied, mapped, 0, u32::MAX, u32::MAX, 0, &mut dst).unwrap();
    let read;
    let bytes = if stage == 10 {
        match crate::read_source(path) {
            Ok(s) => {
                read = s;
                stage =
                    cli_k::cli_loc_compile(supplied, mapped, 10, 0, u32::MAX, 0, &mut dst).unwrap();
                &read
            }
            Err(e) => {
                assert_eq!(
                    cli_k::cli_loc_compile(supplied, mapped, 10, u32::MAX, u32::MAX, 1, &mut dst)
                        .unwrap(),
                    1
                );
                return Err(loc_errors(&[e], true));
            }
        }
    } else {
        source.unwrap()
    };
    assert_eq!((stage, dst[1]), (11, 0));
    let profile = contract_lower::Profile::Web;
    let result = if inline {
        super::lowered::compile_path_warned_inline(path, bytes, capture, true, profile, None)
    } else {
        super::lowered::compile_path_warned_in(
            &mut loc_context(),
            path,
            bytes,
            capture,
            true,
            profile,
            None,
        )
    };
    let (value, map, errors) = match &result {
        Ok((_, m)) => (0, m.as_ref().map_or(u32::MAX, |_| 0), 0),
        Err(e) => (u32::MAX, u32::MAX, e.len() as u32),
    };
    match cli_k::cli_loc_compile(supplied, mapped, stage, value, map, errors, &mut dst).unwrap() {
        0 => {
            let (plan, map) = result.ok().unwrap();
            assert_eq!(dst[2], 0);
            Ok((plan, if dst[3] == 0 { map } else { None }))
        }
        1 => Err(loc_errors(
            &result.err().unwrap()[..dst[4] as usize],
            !inline,
        )),
        _ => panic!("invalid compile completion"),
    }
}
/// Inline publication with an explicit read and mapped completion.
pub fn compile_path_mapped_inline(
    path: &Path,
    development_provenance: bool,
) -> Result<(exact_plan::Plan, SourceMap), Vec<CompileError>> {
    let capture = CaptureSites::Publication {
        omissions: development_provenance,
    };
    let (plan, map) = loc_compile(path, None, capture, true)?;
    crate::check_plan_target(&plan, "web", map.as_ref(), path)
        .map_err(|e| loc_errors(&e, false))?;
    Ok((plan, map.expect("map requested")))
}
