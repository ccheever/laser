mod k {
    include!(concat!(env!("K_ABI"), "/port.rs"));
}
use exact_diag::{ids, Applicability, Fix, Id};
use exact_engine_api::{Acknowledgement, Answered as Asked, Event, Question};
use exact_scene::Snapshot;
use exact_session::{
    api::{Answer as Said, Op},
    client::Client,
};
use exact_session_host::{
    About, Answer, Answered, Applied, CandidateStyle, CapabilityInfo, Diagnostic, Host,
    JournalDisposition, JournalReceipt, Record, Revisions, StagedStyle, StyleAccepted, Through,
    Verdict, Work, ENGINE,
};
use std::fs;
use std::path::{Path, PathBuf};
type Done<T> = Result<T, Box<Diagnostic>>;
type Entry = (Record, Option<Verdict>);
type Saved = (PathBuf, Vec<u8>);
type Pending = Vec<Work<CapabilityInfo>>;
pub struct Interim {
    state: [u64; 5],
    journal: Vec<Entry>,
    about: About,
    client: Client,
    launched: String,
    scene: Snapshot,
    root: PathBuf,
    copy: PathBuf,
    source: Vec<u8>,
    designs: Vec<Saved>,
    original: Option<Saved>,
    manifest: bool,
    id: u64,
}
fn explained(id: Id, message: impl Into<String>) -> Box<Diagnostic> {
    let fix = Fix::command(
        format!("Read the rule for {}", id.name),
        Applicability::None,
        ["exact", "explain", id.name],
    );
    Box::new(Diagnostic::new(id, message).lost("Nothing ran.").fix(fix))
}
fn other() -> Box<Diagnostic> {
    internal("the session answered another kind")
}
fn internal(s: impl Into<String>) -> Box<Diagnostic> {
    explained(ids::CLI_INTERNAL, s)
}
fn refuse(s: impl Into<String>) -> Box<Diagnostic> {
    explained(ids::SESSION_REFUSED, s)
}
fn missing(s: impl Into<String>) -> Box<Diagnostic> {
    explained(ids::SESSION_NO_TARGET, s)
}
fn io(e: std::io::Error) -> String {
    e.to_string()
}
fn collect(root: &Path, dir: &Path, files: &mut Vec<Saved>) -> Result<(), String> {
    for item in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let p = item.map_err(io)?.path();
        match k::se_collect(
            p.is_dir(),
            p.ends_with(".exact"),
            p.extension().is_some_and(|x| x == "forma"),
        )
        .unwrap()
        {
            1 => collect(root, &p, files)?,
            2 => files.push((
                p.strip_prefix(root).unwrap_or(&p).into(),
                fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?,
            )),
            _ => {}
        }
    }
    Ok(())
}
const MANIFEST: &str =
    "captured app.json is missing; restore it or close and reopen the engine host";
