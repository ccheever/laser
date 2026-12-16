// Included beside the unchanged undo fixtures in an isolated Cargo build.
// Exercise the real writer and journal while controlling the carrier reply.
struct Probe {
    about: About,
    dir: PathBuf,
    holder: Holder,
    case: u32,
    offered: bool,
}

impl Probe {
    fn reply(&self, answer: Answered) -> Answer {
        Answer { at: Revisions::default(), result: Ok(answer) }
    }
}

impl Host for Probe {
    fn about(&self) -> &About { &self.about }

    fn send(&mut self, record: Record) -> Answer {
        self.reply(match record {
            Record::Open(url) => Answered::Opened(Ok(url)),
            Record::Url => Answered::Url("/".into()),
            Record::Requests => Answered::Requests(vec![]),
            Record::SetStyle { .. } => Answered::StyleSet(Applied::Kept),
            Record::Close => Answered::Closed,
            Record::Cancelled => Answered::Cancelled(vec![]),
            other => panic!("unexpected {other:?}"),
        })
    }
}

impl InPlaceStyle for Probe {
    fn edit_holder(&self) -> &Holder { &self.holder }

    fn send_style(&mut self, _: Record, checked: CheckedStyle<'_>) -> Answer {
        assert!((checked.claim)());
        self.reply(Answered::StyleSet(Applied::Kept))
    }

    fn send_token(&mut self, _: Record, checked: CheckedToken<'_>) -> Answer {
        assert!((checked.claim)());
        (checked.stage)(DESIGN, &DESIGN.replace("8px", "24px")).unwrap();
        self.reply(Answered::TokenSet(Applied::Kept))
    }

    fn send_inverse(&mut self, record: Record, _: &SourceSplice) -> Answer {
        if self.case == 4 { save_outside(&self.dir.join("app.contract")); }
        if self.case == 7 {
            return Answer { at: Revisions::default(), result: Err(Box::new(
                Diagnostic::new(ids::SESSION_REFUSED, "carrier refused"))) };
        }
        let token = matches!(record, Record::SetToken { .. });
        if token ^ (self.case == 2 || self.case == 9) {
            self.reply(Answered::TokenSet(if self.case == 10 { Applied::Reopen } else { Applied::Kept }))
        } else {
            self.reply(Answered::StyleSet(Applied::Kept))
        }
    }

    fn ready(&mut self) -> Result<(), String> {
        if self.case == 3 && self.offered { save_outside(&self.dir.join("app.contract")); }
        Ok(())
    }

    fn decide_edit(&mut self, accept: bool) -> Result<Option<Revisions>, String> {
        self.offered = accept;
        self.about.design = exact_session_host::revision(&self.dir)?;
        Ok(None)
    }

    fn position(&mut self, _: bool) -> Result<Reopened, String> {
        Ok(Reopened { at: Revisions::default(), url: "/".into(), work: vec![] })
    }

    fn replay_checkpoint(&mut self, replay: &mut ReplayHost<'_>) -> Result<(), String> { replay(self) }
    fn replay_style_at(&mut self, _: Record, _: &Place) -> Answer { unreachable!() }
}

fn fixture(app: &App, case: u32) -> Running {
    let hosts = Hosts::default().carrier_with_in_place_style("web", Arc::new(move |dir, _| {
        Ok(Box::new(Probe {
            about: About {
                host:"web".into(), design: exact_session_host::revision(dir)?,
                platform:None, refuses:vec![],
            },
            dir:dir.into(), holder:Holder::current("host-probe",dir)?, case, offered:false,
        }))
    }));
    let mut running = Running::new(hosts, &app.path().join("session"), Some(app.path()), None);
    running.record("web",serde_json::to_value(Record::Open("/".into())).unwrap()).unwrap();
    running
}

#[test]
fn measure_host_undo() {
    use serde_json::json;
    let mut rows = Vec::new();
    for case in 0..=12 {
        let app = App::new();
        let mut running = fixture(&app, case);
        let latest = match case {
            8..=10 => token(&mut running),
            11 => String::new(),
            _ => style(&mut running, "16"),
        };
        if case == 5 { save_outside(&app.path().join("app.contract")); }
        if case == 6 {
            running.held.get_mut("web").unwrap().edits[0].source = Some(UndoEdit::Barrier);
        }
        let expect = match case {
            1 => Some("host-0"),
            12 => Some(""),
            _ => Some(latest.as_str()),
        };
        let sent = running.sent;
        let prior = running.held["web"].journal.len();
        let mut inputs = CountedInputs {
            source:UndoInputs, extra:ExtraVisit::None, entries:0, files:0,
        };
        let reply = running.undo_with("web",expect,&mut inputs).unwrap();
        let value = match reply {
            Said::Edited { diff, undid, .. } => json!(["ok",diff,undid]),
            Said::Host(v) => {
                let diagnostic = serde_json::from_value::<Answer>(v).unwrap().result.unwrap_err();
                json!([diagnostic.id,diagnostic.message])
            }
            other => panic!("unexpected {other:?}"),
        };
        let held = &running.held["web"];
        rows.push(json!(["undo",case,latest,expect,inputs.files,inputs.entries,
            held.journal.len()-prior,running.sent-sent,value,app.source(),
            fs::read_to_string(app.path().join("app.forma")).unwrap()]));
    }

    let app = App::new();
    let dir = app.path();
    let path = dir.join("app.forma");
    for (before, after) in [
        (DESIGN, DESIGN.replace("8px","24px")),
        (SOURCE, SOURCE.replace("12","16")),
        (SOURCE, SOURCE.to_owned()), ("αβ","αγ".to_string()), ("é","ĩ".to_string()),
        ("","abc".to_string()), ("x","".to_string()), ("","".to_string()),
        ("abc\r\n\ndef\n","a\n\0\nxxx".into()), ("α😀𐀀","α🁠𐀀".into()),
    ] {
        let saved = SavedSplice::design(dir,&path,before,&after).unwrap().splice;
        let end = saved.start + saved.written.len();
        rows.push(json!(["splice",before,after,saved.start,saved.was,saved.written,
            saved.after_sha256,crate::edit::changed_lines(&after,saved.start..end,&saved.was)]));
    }
    let mut running=fixture(&app, 0);
    emit_links(running.get("web").unwrap());
    emit_heads();
    fs::write(std::env::var("SES_UNDO_OUT").unwrap(),serde_json::to_vec_pretty(&rows).unwrap()).unwrap();
}

// Only the supplementary measured module binds Web to this carrier.
// The separate real Chromium target keeps its imports and all assertions.
impl Probe {
    fn launch_at(dir: &Path, _: &Path) -> Result<Self,String> {
        Ok(Self {
            about: About {
                host:"web".into(), design: exact_session_host::revision(dir)?,
                platform:None, refuses:vec![],
            },
            dir:dir.into(), holder:Holder::current("host-probe",dir)?, case:0, offered:false,
        })
    }
}
