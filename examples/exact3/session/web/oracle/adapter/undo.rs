use super::*;
include!("restore.rs");
use exact_session_host::{BuildInput, CheckedStyle, SourceSplice};
use serde_json::Value;

fn reason(op: u32, file: &str) -> String {
    let mut bytes = vec![0; file.len() + 128];
    let n = k::sw_undo_reason(op, file.as_bytes(), &mut bytes).unwrap();
    assert!(n >= 0);
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
}

fn apply(splice: &SourceSplice, before: &str) -> Result<(String, [u32; 2]), String> {
    let mut range = [0; 2];
    let mut bytes = vec![0; before.len() + splice.written.len()];
    let n = k::sw_splice(
        before.as_bytes(),
        splice.was.as_bytes(),
        splice.written.as_bytes(),
        splice.after_sha256.as_bytes(),
        splice.start as u64,
        &mut bytes,
        &mut range,
    )
    .unwrap();
    if n < 0 {
        return Err(reason(9, &splice.file));
    }
    bytes.truncate(n as usize);
    Ok((String::from_utf8(bytes).unwrap(), range))
}

fn overlays(
    items: Vec<(PathBuf, String)>,
    target: Option<&Path>,
    after: &str,
) -> Vec<(PathBuf, String)> {
    let matches: Vec<u8> = items
        .iter()
        .map(|(p, _)| u8::from(Some(p.as_path()) == target))
        .collect();
    let mut rows = vec![0; items.len() * 2];
    let n = k::sw_overlays(target.is_none(), &matches, &mut rows).unwrap();
    assert_ne!(n, -1, "the publication holds the edited source");
    assert!(n >= 0);
    rows[..n as usize * 2]
        .chunks_exact(2)
        .map(|r| {
            let path = items[r[0] as usize - 1].0.clone();
            let text = match r[1] {
                0 => after.to_owned(),
                id => items[id as usize - 1].1.clone(),
            };
            (path, text)
        })
        .collect()
}

