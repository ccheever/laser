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
    impl Platform for TextMetrics {
        fn measure(&self, text: &str, size: f32, _: f32) -> Metrics {
            Metrics {
                width: crate::ffi::ee_measure(text.as_bytes(), size).unwrap(),
                height: size,
                baseline: size,
            }
        }
    }
    impl StyledPlatform for TextMetrics {
        fn measure(&self, r: &Measurement<'_>) -> Metrics {
            let text: String = r.runs.iter().map(|run| run.text.as_ref()).collect();
            Platform::measure(self, &text, r.runs[0].style.font_size, f32::INFINITY)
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
        if crate::ee_harness(!file.components.is_empty(), true).unwrap() == 1 {
            return Err("Fixture needs a root".into());
        }
        let root = file.components.first_mut().unwrap();

        let names: Vec<u8> = root
            .actions
            .iter()
            .flat_map(|a| a.name.bytes().chain([0]))
            .collect();
        let mut dst = vec![0; 4096];
        let generated = loop {
            let n = crate::ffi::ee_controls(app as u32, &names, &mut dst).unwrap() as usize;
            assert_ne!(n, 0);
            if n <= dst.len() {
                break std::str::from_utf8(&dst[..n]).unwrap();
            }
            dst.resize(n, 0);
        };
        let parsed = parse(generated).map_err(|error| format!("{error:?}"))?;
        let mut probe = parsed.components.into_iter().next().expect("controls root");
        root.actions.append(&mut probe.actions);
        let element = matches!(root.view.as_slice(), [Node::Element { .. }]);
        if crate::ee_harness(true, element).unwrap() == 2 {
            return Err("Mount the fixture controls in the counterpart's single root".into());
        };
        let [Node::Element { children, .. }] = root.view.as_mut_slice() else {
            unreachable!()
        };
        children.append(&mut probe.view);

        let plan = crate::prepared::compile_plan(app, Some(&file))?;
        Ok(Self {
            app,
            host: prepared.host(),
            plan: plan.encode(),
            foreign: Prepared::compile(Fixture::RetiredReply)?.plan().encode(),
        })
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
