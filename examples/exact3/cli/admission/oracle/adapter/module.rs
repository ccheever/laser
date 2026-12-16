use crate::{bridge::library as k, parse::Reader};
use exact_module_schema::Target;
use std::io::{self, Read};

fn refused(mut r: Reader<'_>) -> Outcome {
    let message = r.text();
    let lost = r.text();
    let expected = r.text();
    let title = r.text();
    let argv = [r.text(), r.text(), r.text()];
    assert!(r.0.is_empty());
    Outcome::refused(vec![
        Diagnostic::new(ids::CLI_ARGUMENT_MALFORMED, message)
            .lost(lost)
            .expected(expected)
            .fix(Fix::command(title, Applicability::None, argv)),
    ])
}

fn failure(inspect: bool, kind: u32, subject: &str, reason: &str) -> Outcome {
    let mut tmp = vec![0; 128 + subject.len() + reason.len()];
    let mut dst = vec![0; 512 + tmp.len()];
    let n = k::xcli_module_failure(
        inspect,
        kind,
        subject.as_bytes(),
        reason.as_bytes(),
        &mut tmp,
        &mut dst,
    )
    .unwrap();
    let mut r = Reader(&dst[..usize::try_from(n).unwrap()]);
    assert_eq!(r.num(), 0);
    refused(r)
}

pub fn run(request: &Request) -> Outcome {
    let app = request.string("app");
    let name = request.string("name").unwrap_or_default();
    let target = request.target.as_deref().unwrap_or_default();
    let size = 768 + 12 * name.len() + app.unwrap_or_default().len();
    let mut tmp = vec![0; size];
    let mut scratch = vec![0; size];
    let mut dst = vec![0; size];
    let n = k::xcli_module(
        target.as_bytes(),
        name.as_bytes(),
        app.unwrap_or_default().as_bytes(),
        app.is_some(),
        request.string("receipt").is_some(),
        &mut tmp,
        &mut scratch,
        &mut dst,
    )
    .unwrap();
    let mut r = Reader(&dst[..usize::try_from(n).unwrap()]);
    let mode = r.num();
    if mode == 0 {
        return refused(r);
    }
    if mode == 1 {
        let package = r.text();
        let slug = r.text();
        return create(&request.cwd.join(r.text()), &package, &slug);
    }
    let target = match mode {
        2 => Target::Ios,
        3 => Target::Macos,
        4 => Target::Android,
        5 => Target::Web,
        _ => unreachable!(),
    };
    inspect(&request.cwd.join(r.text()), name, request, target)
        .unwrap_or_else(|e| failure(true, 0, "", &e))
}

fn syntax_error(raw: &[u8], operation: u32) -> (u32, String) {
    let mut at = [0];
    let mut dst = [0; 160];
    let n = k::xcli_module_syntax(raw, &mut at, &mut dst).unwrap();
    let mut b = Loan::new();
    let subject = b.string("app.json");
    let (detail, location) = if n > 0 {
        let msg = b.string(std::str::from_utf8(&dst[..n as usize]).unwrap());
        (msg, b.words(&[subject, msg, at[0], at[0]]))
    } else {
        // A manifest backend refusal without a shared syntax tag has no
        // source span. It must still stop publication and release the lock.
        (b.string("Invalid app.json"), 0)
    };
    let row = k::XcliManifestError {
        message: detail,
        location,
        operation,
    };
    let reply = k::xcli_manifest_error(row, &b.0, raw.len().try_into().unwrap()).unwrap();
    (reply, b.text(detail.into()))
}

fn manifest(original: &[u8], package: &str) -> Result<Vec<u8>, (u32, String)> {
    let mut size = 128 + original.len() + package.len();
    loop {
        let mut tape = vec![0; size];
        let mut normalized = vec![0; size];
        let mut stage = vec![0; size];
        let mut dst = vec![0; size];
        match k::xcli_module_manifest(
            original,
            package.as_bytes(),
            &mut tape,
            &mut normalized,
            &mut stage,
            &mut dst,
        )
        .unwrap()
        {
            -1 => size *= 2,
            0 => return Err(syntax_error(original, 2)),
            n => {
                let mut r = Reader(&dst[..usize::try_from(n).unwrap()]);
                return match r.num() {
                    1 => Ok(r.0.to_vec()),
                    2 => Err((1, std::str::from_utf8(r.0).unwrap().to_string())),
                    _ => unreachable!(),
                };
            }
        }
    }
}

