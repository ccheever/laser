use crate::{Boundary, HostPolicy, Prepared, Subject};
use contract_syntax::{File, Node, parse};
use exact_core_engine::{CoreEngine, HostInputs, Lifecycle};
use exact_engine_api::{
    DEFAULT_VIEWPORT, Measurement, Metrics, Platform, SessionLifecycle, StyledPlatform,
};
use exact_model::{PressMode, fixtures::Fixture};
use exact_plan::Plan;

type ClockOnly = CoreEngine;
pub type Shipping = Lifecycle<ClockOnly>;

pub fn open(plan: &[u8], session: u64) -> Shipping {
    Lifecycle::select(open_clock(plan, session))
}

fn open_clock(plan: &[u8], session: u64) -> CoreEngine {
    struct TextMetrics;
    fn measure<'a>(runs: impl Iterator<Item = (&'a str, f32)>) -> Metrics {
        let mut m = crate::ffi::EeMetrics::default();
        for (text, size) in runs {
            assert!(crate::ffi::ee_metrics(&mut m, text.as_bytes(), size).unwrap());
        }
        assert_ne!(m.seen, 0);
        Metrics {
            width: m.width,
            height: m.height,
            baseline: m.baseline,
        }
    }
    impl Platform for TextMetrics {
        fn measure(&self, text: &str, size: f32, _: f32) -> Metrics {
            measure(std::iter::once((text, size)))
        }
    }
    impl StyledPlatform for TextMetrics {
        fn measure(&self, r: &Measurement<'_>) -> Metrics {
            measure(
                r.runs
                    .iter()
                    .map(|run| (run.text.as_ref(), run.style.font_size)),
            )
        }
    }
    let decoded = Plan::decode(plan).expect("decode fixture plan");
    CoreEngine::new(
        &decoded,
        session,
        HostInputs {
            viewport: DEFAULT_VIEWPORT,
            platform: Box::new(TextMetrics),
            column: exact_kernel_style::style::metrics::column(),
        },
    )
    .expect("construct fixture")
}

/// One compiled counterpart and its host input controls.
pub struct Harness {
    pub(crate) app: Fixture,
    pub(crate) host: HostPolicy,
    pub(crate) plan: Vec<u8>,
    pub(crate) foreign: Vec<u8>,
}

impl Harness {
    pub fn new(prepared: &Prepared) -> Result<Self, String> {
        let app = Fixture::from_id(prepared.subject_id())?;
        let file = parse(Prepared::source(app)).map_err(|error| format!("{error:?}"))?;
        Self::from_file(prepared, app, file)
    }

    pub(crate) fn from_file(
        prepared: &Prepared,
        app: Fixture,
        mut file: File,
    ) -> Result<Self, String> {
        let mut stage = 0;
        let mut probe = None;
        let (mut plan, mut foreign) = (None, None);
        let mut error = None;
        loop {
            let root = file.components.first_mut();
            let element = root
                .as_ref()
                .is_some_and(|r| matches!(r.view.as_slice(), [Node::Element { .. }]));
            stage = crate::ffi::ee_mount(stage, error.is_some(), root.is_some(), element).unwrap();
            match stage {
                0 => {
                    return Ok(Self {
                        app,
                        host: prepared.host(),
                        plan: plan.unwrap(),
                        foreign: foreign.unwrap(),
                    });
                }
                1 => {
                    let names: Vec<u8> = root
                        .unwrap()
                        .actions
                        .iter()
                        .flat_map(|a| a.name.bytes().chain([0]))
                        .collect();
                    let mut dst = vec![0; 4096];
                    let generated = loop {
                        let n =
                            crate::ffi::ee_controls(app as _, &names, &mut dst).unwrap() as usize;
                        assert_ne!(n, 0);
                        if n <= dst.len() {
                            break std::str::from_utf8(&dst[..n]).unwrap();
                        }
                        dst.resize(n, 0);
                    };
                    match parse(generated) {
                        Ok(parsed) => {
                            probe =
                                Some(parsed.components.into_iter().next().expect("controls root"))
                        }
                        Err(e) => error = Some(format!("{e:?}")),
                    }
                }
                2 => root
                    .unwrap()
                    .actions
                    .append(&mut probe.as_mut().unwrap().actions),
                3 => {
                    let [Node::Element { children, .. }] = root.unwrap().view.as_mut_slice() else {
                        unreachable!()
                    };
                    children.append(&mut probe.as_mut().unwrap().view);
                }
                4 => match crate::prepared::compile_plan(app, Some(&file)) {
                    Ok(p) => plan = Some(p.encode()),
                    Err(e) => error = Some(e),
                },
                5 => match Prepared::compile(Fixture::RetiredReply) {
                    Ok(p) => foreign = Some(p.plan().encode()),
                    Err(e) => error = Some(e),
                },
                128 | 129 => {
                    return Err(mount_reason(stage));
                }
                130 => return Err(error.unwrap()),
                _ => unreachable!(),
            }
        }
    }

    pub fn subject(&self, mode: PressMode) -> Subject<'_> {
        Subject::open(
            self,
            mode,
            open,
            Some(SessionLifecycle::post_session_activity),
        )
    }

    pub fn clock_subject(&self, mode: PressMode) -> Subject<'_, ClockOnly> {
        Subject::open(self, mode, open_clock, None)
    }

    pub fn subject_with<E: Boundary>(
        &self,
        mode: PressMode,
        build: fn(&[u8], u64) -> E,
    ) -> Subject<'_, E> {
        Subject::open(self, mode, build, None)
    }
}

pub(crate) fn mount_reason(stage: u32) -> String {
    let mut buf = [0; 96];
    let n = crate::ffi::ee_mount_reason(stage, &mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