impl Interim {
    pub fn launch(app: &Path, dir: &Path) -> Result<Self, String> {
        let copy = dir.join("app");
        exact_session::copy_app(app, &copy)
            .map_err(|e| format!("copy {} to {}: {e}", app.display(), dir.display()))?;
        Self::start(copy, None)
    }
    fn start(copy: PathBuf, parent: Option<&Self>) -> Result<Self, String> {
        let mut source = vec![];
        let mut designs = vec![];
        let mut manifest = false;
        let mut root = copy.parent().unwrap_or(&copy).to_owned();
        let mut id = 0;
        let mut state = [0; 5];
        if let Some(p) = parent {
            source = p.source.clone();
            designs = p.designs.clone();
            manifest = p.manifest;
            root = p.root.clone();
            id = p.id;
        }
        assert!(k::se_about(&mut state, parent.map_or(0, |p| p.state[4])).unwrap());
        let mut dir = PathBuf::new();
        let mut fresh = false;
        let mut carrier = None;
        let mut design = String::new();
        let mut launched = String::new();
        let mut step = 0;
        loop {
            step = k::se_start(parent.is_some(), step, fresh).unwrap();
            match step {
                1 => source = fs::read(copy.join("app.contract")).map_err(io)?,
                2 => collect(&copy, &copy, &mut designs)?,
                3 => manifest = copy.join("app.json").is_file(),
                4 => dir = exact_session::default_dir(&copy).map_err(io)?,
                5 => id = exact_session::session_identity(&dir),
                6 => {
                    fresh = matches!(
                        exact_session::embed(
                            &dir,
                            exact_session::core_engine_for_capture_session(&copy, id, ENGINE)
                        )?,
                        exact_session::Started::New(_)
                    )
                }
                7 => carrier = Some(Client::connect(&dir).map_err(io)?),
                8 => {
                    carrier
                        .as_ref()
                        .unwrap()
                        .call(Op::Url)
                        .map_err(|r| r.message)?;
                }
                9 => launched = carrier.as_ref().unwrap().checkpoint(),
                10 => design = exact_session_host::revision(&copy)?,
                11 => {
                    return Ok(Self {
                        state,
                        journal: vec![],
                        about: About {
                            design,
                            host: ENGINE.into(),
                            platform: None,
                            refuses: vec![],
                        },
                        client: carrier.unwrap(),
                        launched,
                        scene: Snapshot::default(),
                        root,
                        copy,
                        source,
                        designs,
                        original: None,
                        manifest,
                        id,
                    })
                }
                12 => return Err(format!("a session already runs at {}", dir.display())),
                _ => unreachable!(),
            }
        }
    }
    fn missing_manifest(&self) -> bool {
        self.manifest && !self.copy.join("app.json").is_file()
    }
    fn replay_start(&self, dir: &Path) -> Result<Self, String> {
        let copy = dir.join("app");
        let missing = self.missing_manifest();
        let orig = self.original.is_some();
        let changed =
            !missing && orig && exact_session_host::revision(&self.copy)? != self.about.design;
        let mut step = 0;
        loop {
            step = k::se_copy(
                step,
                missing,
                orig,
                changed,
                self.original.as_ref().is_some_and(|x| x.0.is_absolute()),
            )
            .unwrap();
            match step {
                1 => exact_session::copy_app(&self.copy, &copy).map_err(io)?,
                2 => fs::write(copy.join("app.contract"), &self.source).map_err(io)?,
                3 => {
                    let (p, b) = self.original.as_ref().unwrap();
                    fs::write(copy.join(p), b).map_err(io)?
                }
                4 => return Self::start(copy, None),
                5 => return Err(MANIFEST.into()),
                6 => {
                    return Err(
                        "the captured app changed since its last edit; restore it before reopening"
                            .into(),
                    )
                }
                7 => return Err(
                    "the engine's design is outside the captured app; choose a design inside it"
                        .into(),
                ),
                _ => unreachable!(),
            }
        }
    }
    fn at(&self) -> Revisions {
        Revisions {
            applied: self.state[2],
            presented: self.state[3],
        }
    }
    fn call(&self, op: Op) -> Done<Said> {
        self.client.call(op).map_err(|e| {
            explained(
                match k::se_error(e.code as u32).unwrap() {
                    1 => ids::SESSION_NOT_RUNNING,
                    2 => ids::SESSION_REFUSED,
                    _ => ids::CLI_INTERNAL,
                },
                e.message,
            )
        })
    }
    fn node(&self, id: &str) -> Done<Option<u32>> {
        match self.call(Op::Sync(Question::Find { test_id: id.into() }))? {
            Said::Answered(Asked::Node(n)) => Ok(n),
            _ => Err(other()),
        }
    }
    fn present(&mut self) -> Done<()> {
        let mut step = 0;
        let mut revision = None;
        let mut number = 0;
        loop {
            step = k::se_present(&mut self.state, step, number, true).unwrap();
            match step {
                1 => match self.call(Op::TakeRevision)? {
                    Said::Revision(r) => {
                        revision = r.map_err(internal)?;
                        if revision.is_none() {
                            return Ok(());
                        }
                    }
                    _ => return Err(other()),
                },
                2 => {
                    let r = revision.as_ref().unwrap();
                    number = r.header.revision;
                    self.scene.apply(r).map_err(internal)?;
                }
                3 => {
                    let h = revision.take().unwrap().header;
                    self.call(Op::Acknowledge(Acknowledgement::new(
                        h.session,
                        number,
                        h.generation,
                    )))?;
                }
                _ => return Err(other()),
            }
        }
    }
    fn reload(&mut self, source: &[u8]) -> Done<()> {
        let p = self.copy.join("app.contract");
        fs::write(&p, source).map_err(|e| internal(format!("{}: {e}", p.display())))?;
        self.reopen()
    }
    fn reopen(&mut self) -> Done<()> {
        self.call(Op::Reopen(self.launched.clone()))?;
        k::se_present(&mut self.state, 4, 0, true).unwrap();
        self.scene = Snapshot::default();
        self.about.design = exact_session_host::revision(&self.copy).map_err(internal)?;
        Ok(())
    }
}
impl Host for Interim {
    fn about(&self) -> &About {
        &self.about
    }
    fn send(&mut self, r: Record) -> Answer {
        self.send_journaled(r).answer
    }
    fn replay_copy(&self, dir: &Path) -> Result<Option<Box<dyn Host>>, String> {
        Ok(Some(Box::new(self.replay_start(dir)?)))
    }
    fn send_journaled(&mut self, r: Record) -> JournalReceipt {
        let t = tag(&r);
        let before = (t == 13).then(|| self.client.checkpoint());
        let mut d = 0;
        let mut result = self.act(&r, &mut d);
        let v = result.as_ref().ok().and_then(Answered::reply_verdict);
        let moved = before.is_none_or(|b| b != self.client.checkpoint());
        let opened = !matches!(&result, Ok(Answered::Opened(Err(_))));
        let action = k::se_finish(
            &mut self.state,
            t,
            v.map_or(99, |x| x as u32),
            d,
            moved,
            opened,
            result.is_ok(),
        )
        .unwrap();
        if action & 1 != 0 {
            self.journal.push((r, v))
        }
        if action & 2 != 0 {
            self.journal.clear();
            self.original = None
        }
        if action & 4 != 0 {
            result = self.present().and(result)
        }
        if action == 8 {
            result = Err(other())
        }
        let disposition = match k::se_disposition(t, d, result.is_err()).unwrap() {
            0 => JournalDisposition::Keep,
            1 => JournalDisposition::Omit,
            _ => JournalDisposition::SecureType,
        };
        JournalReceipt {
            answer: Answer {
                at: self.at(),
                result,
            },
            disposition,
        }
    }
}
impl CandidateStyle for Interim {
    fn replay_candidate(&self, dir: &Path) -> Result<Box<dyn CandidateStyle>, String> {
        Ok(Box::new(self.replay_start(dir)?))
    }
}
#[cfg(test)]
mod reader_sequences_tests;
#[cfg(test)]
mod reply_tests;