fn create(app: &Path, package: &str, slug: &str) -> Outcome {
    let mut tmp = vec![0; 64 + slug.len()];
    let mut pkg = vec![0; tmp.len()];
    let mut bytes = vec![0; 2048 + 12 * slug.len()];
    let n = k::xcli_module_files(slug.as_bytes(), &mut tmp, &mut pkg, &mut bytes).unwrap();
    bytes.truncate(usize::try_from(n).unwrap());
    let mut r = Reader(&bytes);
    let files = (0..r.num())
        .map(|_| (r.text(), r.text()))
        .collect::<Vec<_>>();
    let mut lengths = vec![0];
    lengths.extend(files.iter().map(|(_, s)| s.len() as u64));
    let path = app.join("app.json");
    let modules = app.join("modules");
    let dir = modules.join(slug);
    let mut original = Vec::new();
    let mut observed = Vec::new();
    let mut next = Vec::new();
    let (mut info, mut lock, mut temp, mut file) = (None, None, None, None);
    let (mut reply, mut count) = (0, 0);
    let mut st = [0; 8];
    let mut reason = String::new();
    let mut buf = [0; 128];
    loop {
        let op = k::xcli_admission_step(
            &original, &observed, &lengths, reply, count, &mut st, &mut buf,
        )
        .unwrap();
        count = 0;
        reply = 0;
        let i = st[1] as usize;
        let at = st[2] as usize;
        let remaining = st[3] as usize;
        let result = match op {
            0 => {
                if st[5] != 0 {
                    let detail = if st[5] == 1 {
                        &reason
                    } else {
                        std::str::from_utf8(&buf[..remaining]).unwrap()
                    };
                    return failure(false, st[6] as u32, slug, detail);
                }
                let mut dst = vec![0; 1024 + 18 * slug.len()];
                let n = k::xcli_module_created(slug.as_bytes(), &bytes, &mut dst).unwrap();
                let mut r = Reader(&dst[..usize::try_from(n).unwrap()]);
                assert_eq!(r.num(), 1);
                let value = serde_json::from_str(&r.text()).unwrap();
                return Outcome::new(value, r.text());
            }
            1 => path.symlink_metadata().map(|m| {
                if !m.is_file() {
                    reply = 2
                }
                info = Some(m.permissions());
            }),
            2 => fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&path)
                .map(|f| lock = Some(f)),
            3 => lock.as_ref().unwrap().lock(),
            4 => lock
                .as_mut()
                .unwrap()
                .read_to_end(&mut original)
                .map(|_| ()),
            5 => {
                match manifest(&original, package) {
                    Ok(data) => {
                        lengths[0] = data.len() as u64;
                        next = data;
                    }
                    Err((tag, error)) => {
                        reply = tag;
                        reason = error;
                    }
                }
                Ok(())
            }
            6 => modules.try_exists().map(|exists| {
                if !exists {
                    reply = 2
                }
            }),
            7 => fs::create_dir(&modules),
            8 => modules.symlink_metadata().map(|m| {
                if !m.is_dir() {
                    reply = 2
                }
            }),
            9 => tempfile::NamedTempFile::new_in(app).map(|f| temp = Some(f)),
            10 => temp
                .as_ref()
                .unwrap()
                .as_file()
                .set_permissions(info.take().unwrap()),
            11 => temp
                .as_mut()
                .unwrap()
                .write(&next[at..at + remaining])
                .map(|n| count = n as u64),
            12 => fs::create_dir(&dir),
            13 => fs::create_dir_all(dir.join(&files[i].0).parent().unwrap()),
            14 => fs::File::create_new(dir.join(&files[i].0)).map(|f| file = Some(f)),
            15 => file
                .as_mut()
                .unwrap()
                .write(&files[i].1.as_bytes()[at..at + remaining])
                .map(|n| count = n as u64),
            16 => Ok(drop(file.take())),
            17 => fs::read(&path).map(|b| observed = b),
            18 => match temp.take().unwrap().persist(&path) {
                Ok(f) => Ok(drop(f)),
                Err(e) => {
                    temp = Some(e.file);
                    Err(e.error)
                }
            },
            19 => fs::remove_dir_all(&dir),
            20 => Ok(drop(temp.take())),
            21 => Ok(drop(lock.take())),
            _ => unreachable!(),
        };
        if let Err(e) = result {
            reply = if matches!(op, 11 | 15) && e.kind() == io::ErrorKind::Interrupted {
                3
            } else {
                1
            };
            if st[4] == 0 {
                reason = e.to_string()
            }
        }
    }
}