impl Web {
    pub(super) fn prepare_replacement(
        &self,
        candidate: exact_static_web::Design,
        file: String,
        text: &str,
    ) -> Result<(Prepared, String, Value), String> {
        let mut pending = Some(candidate);
        let mut slot = None;
        let mut built = None;
        let mut sources = None;
        let mut op = 0;
        loop {
            op = k::sw_replacement(op, built.as_ref().is_none_or(Result::is_ok)).unwrap();
            match op {
                1 => slot = Some(self.spare_publication()),
                2 => {
                    built =
                        Some(self.publish_replacement(
                            pending.take().unwrap(),
                            &slot.as_ref().unwrap().1,
                        ))
                }
                3 => {
                    let mut shadow = self.sources.clone();
                    shadow.accept(&file, text);
                    sources = Some(shadow);
                }
                4 => {
                    let (name, publication) = slot.unwrap();
                    let (next, key) = built.unwrap()?;
                    let rev = sources.as_ref().unwrap().revision();
                    let mut buf = vec![0; 6 * (name.len() + rev.len()) + 64];
                    let n = k::sw_reopen(name.as_bytes(), rev.as_bytes(), &mut buf).unwrap();
                    let table = serde_json::from_slice(&buf[..n as usize]).unwrap();
                    return Ok((
                        Prepared::Reopen {
                            next: Box::new(next),
                            file,
                            text: text.into(),
                            publication,
                        },
                        key,
                        table,
                    ));
                }
                5 => return Err(built.unwrap().err().unwrap()),
                _ => unreachable!(),
            }
        }
    }
    pub(super) fn prepare_inverse_design(
        &self,
        record: &Record,
        splice: &SourceSplice,
    ) -> Result<(Prepared, String, Option<BuildInput>, Value), String> {
        let (name, ranged) = match record {
            Record::SetToken { name, range, .. } => (Some(name), range.is_some()),
            _ => (None, false),
        };
        let plain = k::sw_restorable(name.is_some(), ranged).unwrap();
        let mut selected = None;
        let mut after = String::new();
        let mut file = String::new();
        let mut input = None;
        let mut restored = None;
        let mut token = None;
        let mut error = None;
        let mut op = 0;
        let mut ok = true;
        loop {
            op = k::sw_design(op, self.session.replay != 0, plain, ok).unwrap();
            ok = match op {
                1 => {
                    selected = self.design.selected_design();
                    selected.is_some()
                }
                2 => self.design.app().join(&splice.file) == selected.unwrap().0,
                3 => {
                    exact_session::authored::design_path(self.design.app()).as_deref()
                        == Some(selected.unwrap().0)
                }
                4 => match apply(splice, selected.unwrap().1) {
                    Ok((text, _)) => {
                        after = text;
                        true
                    }
                    Err(e) => {
                        error = Some(e);
                        false
                    }
                },
                5 => match self.design_file() {
                    Ok(f) => {
                        file = f.into();
                        true
                    }
                    Err(e) => {
                        error = Some(e);
                        false
                    }
                },
                6 => {
                    input = build::changed(&splice.file, selected.unwrap().1, &after);
                    true
                }
                7 => {
                    restored = restore(&after, name.unwrap());
                    restored.is_some()
                }
                8 => {
                    token = self
                        .design
                        .prepare_token_edit(name.unwrap(), restored.as_ref().unwrap())
                        .ok();
                    token.is_some()
                }
                9 => {
                    k::sw_source(
                        token.as_ref().unwrap().design().as_bytes(),
                        after.as_bytes(),
                        &[],
                    )
                    .unwrap()
                        == 1
                }
                10 => !token.as_ref().unwrap().requires_reopen(),
                11 => {
                    let mut checked = token.unwrap();
                    let key = build::key(&checked.table["inputs_sha256"])?;
                    let table = std::mem::take(&mut checked.table);
                    return Ok((Prepared::Design { file, checked }, key, input, table));
                }
                12 => {
                    let candidate = exact_static_web::Design::read_session(
                        self.design.app().to_owned(),
                        self.design.source().to_owned(),
                        Some(selected.unwrap().0.to_owned()),
                        after.clone(),
                        overlays(self.design.source_overlays(), None, &after)
                            .into_iter()
                            .collect(),
                    );
                    let (prepared, key, table) =
                        self.prepare_replacement(candidate, file, &after)?;
                    return Ok((prepared, key, input, table));
                }
                13 => return Err(error.unwrap()),
                14..=16 => return Err(reason(op, &splice.file)),
                _ => unreachable!(),
            }
        }
    }
    pub(super) fn inverse(&mut self, record: Record, splice: &SourceSplice) -> Answer {
        let refuse = |host: &Self, e| host.refused_for(exact_diag::ids::SESSION_REFUSED, e, "undo");
        let mut before = None;
        let mut applied = None;
        let mut overlays = None;
        let mut compiled = None;
        let mut failure = None;
        let mut ok = true;
        let mut op = 0;
        let hold = k::sw_hold(self.session.replay != 0).unwrap();
        let app = self.design.app();
        let path = app.join(&splice.file);
        loop {
            op = k::sw_inverse(
                op,
                self.session.replay != 0,
                matches!(record, Record::SetToken { .. }),
                ok,
            )
            .unwrap();
            ok = match op {
                1 => {
                    failure = self.design.check_imports().err();
                    failure.is_none()
                }
                2 => return self.answer_edit(record, Candidate::InverseDesign(splice), hold),
                3 => {
                    before = self.design.source_at(&path).map(str::to_owned);
                    before.is_some()
                }
                4 => match apply(splice, before.as_ref().unwrap()) {
                    Err(e) => {
                        failure = Some(e);
                        false
                    }
                    Ok(value) => {
                        applied = Some(value);
                        true
                    }
                },
                5 => {
                    overlays = Some(self::overlays(
                        self.design.source_overlays(),
                        Some(&path),
                        &applied.as_ref().unwrap().0,
                    ));
                    true
                }
                6 => {
                    compiled = Some(exact_session::edit::mapped_source_with_design(
                        &app.join("app.contract"),
                        path.clone(),
                        overlays.take().unwrap(),
                        self.design.selected_design(),
                    ));
                    compiled.as_ref().unwrap().is_ok()
                }
                7 => {
                    let (after, range) = applied.unwrap();
                    let plan = compiled.unwrap().ok().unwrap();
                    let checked = CheckedStyle {
                        before: before.as_ref().unwrap(),
                        after: &after,
                        compiled: &plan,
                        range,
                        selected: false,
                        claim: &|| true,
                    };
                    return self.answer_edit(record, Candidate::Source(checked), hold);
                }
                8 => {
                    return refuse(
                        self,
                        exact_session::edit::compile_refusal(
                            compiled.unwrap().err().unwrap(),
                            app,
                            None,
                        )
                        .message()
                        .into(),
                    )
                }
                9 => return refuse(self, failure.unwrap()),
                10 => return refuse(self, reason(op, &splice.file)),
                _ => unreachable!(),
            }
        }
    }
}
