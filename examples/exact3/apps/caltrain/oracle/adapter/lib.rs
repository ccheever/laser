mod k {
    include!(env!("K_ABI"));
}
use exact_core_engine::{CoreEngine, HostInputs};
use exact_core_plan::StyleColumn;
use exact_data_seam::{DataError, DataSource};
use exact_engine_api::{Calls, Engine, StyledPlatform, Verdict, Viewport};
use exact_engine_carrier::Adapter;
use exact_plan::{Plan, Value};
use exact_scene::{Acknowledgement, Metrics};

pub const SOURCE: &str = include_str!(env!("ADAPTER_SOURCE"));
pub struct MonospacePlatform;
impl StyledPlatform for MonospacePlatform {
    fn measure(&self, r: &exact_scene::text::Measurement<'_>) -> Metrics {
        use exact_scene::text::AxisOffer::*;
        let (tag, w) = match r.width {
            Definite(w) => (0, w),
            MinContent => (1, 0.),
            MaxContent => (2, 0.),
        };
        // The wire has u32 lengths. Lend bounded UTF-8 regions even when
        // a single run exceeds that limit. K carries columns across loans.
        const CHUNK: usize = 65536;
        let mut m = [0; 3];
        let size = r.runs.first().map(|x| x.style.font_size.to_bits());
        let bits = size.unwrap_or_default();
        if r.runs.is_empty() || (r.runs.len() == 1 && r.runs[0].text.len() <= CHUNK) {
            let bytes = r.runs.first().map_or(&[][..], |run| run.text.as_bytes());
            assert!(k::cal_measure(bytes, tag, w.to_bits(), bits, size.is_some(), &mut m).unwrap());
        } else {
            let mut counts = [0u64; 3];
            for run in r.runs {
                let mut rest: &str = &run.text;
                loop {
                    let n = rest.floor_char_boundary(CHUNK);
                    let (chunk, tail) = rest.split_at(n);
                    assert!(k::cal_chunk(
                        chunk.as_bytes(),
                        tag,
                        w.to_bits(),
                        bits,
                        true,
                        &mut counts,
                        &mut m
                    )
                    .unwrap());
                    if tail.is_empty() {
                        break;
                    }
                    rest = tail;
                }
            }
        }
        let [x, y, z] = m.map(f32::from_bits);
        let value = Metrics::new(x, y, z);
        #[cfg(differential)]
        assert_eq!(value, reference::MonospacePlatform.measure(r));
        value
    }
}
pub fn host_inputs() -> HostInputs {
    let [width, height, font] = [0, 1, 2].map(|i| k::cal_input(i).unwrap() as f32);
    let column = match k::cal_input(4).unwrap() {
        1 => StyleColumn::Web,
        _ => unreachable!(),
    };
    HostInputs {
        viewport: Viewport {
            width,
            height,
            font,
        },
        column,
        platform: Box::new(MonospacePlatform),
    }
}
fn path(i: u32) -> String {
    let mut b = [0; 12];
    let n = k::cal_source(i, &mut b).unwrap();
    String::from_utf8(b[..n as usize].to_vec()).unwrap()
}
struct Task([u64; 4]);
impl Task {
    fn new(op: u32) -> Self {
        let mut s = Self([0; 4]);
        k::cal_start(op, &mut s.0).unwrap();
        s
    }
    fn request(&self) -> u64 {
        self.0[1]
    }
    fn complete(&mut self, status: u32, n: usize) {
        let next = k::cal_step(status, n.try_into().unwrap(), &mut self.0).unwrap();
        assert_eq!(u64::from(next), self.request());
    }
}
fn compile_request() -> Result<Plan, contract::CompileError> {
    contract::compile_path(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path(0)))
}
pub fn compile() -> Result<Plan, contract::CompileError> {
    let mut t = Task::new(1);
    assert_eq!(t.request(), 1);
    let result = compile_request();
    t.complete(2 * u32::from(result.is_err()), 0);
    assert_eq!(t.request() == 0, result.is_ok());
    result
}
pub fn build() -> Result<Plan, Box<dyn std::error::Error>> {
    let mut task = Task::new(2);
    let (mut plan, mut entries) = (None, None);
    let mut error = None;
    loop {
        let result: Result<(), Box<dyn std::error::Error>> = match task.request() {
            0 => return Ok(plan.unwrap()),
            1 => compile_request()
                .map(|p| plan = Some(p))
                .map_err(Into::into),
            2 => contract::snapshot::entries(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
                .map(|e| entries = Some(e))
                .map_err(Into::into),
            3 => contract::snapshot::bake_app(
                &entries.take().unwrap(),
                plan.take().unwrap(),
                caltrain_data::Caltrain,
                caltrain_data::Caltrain,
            )
            .map(|p| plan = Some(p))
            .map_err(|e| format!("{e:?}").into()),
            12 => return Err(error.unwrap()),
            _ => unreachable!(),
        };
        error = result.err();
        task.complete(2 * u32::from(error.is_some()), 0);
    }
}
struct Borrow<'a, D>(&'a mut D);
impl<D: DataSource> DataSource for Borrow<'_, D> {
    fn query(&mut self, s: &str, a: &[Value]) -> Result<Value, DataError> {
        self.0.query(s, a)
    }
}
fn drive<D: DataSource>(
    task: &mut Task,
    engine: &mut CoreEngine,
    data: &mut D,
) -> Option<exact_scene::Revision> {
    let mut provider = Adapter(Borrow(data));
    let mut calls = Vec::new().into_iter();
    let mut pending = None;
    let mut revision: Option<exact_scene::Revision> = None;
    loop {
        let (result, n) = match task.request() {
            0 => return revision,
            6 => {
                calls = engine.take_calls().into_iter();
                (0, calls.len())
            }
            7 => {
                let c = calls.next().unwrap();
                pending = Some((c.capability, provider.answer(&c.source, &c.args)));
                (0, 0)
            }
            8 => {
                let (cap, answer) = pending.take().unwrap();
                (
                    match engine.deliver(&cap, answer) {
                        Verdict::Accepted => 0,
                        Verdict::Cancelled => 1,
                        _ if cfg!(debug_assertions) => 2,
                        _ => 3,
                    },
                    0,
                )
            }
            9 => {
                let _ = engine.run();
                (0, 0)
            }
            10 => match engine.take_revision() {
                Ok(Some(r)) => {
                    revision = Some(r);
                    (0, 0)
                }
                Ok(None) => (1, 0),
                Err(_) => (2, 0),
            },
            11 => {
                let h = &revision.as_ref().unwrap().header;
                let v = engine.acknowledge(Acknowledgement {
                    session: h.session,
                    generation: h.generation,
                    revision: h.revision,
                });
                (
                    if v == Verdict::Accepted {
                        0
                    } else if cfg!(debug_assertions) {
                        2
                    } else {
                        3
                    },
                    0,
                )
            }
            _ => panic!("unexpected engine verdict"),
        };
        task.complete(result, n);
    }
}
pub fn drain_calls<D: DataSource>(engine: &mut CoreEngine, data: &mut D) -> usize {
    let mut task = Task::new(3);
    drive(&mut task, engine, data);
    task.0[2] as usize
}
pub fn present(engine: &mut CoreEngine) -> Option<exact_scene::Revision> {
    drive(&mut Task::new(4), engine, &mut caltrain_data::Caltrain)
}
pub fn boot_at(plan: Plan, url: &str) -> Result<CoreEngine, String> {
    let mut task = Task::new(5);
    assert_eq!(task.request(), 4);
    let r = CoreEngine::new(plan, k::cal_input(3).unwrap().into(), host_inputs());
    task.complete(2 * u32::from(r.is_err()), 0);
    if task.request() == 12 {
        return Err(r.err().unwrap());
    }
    let mut engine = r.unwrap();
    assert_eq!(task.request(), 5);
    let r = engine.open(url);
    task.complete(2 * u32::from(r.is_err()), 0);
    if task.request() == 12 {
        return Err(format!("{:?}", r.unwrap_err()));
    }
    drive(&mut task, &mut engine, &mut caltrain_data::Caltrain);
    Ok(engine)
}
pub fn boot(plan: Plan) -> Result<CoreEngine, String> {
    boot_at(plan, &path(1))
}
