// Host bindings for Exact3 types, channels and thread effects.
use exact_engine_api::{CallFailure, CallFailureKind, Reply};
use exact_engine_carrier::{Answered, Asked, Heard};
use exact_js_api::EngineConfig;
use exact_js_ibex::IbexAppCarrier;
use exact_js_ibex_compile::{compile_bundle, BundleInput};
use exact_js_ts_build::{build_with_output, BuildMode, BuildRequest, Tools};
use exact_plan::Plan;
use exact_session::{AppCarriers, Hosts, Started};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc, Mutex,
};
use std::thread::{self, JoinHandle};
use std::time::Duration;
#[allow(unused_imports, dead_code)]
mod k {
    include!(concat!(env!("JC_WORK"), "/jc.rs"));
}
use k::*;
mod account;
mod deadline;
mod execution;
pub use account::{AccountJsCarrier, Scope};
use deadline::Deadline;
use execution::{BuildFailure, Compiled, Execution};
type Shared = Arc<Mutex<Option<Compiled>>>;

fn message(code: u32, name: &str, detail: &str, d: Duration) -> String {
    let mut dst = vec![0; name.len() + detail.len() + 192];
    let n = jc_message(
        code,
        name.as_bytes(),
        detail.as_bytes(),
        d.as_secs(),
        d.subsec_nanos(),
        &mut dst,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
fn literal(code: u32) -> String {
    message(code, "", "", Duration::ZERO)
}
fn fail(kind: CallFailureKind, message: String) -> Reply {
    Reply::Called(Err(CallFailure { kind, message }))
}

#[derive(Clone)]
pub struct Options {
    pub mode: BuildMode,
    pub config: EngineConfig,
    pub bundle_timeout: Duration,
    pub counts: Counts,
}
impl Default for Options {
    fn default() -> Self {
        let field = |i| jc_default(i).unwrap();
        Self {
            mode: match field(0) {
                0 => BuildMode::Development {
                    skip_typecheck: false,
                },
                1 => BuildMode::Development {
                    skip_typecheck: true,
                },
                _ => BuildMode::Release,
            },
            config: EngineConfig {
                memory_limit_bytes: field(2) as usize,
                runaway_timeout_ms: field(3),
                max_stack_bytes: field(4) as usize,
                disable_eval: field(5) != 0,
                freeze_intrinsics: field(6) != 0,
                agent_seed: None,
            },
            bundle_timeout: Duration::from_secs(field(1)),
            counts: Counts::default(),
        }
    }
}
impl Options {
    fn mode(&self) -> u32 {
        match self.mode {
            BuildMode::Development { skip_typecheck } => skip_typecheck.into(),
            BuildMode::Release => 2,
        }
    }
    fn admit(&self) -> Result<(), String> {
        let t = self.bundle_timeout;
        match jc_admit(
            self.mode(),
            self.config.runaway_timeout_ms,
            t.as_secs(),
            t.subsec_nanos(),
            self.config.freeze_intrinsics,
            self.config.disable_eval,
        )
        .unwrap()
        {
            0 => Ok(()),
            code => Err(literal(code)),
        }
    }
}
#[derive(Clone, Default)]
pub struct Counts {
    #[cfg(debug_assertions)]
    work: Arc<Mutex<[u64; 8]>>,
}
#[cfg(debug_assertions)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub threads: usize,
    pub joined: usize,
    pub bundles: usize,
    pub runtimes: usize,
    pub dropped: usize,
    pub asked: usize,
    pub invoked: usize,
    pub answered: usize,
}
impl Counts {
    #[cfg(debug_assertions)]
    pub fn read(&self) -> Work {
        let [threads, joined, bundles, runtimes, dropped, asked, invoked, answered] =
            self.work.lock().unwrap().map(|v| v as usize);
        Work {
            threads,
            joined,
            bundles,
            runtimes,
            dropped,
            asked,
            invoked,
            answered,
        }
    }
    #[cfg(debug_assertions)]
    fn add(&self, event: u32, n: u64) {
        assert!(jc_count(&mut *self.work.lock().unwrap(), event, n).unwrap())
    }
    #[cfg(not(debug_assertions))]
    fn add(&self, _: u32, _: u64) {}
}
pub fn start_app(
    dir: &Path,
    app: &Path,
    hosts: Hosts,
    options: Options,
) -> Result<Started, String> {
    launch(dir, app, hosts, options, 0)
}
pub fn start_collection_app(
    dir: &Path,
    app: &Path,
    hosts: Hosts,
    options: Options,
) -> Result<Started, String> {
    launch(dir, app, hosts, options, 2)
}
fn launch(
    dir: &Path,
    app: &Path,
    hosts: Hosts,
    options: Options,
    entry: u32,
) -> Result<Started, String> {
    let mut c = app_carriers(options);
    if jc_launch(entry).unwrap() {
        c = c.with_collection_module()
    }
    exact_session::start_app_verifying(dir, app, hosts, c, None)
}
pub fn start_module_app(
    dir: &Path,
    app: &Path,
    hosts: Hosts,
    options: Options,
) -> Result<Started, String> {
    assert!(!jc_launch(1).unwrap());
    exact_session::start_app_verifying(dir, app, hosts, app_carriers(options), None)
}
pub fn app_carriers(options: Options) -> AppCarriers {
    AppCarriers::with_module(exact_session::built_carrier(), move |app, plan, hear| {
        let lost = hear.clone();
        let mut c = Carrier::start(app, plan, options, hear.clone(), move |why| {
            lost(Heard::Ended(why))
        })?;
        Ok(move |asked| {
            if let Err(why) = c.ask(asked) {
                hear(Heard::Ended(why))
            }
        })
    })
}

pub struct Carrier {
    send: Option<mpsc::Sender<Asked>>,
    closing: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    counts: Counts,
}
impl Carrier {
    pub fn start(
        app: &Path,
        plan: Vec<u8>,
        options: Options,
        hear: Arc<dyn Fn(Heard) + Send + Sync>,
        lost: impl FnOnce(String) + Send + 'static,
    ) -> Result<Self, String> {
        Self::spawn(app, plan, options, Shared::default(), hear, lost)
    }
    fn spawn(
        app: &Path,
        plan: Vec<u8>,
        options: Options,
        compiled: Shared,
        hear: Arc<dyn Fn(Heard) + Send + Sync>,
        lost: impl FnOnce(String) + Send + 'static,
    ) -> Result<Self, String> {
        options.admit()?;
        let app = app.to_owned();
        let (send, receive) = mpsc::channel::<Asked>();
        let closing = Arc::new(AtomicBool::new(false));
        let stop = closing.clone();
        let counts = options.counts.clone();
        let worker = thread::Builder::new()
            .name(literal(9))
            .spawn(move || {
                let mut execution: Option<Result<Execution, BuildFailure>> = None;
                let mut call = None;
                let mut reply = None;
                let mut op = jc_worker(0, true, false, false).unwrap();
                loop {
                    let ok = match op {
                        0 => break,
                        1 => {
                            call = receive.recv().ok();
                            call.is_some()
                        }
                        2 | 4 => !stop.load(Ordering::Acquire),
                        8 => {
                            lost(message(
                                11,
                                &call.as_ref().unwrap().source,
                                "",
                                Duration::ZERO,
                            ));
                            break;
                        }
                        _ => catch_unwind(AssertUnwindSafe(|| {
                            let asked = call.as_ref().unwrap();
                            match op {
                                3 => {
                                    execution =
                                        Some(Execution::prepare(&app, &plan, &options, &compiled))
                                }
                                5 => {
                                    reply = Some(
                                        execution
                                            .as_mut()
                                            .unwrap()
                                            .as_mut()
                                            .ok()
                                            .unwrap()
                                            .run(asked, &options),
                                    )
                                }
                                6 => {
                                    reply = Some(
                                        execution
                                            .as_ref()
                                            .unwrap()
                                            .as_ref()
                                            .err()
                                            .unwrap()
                                            .reply(&asked.source),
                                    )
                                }
                                7 => {
                                    options.counts.add(7, 1);
                                    hear(Heard::Answered(Answered {
                                        key: asked.key,
                                        reply: reply.take().unwrap(),
                                    }))
                                }
                                _ => unreachable!(),
                            }
                        }))
                        .is_ok(),
                    };
                    op = jc_worker(
                        op,
                        ok,
                        execution.is_some(),
                        matches!(execution, Some(Err(_))),
                    )
                    .unwrap();
                }
            })
            .map_err(|e| message(12, "", &e.to_string(), Duration::ZERO))?;
        counts.add(0, 1);
        Ok(Self {
            send: Some(send),
            closing,
            worker: Some(worker),
            counts,
        })
    }
    pub fn ask(&mut self, asked: Asked) -> Result<(), String> {
        let mut op = jc_post(0, self.send.is_some()).unwrap();
        if op == 1 {
            op = jc_post(op, self.send.as_ref().unwrap().send(asked).is_ok()).unwrap();
        }
        match op {
            2 => {
                self.counts.add(5, 1);
                Ok(())
            }
            code => Err(literal(code)),
        }
    }
    fn close(&mut self) -> Option<JoinHandle<()>> {
        self.closing.store(true, Ordering::Release);
        drop(self.send.take());
        self.worker.take()
    }
}
impl Drop for Carrier {
    fn drop(&mut self) {
        let worker = self.close();
        let current = worker
            .as_ref()
            .is_some_and(|t| t.thread().id() == thread::current().id());
        if jc_join(worker.is_some(), current).unwrap() {
            let _ = worker.unwrap().join();
            self.counts.add(1, 1)
        }
    }
}
#[cfg(test)]
mod tests {
    include!(concat!(
        env!("RUST_TREE"),
        "/engine/js-carrier/src/tests.rs"
    ));
}
