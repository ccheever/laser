fn at_publish_text(issue: u32, sim: bool, a: &str, b: &str) -> String {
    let mut buf = vec![0; a.len() + b.len() + 128];
    let size = crate::at_bridge::at_publish_note(issue, sim, a.as_bytes(), b.as_bytes(), &mut buf).unwrap();
    assert!(size > 0 && size as usize <= buf.len());
    buf.truncate(size as usize);
    String::from_utf8(buf).unwrap()
}

fn at_publish_flag(args: &[String], index: usize) -> Result<&str> {
    let (raw, cuts) = at_compile_words(args);
    let mut spans = vec![0; 4 + args.len() * 2];
    let n = crate::at_bridge::at_catalogue_arguments(&raw, &cuts, &mut spans).unwrap();
    assert!(n >= 4);
    args.get(spans[index] as usize).map(String::as_str)
        .ok_or_else(|| at_catalogue_label_string(5 + index as u32, false).into())
}

#[allow(clippy::too_many_arguments)]
fn at_publish_entry(
    sim: bool, catalogue: &Catalogue, pending: &Path, generation: &Path, workspace: &Path,
    store: Option<&store::Publication<'_>>, ticket: u32, entry: &Entry, jobs: usize,
    compile: &(impl Fn(&mut Vec<String>, usize) -> Result<String> + Sync),
) -> Result<crate::at_bridge::AtRecipeOutcome> {
    use crate::at_bridge as k;
    let relative = at_public_path(6, &at_public_part(5, &root()), &entry.archive, &[])?;
    let copy = at_public_join(pending, &relative);
    fs::create_dir_all(at_public_part(1, &copy)).map_err(|e| e.to_string())?;
    let unkeyable = std::cell::Cell::new(false);
    let bypass = catalogue.inputs.bypass.is_some();
    let next = |phase, ok, hit, local| {
        k::at_publish_recipe(phase, store.is_some(), bypass, ok, hit, local).unwrap()
    };
    let build = || -> Result<PathBuf> {
        eprintln!("{}", at_publish_text(10, sim, &relative.display().to_string(), ""));
        let mut args = entry.args.clone();
        let (directory, name) = recipe_runner::directory(entry)?;
        args[directory] = at_public_join(generation, Path::new(&name)).display().to_string();
        let mut output = None;
        let mut refusal = String::new();
        let mut failure = None;
        let mut action = next(10, true, false, false);
        loop {
            let ok = match action {
                11 => {
                    let private = args[directory].clone();
                    force_build_directory(&mut args, &private);
                    true
                }
                12 => match compile(&mut args, jobs) {
                    Ok(out) => { output = Some(out); true }
                    Err(e) => { failure = Some(e); false }
                }
                13 => {
                    let package = at_publish_flag(&args, 1)?;
                    let dir = at_public_join(workspace, Path::new(&args[directory]));
                    #[cfg(debug_assertions)]
                    let started = std::time::Instant::now();
                    let checked = check_compiler_inputs(output.as_ref().unwrap(), workspace, &dir, |path| {
                        catalogue.inputs.covers(package, path)
                    });
                    #[cfg(debug_assertions)]
                    if std::env::var_os("EXACT_TEST_CATALOGUE_AUDIT").is_some() {
                        eprintln!("Apple {package} dependency audit: {:?}; {:?}", started.elapsed(), checked);
                    }
                    match checked {
                        Ok(()) => true,
                        Err(e) => { refusal = e.to_string(); false }
                    }
                }
                14 => {
                    unkeyable.set(true);
                    eprintln!("{}", at_publish_text(14, sim, &relative.display().to_string(), &refusal));
                    true
                }
                15 => {
                    let (raw, cuts) = at_compile_words(&args);
                    return at_compile_path(&root(), &raw, &cuts, false);
                }
                30 => return Err(failure.unwrap()),
                _ => unreachable!("invalid recipe build"),
            };
            action = next(action, ok, false, unkeyable.get());
        }
    };
    let mut build = Some(build);
    let mut failure = None;
    let mut hit = false;
    let mut action = next(0, true, false, false);
    loop {
        let request = match action {
            1 => store.unwrap().restore(&entry.key, &copy, build.take().unwrap()).map(|restored| hit = restored),
            2 => store::build_into(&copy, build.take().unwrap()),
            3 => {
                #[cfg(debug_assertions)]
                let started = std::time::Instant::now();
                catalogue.inputs.verify_archive(at_publish_flag(&entry.args, 1)?, at_publish_flag(&entry.args, 2)?)?;
                #[cfg(debug_assertions)]
                if std::env::var_os("EXACT_TEST_CATALOGUE_AUDIT").is_some() {
                    eprintln!("Apple archive input verification: {:?}", started.elapsed());
                }
                Ok(())
            }
            4 => store.unwrap().commit(&entry.key, &copy),
            5 => {
                let mut row = [k::AtRecipeOutcome::default()];
                let result = k::at_catalogue_audit(ticket, hit, unkeyable.get(), store.is_some(), &mut row).unwrap();
                assert!(result == 1 || result == 2);
                return Ok(row[0]);
            }
            30 => return Err(failure.unwrap()),
            _ => unreachable!("invalid recipe restore"),
        };
        failure = request.err();
        action = next(action, failure.is_none(), hit, unkeyable.get());
    }
}

