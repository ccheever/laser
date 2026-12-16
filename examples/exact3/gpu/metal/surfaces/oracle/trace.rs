// Host doubles for the private, unchanged window and configuration methods.
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    sync::atomic::{AtomicBool, Ordering},
};
type SurfaceId = u32;
struct WindowLayer {
    host: (),
}
struct Slot {
    layer: (),
    window_size: Option<WindowSize>,
}
struct WindowSize;
enum Pacing {
    DisplayLink,
    NextDrawable(&'static str),
}
struct Device {
    layers: BTreeMap<u32, Slot>,
    fallback: bool,
}
thread_local! {
    static EVENTS:RefCell<Vec<u8>>=RefCell::new(vec![]);
    static FAIL:Cell<u8>=const{Cell::new(0)};
}
fn event(op: u8) -> Result<(), String> {
    EVENTS.with_borrow_mut(|v| v.push(op));
    if FAIL.get() == op || FAIL.get() == 255 {
        Err(format!("fault {op}"))
    } else {
        Ok(())
    }
}
impl WindowSize {
    fn request(_: &(), _: [u32; 2]) -> Result<Self, String> {
        event(23)?;
        Ok(Self)
    }
}
impl Device {
    fn convert_presents(&self) -> Result<(), String> {
        event(20)
    }
    fn check_extent(&self, _: u32, _: u32, _: bool) -> Result<(), String> {
        event(21)
    }
    fn attach_view(&mut self, id: u32, _: &(), _: [u32; 2], _: bool) -> Result<(), String> {
        event(22)?;
        self.layers.insert(
            id,
            Slot {
                layer: (),
                window_size: None,
            },
        );
        Ok(())
    }
    fn pace_metal_layer(&self, _: u32, _: Option<f32>) -> Result<Pacing, String> {
        event(24)?;
        Ok(Pacing::DisplayLink)
    }
    fn metal_pacing(&self, _: u32) -> Option<Pacing> {
        event(25).unwrap();
        self.fallback.then_some(Pacing::NextDrawable("fallback"))
    }
    fn detach_surface(&mut self, id: u32) {
        event(26).unwrap();
        self.layers.remove(&id);
    }
}
mod ffi {
    pub fn native(name: &str, apply: impl FnOnce()) -> Result<(), String> {
        apply();
        super::event(if name == "restore layer" { 71 } else { 70 })
    }
}
include!("trace_original.rs");

fn flow(fault: u8, value: u8, terminal: u8) {
    let ops = EVENTS
        .take()
        .iter()
        .map(|x| format!("\\x{x:02x}"))
        .collect::<String>();
    println!(
        "gm_test_flow(ops: b\"{ops}\", first: 0, second: 0, value: {value}, fault: {fault}, terminal: {terminal})"
    );
}
pub fn run() {
    for fault in [0, 20, 21, 22, 23, 24] {
        for fallback in [false, true] {
            FAIL.set(fault);
            let mut d = Device {
                layers: Default::default(),
                fallback,
            };
            let answer = d.attach_window(7, &WindowLayer { host: () }, [256, 256], true);
            assert_eq!(answer.is_ok(), d.layers.contains_key(&7));
            flow(fault, fallback as u8, if answer.is_ok() { 0 } else { 2 });
        }
    }
    for fault in [0, 70, 255] {
        FAIL.set(fault);
        let code = match layer_change("resize layer", || {}, || {}) {
            Ok(()) => 0,
            Err(s) if s == "fault 70" => 2,
            Err(s) if s == "fault 70; fault 71; fix: replace the layer" => 3,
            other => panic!("{other:?}"),
        };
        flow(fault, 0, code);
    }
    for before in [None, Some(0), Some(1), Some(u64::MAX - 1), Some(u64::MAX)] {
        let sink = SnapshotSink::default();
        if let Some(generation) = before {
            *sink.latest.lock().unwrap() = Some(CapturedFrame {
                width: 99,
                height: 1,
                generation,
                bgra8: vec![1],
            });
        }
        for probe in [false, true] {
            for enabled in [false, true] {
                sink.enabled.store(enabled, Ordering::Release);
                sink.offscreen_probe.store(probe, Ordering::Release);
                println!(
                    "gm_surfaces_probe(enabled: {enabled}, probe: {probe})=={}",
                    sink.is_offscreen_probe()
                );
            }
        }
        sink.publish(12, 16, vec![7, 5]);
        let row = sink.read().unwrap();
        assert_eq!(row.bgra8, [7, 5]);
        println!(
            "gm_test_capture(occupied: {}, before: {}, after: {}, w: {}, h: {})",
            before.is_some(),
            before.unwrap_or(91),
            row.generation,
            row.width,
            row.height
        );
    }
}
