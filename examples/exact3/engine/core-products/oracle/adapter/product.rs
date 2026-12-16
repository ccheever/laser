// Compile-time generics and the linked engine come from Exact3.
// K decides the protocol and checks each completion.
use crate::ffi;
use exact_core_engine::{CoreEngine, HostInputs};
use exact_engine_api::{
    Acknowledgement, Answered, Engine, Event, Metrics, Question, ScrollMotion, StyledPlatform,
    Verdict, Viewport,
};
use exact_plan::Plan;

fn text(index: u32, field: u32) -> String {
    let mut buf = [0; 128];
    let n = ffi::cp_input(index, field, &mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}

struct Fixed;
impl StyledPlatform for Fixed {
    fn measure(&self, r: &exact_scene::text::Measurement<'_>) -> Metrics {
        let first = &r.runs[0];
        let at = |axis| {
            ffi::cp_metric(
                first.style.font_size,
                first.text.len().try_into().unwrap(),
                axis,
            )
            .unwrap()
        };
        Metrics::new(at(0), at(1), at(2))
    }
}
pub fn open<const DATA: bool, const EDITS: bool, const ROUTES: bool, const SELECT: u32>(
    index: u32,
    bytes: &[u8],
    links: exact_core_plan::Links,
) where
    CoreEngine<DATA, EDITS, ROUTES, SELECT>: exact_core_engine::DataPath,
{
    let flags = ffi::cp_product(
        index,
        links.selection(),
        links.data.is_some(),
        links.regions.is_some(),
        links.routes.is_some(),
    )
    .unwrap();
    assert_eq!(
        (flags as u32, flags >> 32),
        (SELECT, DATA as u64 + 2 * EDITS as u64 + 4 * ROUTES as u64)
    );
    let plan = Plan::decode(bytes).unwrap();
    let at = |i| ffi::cp_viewport(false, i).unwrap();
    let viewport = Viewport {
        width: at(0) as _,
        height: at(1) as _,
        font: at(2) as _,
    };
    let host = HostInputs {
        viewport,
        platform: Box::new(Fixed),
        column: exact_kernel_style::style::metrics::Column::Web,
    };
    let mut loan = [0u64; 6];
    loan[0] = ffi::cp_step(0, SELECT, false, true, false).unwrap().into();
    assert_eq!(loan[0], 1);
    let mut engine =
        CoreEngine::<DATA, EDITS, ROUTES, SELECT>::product(plan, at(3) as _, host, links).unwrap();
    let mut step = ffi::cp_resume(SELECT, true, false, 0, 0, 0, 0, &mut loan).unwrap();
    let mut retirement = None;
    loop {
        let mut ok = true;
        let mut payload = (0, 0, 0, 0);
        let mut found = false;
        match step {
            2 => {
                let path = text(index, 3);
                ok = engine.open(&path).unwrap() == path;
            }
            3 => {
                let rev = engine.take_revision().unwrap().unwrap();
                let h = rev.header;
                payload = (h.session, h.revision, h.generation, 0);
                std::hint::black_box(rev);
            }
            4 => {
                ok = engine.acknowledge(Acknowledgement::new(
                    loan[1],
                    loan[2],
                    loan[3].try_into().unwrap(),
                )) == Verdict::Accepted
            }
            5 | 8 | 9 => {
                let key = text(index, loan[5].try_into().unwrap());
                match engine.sync(Question::Find {
                    test_id: key.into(),
                }) {
                    Ok(Answered::Node(value)) => {
                        found = value.is_some();
                        payload.3 = value.unwrap_or_default();
                    }
                    _ => ok = false,
                }
            }
            6 => {
                ok = engine.post(Event::Scroll {
                    node: loan[4].try_into().unwrap(),
                    motion: ScrollMotion::End,
                    position: None,
                }) == Verdict::Queued
            }
            7 => ok = engine.run() == Verdict::Accepted,
            10 => {
                retirement = engine.take_layout_retirement();
                found = retirement.is_some();
            }
            11 => found = retirement.as_mut().unwrap()(),
            12 => std::thread::yield_now(),
            13 => break,
            _ => panic!("frame rejected for {}", text(index, 0)),
        }
        step = ffi::cp_resume(
            SELECT, ok, found, payload.0, payload.1, payload.2, payload.3, &mut loan,
        )
        .unwrap();
    }
}