fn publish_with_compiler(
    simulator: bool,
    catalogue: Catalogue,
    handed_to: Option<&Path>,
    open_store: impl FnOnce() -> Result<store::Store>,
    jobs: Option<usize>,
    compile: impl Fn(&mut Vec<String>, usize) -> Result<String> + Sync,
) -> Result<PathBuf> {
    use crate::at_bridge as k;
    let parent = at_public_part(1, &catalogue.directory);
    let bypass = catalogue.inputs.bypass;
    let mut lock = None;
    let mut jobs = jobs;
    let mut opener = Some(open_store);
    let store = std::cell::OnceCell::new();
    let mut pending = PathBuf::new();
    let mut cleanup = None;
    let mut generation = PathBuf::new();
    let mut workspace = PathBuf::new();
    let mut scratch_cleanup = None;
    let mut publication = None;
    let mut totals = [k::AtCatalogueTotals::default()];
    let mut destination = None;
    let mut directories = None;
    let mut old = None;
    let mut failure = None;
    let mut detail = String::new();
    let mut phase = 0;
    let mut result = 1;
    loop {
        let action = k::at_publish_next(phase, result, bypass.is_some(), totals[0].private != 0, handed_to.is_some()).unwrap();
        phase = action;
        let request: Result<()> = match action {
            1 => fs::create_dir_all(&parent).map_err(|e| e.to_string().into()),
            2 => store::lock(&at_public_part(2, &parent)).map(|fd| lock = Some(fd)).map_err(|e| e.to_string().into()),
            3 => {
                result = u32::from(catalogue.directory.exists());
                continue;
            }
            4 => catalogue.read(simulator).map(|p| destination = Some(p)),
            5 => jobs.map_or_else(recipe_runner::job_limit, Ok).map(|n| jobs = Some(n)),
            6 => { eprintln!("{}", at_publish_text(6, simulator, bypass.unwrap(), "")); Ok(()) }
            7 => opener.take().unwrap()().map(|s| assert!(store.set(s).is_ok())),
            8 => { eprintln!("{}", at_publish_text(8, simulator, &detail, "")); Ok(()) }
            9 => {
                pending = at_public_part(3, &catalogue.directory);
                store::remove_if_present(&pending).map_err(|e| e.to_string().into())
            }
            10 => fs::create_dir(&pending).map(|_| cleanup = Some(prebuilt::Building(pending.clone())))
                .map_err(|e| e.to_string().into()),
            11 => {
                generation = at_public_join(&catalogue.scratch, Path::new(&catalogue.key));
                workspace = root();
                let absolute = at_public_join(&workspace, &generation);
                store::remove_if_present(&absolute).map(|_| scratch_cleanup = Some(prebuilt::Building(absolute)))
                    .map_err(|e| e.to_string().into())
            }
            12 => {
                publication = store.get().map(|s| s.publication(&catalogue.key));
                let loan = publication.as_ref();
                recipe_runner::indexed(&catalogue.entries, jobs.unwrap(), |id, entry, share| {
                    at_publish_entry(simulator, &catalogue, &pending, &generation, &workspace,
                                     loan, id, entry, share, &compile)
                }).map(|outcomes| {
                    let (workers, rows): (Vec<_>, Vec<_>) = outcomes.into_iter().unzip();
                    assert!(k::at_catalogue_totals(bypass.is_some(), catalogue.entries.len() as u32,
                        &rows, &workers, &mut totals).unwrap());
                })
            }
            13 => {
                #[cfg(debug_assertions)]
                let started = std::time::Instant::now();
                let checked = catalogue.inputs.snapshot.verify();
                #[cfg(debug_assertions)]
                if checked.is_ok() && std::env::var_os("EXACT_TEST_CATALOGUE_AUDIT").is_some() {
                    eprintln!("Apple catalogue input verification: {:?}", started.elapsed());
                }
                checked
            }
            14 => {
                let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                    .map_err(|error| error.to_string())?.as_nanos();
                destination = Some(at_public_path(7, &catalogue.directory, Path::new(&time.to_string()),
                    std::process::id().to_string().as_bytes())?);
                Ok(())
            }
            15 => {
                let local = totals[0].private;
                destination.get_or_insert_with(|| [Some(catalogue.directory.as_path()), handed_to][local as usize].unwrap().to_owned());
                fs::write(at_public_part(8, &pending), at_public_stamp(local != 0, &catalogue.key))
                    .map_err(|e| e.to_string().into())
            }
            16 => store::activate_catalogue(&pending, destination.as_ref().unwrap()),
            17 => {
                directories = at_public_join(&root(), &catalogue.scratch).read_dir().ok();
                result = u32::from(directories.is_some());
                continue;
            }
            18 => {
                result = match directories.as_mut().unwrap().next() {
                    Some(Ok(dir)) if k::at_publish_remove(dir.file_name().as_encoded_bytes(), catalogue.key.as_bytes()).unwrap() => {
                        old = Some(dir.path());
                        1
                    }
                    Some(_) => 2,
                    None => { directories = None; 0 }
                };
                continue;
            }
            19 => store::remove_if_present(old.as_ref().unwrap()).map_err(|e| e.to_string().into()),
            20 => { eprintln!("{}", at_publish_text(20, simulator, &detail, "")); Ok(()) }
            21 => {
                let text = format!("{}/{}", totals[0].hits, totals[0].entries);
                eprintln!("{}", at_publish_text(21, simulator, &text, ""));
                Ok(())
            }
            22 => {
                drop((publication, scratch_cleanup, cleanup, lock));
                return Ok(destination.unwrap());
            }
            30 => return Err(failure.unwrap()),
            31 | 32 => return Err(at_publish_text(action, simulator, &detail, "").into()),
            _ => unreachable!("invalid publication request"),
        };
        failure = request.err();
        if let Some(error) = &failure { detail = error.to_string(); }
        result = u32::from(failure.is_none());
    }
}
