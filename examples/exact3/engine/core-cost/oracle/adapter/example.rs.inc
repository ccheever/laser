use exact_core_cost::k::*;
use exact_core_engine::{CoreEngine, HostInputs};
use exact_engine_api::{
    Acknowledgement, Engine, Metrics, Reply, StyledPlatform, Verdict, Viewport,
};
use exact_plan::Plan;

struct Fixed;
impl StyledPlatform for Fixed {
    fn measure(&self, r: &exact_scene::text::Measurement<'_>) -> Metrics {
        let first = &r.runs[0];
        let field = |i| {
            cc_metric(
                first.style.font_size,
                first.text.len() as u64,
                i,
            )
            .unwrap()
        };
        Metrics::new(field(0), field(1), field(2))
    }
}
fn count_rows(input: Option<&str>, window: usize, count: &mut [u64]) -> bool {
    let bytes = input.unwrap_or_default().as_bytes();
    if bytes.len() <= window {
        return cc_row_count(input.is_some(), bytes, count).unwrap();
    }
    let mut state = [0; 2];
    let mut parts = bytes.chunks(window).peekable();
    while let Some(part) = parts.next() {
        if !cc_digits(part, parts.peek().is_none(), &mut state).unwrap() {
            return false;
        }
    }
    count[0] = state[0];
    true
}
pub fn main() {
    std::hint::black_box(open());
}
pub fn open() -> impl Sized {
    let mut key = [0; 32];
    let len = cc_env_key(WHICH, &mut key).unwrap();
    let mut count = [0];
    if len != 0 {
        let v = std::env::var(std::str::from_utf8(&key[..len as usize]).unwrap());
        assert!(
            count_rows(v.as_deref().ok(), 128, &mut count),
            "invalid row count"
        );
    }
    let request = |s, ok: bool| cc_complete(WHICH, s, u32::from(ok)).unwrap();
    let decode = cc_example(WHICH, 0, true).unwrap();
    let bytes = std::hint::black_box(include_bytes!(concat!(env!("OUT_DIR"), PLAN_PATH)));
    let result = match decode {
        1 => Plan::decode_admitted::<{ LINKS.admitted_tables_mask() }>(bytes),
        2 => Plan::decode(bytes),
        _ => panic!(),
    };
    assert_eq!(request(decode, result.is_ok()), 3, "decode failed");
    let plan = result.unwrap();
    let host = HostInputs {
        viewport: Viewport {
            width: cc_screen(0).unwrap(),
            height: cc_screen(1).unwrap(),
            font: cc_screen(2).unwrap(),
        },
        platform: Box::new(Fixed),
        column: exact_kernel_style::style::metrics::Column::Web,
    };
    let result = CoreEngine::<
        { LINKS.data.is_some() },
        { exact_core_engine::edits(&LINKS) },
        { exact_core_engine::routes(&LINKS) },
        { LINKS.selection() },
    >::product(plan, cc_session(true).unwrap(), host, LINKS);
    let mut step = request(3, result.is_ok());
    assert_ne!(step, 10, "construction failed");
    let mut engine = result.unwrap();
    let mut revision = None;
    let mut cap = None;
    loop {
        let ok = match step {
            4 => engine.open("/").is_ok_and(|s| s == "/"),
            5 => {
                cap = engine.take_work().pop().map(|w| w.capability);
                cap.is_some()
            }
            6 => {
                let n = count[0].try_into().unwrap();
                let body = std::hint::black_box(exact_core_cost::notes::list(n, false));
                engine.deliver(
                    cap.as_ref().unwrap(),
                    Reply::Response {
                        status: 200,
                        headers: vec![],
                        body,
                    },
                ) == Verdict::Accepted
            }
            7 => {
                revision = match engine.take_revision() {
                    Ok(v) => v,
                    Err(_) => {
                        step = cc_complete(WHICH, step, 2).unwrap();
                        continue;
                    }
                };
                revision.is_some()
            }
            8 => {
                let h = std::hint::black_box(revision.as_ref().unwrap()).header;
                engine.acknowledge(Acknowledgement::new(h.session, h.revision, h.generation))
                    == Verdict::Accepted
            }
            9 => return (engine, revision),
            _ => panic!("product request refused"),
        };
        step = request(step, ok);
    }
}