fn word(row: &mut Vec<u8>, size: usize) {
    row.extend(u32::try_from(size).unwrap().to_le_bytes());
}
fn field(row: &mut Vec<u8>, value: &str) {
    word(row, value.len());
    row.extend_from_slice(value.as_bytes());
}
fn inspect(app: &Path, name: &str, request: &Request, target: Target) -> Result<Outcome, String> {
    let plan = contract::compile_path(&app.join("app.contract")).map_err(|e| e.message)?;
    let release = exact_module_schema::local::inspect(app, &plan, target)?;
    let raw = fs::read(app.join("app.json")).map_err(|e| e.to_string())?;
    let compact = serde_json::to_vec(&release).map_err(|e| e.to_string())?;
    let mut loan = Vec::new();
    field(&mut loan, &release.surface.artifact_id);
    word(&mut loan, release.surface.entries.len());
    for entry in &release.surface.entries {
        field(&mut loan, &entry.package_id);
        field(&mut loan, &entry.symbol_kind);
        field(&mut loan, &entry.symbol_name);
        word(&mut loan, entry.view_commands.len());
        for command in &entry.view_commands {
            field(&mut loan, command)
        }
    }
    word(&mut loan, release.protocol_routes.len());
    for (scheme, route) in &release.protocol_routes {
        field(&mut loan, scheme);
        field(&mut loan, route);
    }
    word(&mut loan, release.grants.len());
    for grant in &release.grants {
        field(&mut loan, &json!(grant).to_string());
    }
    let receipt = request.string("receipt");
    let output = receipt.unwrap_or_default();
    let path = request.cwd.join(output);
    let mut size = 1024 + raw.len() + compact.len() + loan.len() + output.len();
    let mut dst = Vec::new();
    loop {
        dst.resize(size, 0);
        let mut tape = vec![0; raw.len()];
        let mut canon = vec![0; size];
        let mut tmp = vec![0; size];
        match k::xcli_module_inspect(
            &raw,
            &compact,
            &loan,
            name.as_bytes(),
            output.as_bytes(),
            receipt.is_some(),
            path.parent().is_some(),
            &mut tape,
            &mut canon,
            &mut tmp,
            &mut dst,
        )
        .unwrap()
        {
            -1 => size *= 2,
            0 => {
                let (reply, detail) = syntax_error(&raw, 1);
                assert_eq!(reply, 1);
                return Err(detail);
            }
            n => {
                dst.truncate(usize::try_from(n).unwrap());
                break;
            }
        }
    }
    let mut r = Reader(&dst);
    let mode = r.num();
    if mode == 0 {
        return Ok(refused(r));
    }
    let value: Value = serde_json::from_str(&r.text()).unwrap();
    let text = r.text();
    let mut b = Loan::new();
    let links: Vec<_> = value["link"]
        .as_array()
        .unwrap()
        .iter()
        .map(|link| b.string(link.as_str().unwrap()))
        .collect();
    let row = k::XcliInspectionReceipt {
        target: b.string(name),
        release: 1,
        linked: b.list(&links),
        output: receipt.map_or(0, |s| b.string(s)),
    };
    let action = k::xcli_inspection_receipt(row, &b.0).unwrap();
    assert_eq!(action as usize, mode);
    if action == 2 {
        let (mut reply, mut count) = (0, 0);
        let mut st = [0; 3];
        let mut file = None;
        let mut why = String::new();
        loop {
            let op = k::xcli_module_receipt(r.0.len() as u64, reply, count, &mut st).unwrap();
            reply = 0;
            count = 0;
            let result = match op {
                0 => match st[2] {
                    0 => break,
                    1 | 2 => return Err(why),
                    3 => return Ok(failure(true, 3, output, &why)),
                    4 => return Err(io::Error::from(io::ErrorKind::WriteZero).to_string()),
                    _ => unreachable!(),
                },
                1 => {
                    tempfile::NamedTempFile::new_in(path.parent().unwrap()).map(|f| file = Some(f))
                }
                2 => file
                    .as_mut()
                    .unwrap()
                    .write(&r.0[st[1] as usize..])
                    .map(|n| count = n as u64),
                3 => match file.take().unwrap().persist_noclobber(&path) {
                    Ok(f) => Ok(drop(f)),
                    Err(e) => {
                        file = Some(e.file);
                        Err(e.error)
                    }
                },
                4 => Ok(drop(file.take())),
                _ => unreachable!(),
            };
            if let Err(e) = result {
                reply = if op == 2 && e.kind() == io::ErrorKind::Interrupted {
                    2
                } else {
                    1
                };
                why = e.to_string()
            }
        }
    }
    Ok(Outcome::new(value, text))
}
