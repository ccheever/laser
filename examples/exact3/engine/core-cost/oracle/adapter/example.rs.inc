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
                first.text.len().try_into().unwrap(),
                i,
            )
            .unwrap()
        };
        Metrics::new(field(0), field(1), field(2))
    }
}
pub fn main() {
    std::hint::black_box(open());
}
pub fn open() -> impl Sized {
    let request = |s, ok| cc_example(WHICH, s, ok).unwrap();
    let decode = request(0, true);
    let bytes = std::hint::black_box(include_bytes!(concat!(env!("OUT_DIR"), PLAN_PATH)));
    let plan = match decode {
        1 => Plan::decode_admitted::<{ LINKS.admitted_tables_mask() }>(bytes).unwrap(),
        2 => Plan::decode(bytes).unwrap(),
        _ => panic!(),
    };
    assert_eq!(request(decode, true), 3);
    let host = HostInputs {
        viewport: Viewport {
            width: 320.,
            height: 640.,
            font: 16.,
        },
        platform: Box::new(Fixed),
        column: exact_kernel_style::style::metrics::Column::Web,
    };
    let mut engine = CoreEngine::<
        { LINKS.data.is_some() },
        { exact_core_engine::edits(&LINKS) },
        { exact_core_engine::routes(&LINKS) },
        { LINKS.selection() },
    >::product(plan, cc_session(true).unwrap(), host, LINKS)
    .unwrap();
    let mut step = request(3, true);
    let mut revision = None;
    let mut cap = None;
    loop {
        let ok = match step {
            4 => engine.open("/").unwrap() == "/",
            5 => {
                cap = engine.take_work().pop().map(|w| w.capability);
                cap.is_some()
            }
            6 => {
                let n = std::env::var("EXACT_NOTES_ROWS").map_or(3, |v| v.parse().unwrap());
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
                revision = engine.take_revision().unwrap();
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
