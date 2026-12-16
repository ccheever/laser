// Native effect doubles for the wasm-only module. The original method bodies
// execute against deterministic JS property values and executor completions.
use exact_gpu_device::*;
use std::cell::RefCell;
use std::future::Future;
use std::task::{Context, Poll, Waker};

#[derive(Clone, Debug)]
struct JsValue(String);
impl From<&str> for JsValue {
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}
impl JsValue {
    fn from_str(s: &str) -> Self {
        s.into()
    }
    fn is_null(&self) -> bool {
        self.0 == "null"
    }
    fn is_undefined(&self) -> bool {
        self.0 == "undefined"
    }
    fn dyn_ref<T: Canvas>(&self) -> Option<&T> {
        T::get(self)
    }
    fn unchecked_into(self) -> Self {
        self
    }
}
trait Canvas: Sized {
    fn get(s: &JsValue) -> Option<&Self>;
}
mod web_sys {
    use super::*;
    macro_rules! canvas {
        ($name:ident,$tag:literal) => {
            #[derive(Clone)]
            pub struct $name;
            impl Canvas for $name {
                fn get(s: &JsValue) -> Option<&Self> {
                    (s.0 == $tag).then_some(&Self)
                }
            }
            impl $name {
                pub fn width(&self) -> u32 {
                    47
                }
                pub fn height(&self) -> u32 {
                    11
                }
            }
        };
    }
    canvas!(HtmlCanvasElement, "html");
    canvas!(OffscreenCanvas, "offscreen");
}
mod wgpu {
    use super::web_sys::*;
    pub enum SurfaceTarget {
        Canvas(HtmlCanvasElement),
        OffscreenCanvas(OffscreenCanvas),
    }
}
#[derive(Default)]
struct Trace {
    events: Vec<(u32, String)>,
    fail: usize,
    gpu: String,
    frame: Vec<u8>,
}
thread_local! { static TRACE:RefCell<Trace>=RefCell::default(); }
fn effect(op: u32, key: &str) -> Result<(), String> {
    TRACE.with_borrow_mut(|t| {
        t.events.push((op, key.into()));
        if t.fail == t.events.len() {
            Err("host failure".into())
        } else {
            Ok(())
        }
    })
}
mod js_sys {
    use super::*;
    pub type Promise = JsValue;
    pub struct Object;
    impl Object {
        pub fn new() -> Self {
            Self
        }
    }
    impl From<Object> for JsValue {
        fn from(_: Object) -> Self {
            "out".into()
        }
    }
    pub fn global() -> JsValue {
        "global".into()
    }
    pub struct Reflect;
    impl Reflect {
        pub fn get(_: &JsValue, k: &JsValue) -> Result<JsValue, JsValue> {
            effect(
                match k.0.as_str() {
                    "navigator" => 1,
                    "gpu" => 2,
                    "adapterInfo" => 10,
                    _ => 11,
                },
                &k.0,
            )
            .map_err(|e| JsValue(e))?;
            if k.0 == "gpu" {
                return Ok(TRACE.with_borrow(|t| JsValue(t.gpu.clone())));
            }
            Ok(k.clone())
        }
        pub fn set(_: &Object, k: &JsValue, v: &JsValue) -> Result<bool, JsValue> {
            assert_eq!(k.0, v.0);
            effect(12, &k.0).map_err(JsValue)?;
            Ok(true)
        }
    }
}
struct WgpuDevice(JsValue);
impl WgpuDevice {
    async fn new(c: Capabilities) -> Result<Self, String> {
        assert_eq!(c.0, 0);
        effect(3, "")?;
        Ok(Self("device".into()))
    }
    async fn attach(
        &mut self,
        id: SurfaceId,
        t: wgpu::SurfaceTarget,
        size: Size,
    ) -> Result<(), String> {
        assert_eq!((size.width, size.height), (47, 11));
        effect(
            match t {
                wgpu::SurfaceTarget::Canvas(_) => 5,
                _ => 6,
            },
            &id.0.to_string(),
        )
    }
    async fn resize(&mut self, id: SurfaceId, size: Size) -> Result<(), String> {
        assert_eq!((id.0, size.width, size.height), (17, 0, 9));
        effect(8, "")
    }
    async fn recover_device(&mut self) -> Result<(), String> {
        effect(7, "")
    }
    fn detach(&mut self, id: SurfaceId) -> Result<(), String> {
        assert_eq!(id.0, 17);
        effect(9, "")
    }
    fn browser_device(&self) -> &Self {
        self
    }
    fn as_ref(&self) -> &JsValue {
        &self.0
    }
    fn lost(&self) -> JsValue {
        effect(13, "").unwrap();
        "lost".into()
    }
    fn generation(&self) -> u32 {
        7
    }
    fn pending(&self) -> bool {
        true
    }
    fn submit(&mut self, id: SubmissionId, f: &Frame) {
        assert_eq!(id.0, u64::MAX);
        TRACE.with_borrow_mut(|t| t.frame = encode(f))
    }
    fn poll(&mut self) -> Vec<Reply> {
        reply_examples()
    }
    fn destroy(&self) {
        effect(16, "").unwrap()
    }
    fn fail_recovery_once(&mut self) {
        effect(17, "").unwrap()
    }
    fn seed_queue_order(&mut self) {
        effect(18, "").unwrap()
    }
    fn seed_excess_upload(&mut self, b: bool) {
        assert!(b);
        effect(19, "").unwrap()
    }
    fn seed_browser_loss_guard(&self) {
        effect(21, "").unwrap()
    }
    fn uploaded_bytes(&self) -> u64 {
        u64::MAX
    }
}
mod browser {
    use super::*;
    include!("methods.in");
}
use browser::*;
fn ready<T>(f: impl Future<Output = T>) -> T {
    match std::pin::pin!(f).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(x) => x,
        _ => panic!(),
    }
}
fn reset(fail: usize, gpu: &str) {
    TRACE.replace(Trace {
        fail,
        gpu: gpu.into(),
        ..Trace::default()
    });
}
fn session() -> WebDevice {
    reset(0, "gpu");
    ready(WebDevice::make("undefined".into())).unwrap()
}
fn requests() {
    let mut idx = 0;
    for op in [1, 4, 7, 8, 9, 10, 13, 14, 15, 16, 17, 18, 19, 21, 22] {
        for (canvas, name) in ["undefined", "html", "offscreen", "invalid"]
            .into_iter()
            .enumerate()
        {
            if op != 1 && op != 4 && canvas != 0 {
                continue;
            }
            for gpu in ["gpu", "null", "undefined"] {
                if gpu != "gpu" && (op != 1 || canvas != 0) {
                    continue;
                }
                for fail in 0..=11 {
                    let mut dev = session();
                    reset(fail, gpu);
                    let result = match op {
                        1 => ready(WebDevice::make(name.into())).map(drop),
                        4 => ready(dev.attach(17, name.into())),
                        7 => ready(dev.recover()),
                        8 => ready(dev.resize(17, 0, 9)),
                        9 => dev.detach(17),
                        10 => dev.adapter().map(drop),
                        13 => {
                            assert_eq!(dev.lost().0, "lost");
                            Ok(())
                        }
                        14 => {
                            assert_eq!(dev.generation(), 7);
                            Ok(())
                        }
                        15 => {
                            assert!(dev.pending());
                            Ok(())
                        }
                        16 => {
                            dev.destroy();
                            Ok(())
                        }
                        17 => {
                            dev.fail_recovery_once();
                            Ok(())
                        }
                        18 => {
                            dev.seed_queue_order();
                            Ok(())
                        }
                        19 => {
                            dev.seed_excess_upload(true);
                            Ok(())
                        }
                        21 => {
                            dev.seed_loss_guard();
                            Ok(())
                        }
                        22 => {
                            assert_eq!(dev.uploaded(), u64::MAX);
                            Ok(())
                        }
                        _ => unreachable!(),
                    };
                    let mut events = TRACE.take().events;
                    if matches!(op, 14 | 15 | 22) {
                        events.push((op, String::new()));
                    }
                    if fail > events.len() {
                        break;
                    }
                    let code = match &result {
                        Ok(()) => 0,
                        Err(e) if e.0 == "host failure" => 90,
                        Err(e) if e.0.starts_with("WebGPU") => 91,
                        Err(_) => 92,
                    };
                    println!(
                        "pub fn test_request_{idx}() -> bool:\n\tvar s: FixedArray[u32,5]=fixed_new()\n\tvar d: FixedArray[u8,128]=fixed_new()\n\tvar r=wb_start(edit s: s.as_mut_slice(), op: {op}, canvas: {canvas}, surface: 17)"
                    );
                    for (i, (r, key)) in events.iter().enumerate() {
                        println!("\tif r!={r}: return false");
                        if matches!(*r, 5 | 6) {
                            println!("\tif s[4]!={key}: return false");
                        } else if !key.is_empty() {
                            println!(
                                "\tif wb_key(s: s.as_slice(), edit dst: d.as_mut_slice())!={} or not d.as_slice().eq_at(0,b\"{key}\"): return false",
                                key.len()
                            );
                        }
                        let rc = if fail == i + 1 {
                            1
                        } else if *r == 2 && gpu != "gpu" {
                            2
                        } else {
                            0
                        };
                        println!(
                            "\tr=wb_complete(edit s: s.as_mut_slice(), request: r, result: {rc})"
                        );
                    }
                    if code >= 91 {
                        let err = result.unwrap_err().0;
                        println!(
                            "\tif wb_message(status: r, edit dst: d.as_mut_slice())!={} or not d.as_slice().eq_at(0,b\"{err}\"): return false",
                            err.len()
                        );
                    }
                    println!("\treturn r=={code} and s[0]==0");
                    idx += 1;
                    if op >= 13 || events.is_empty() {
                        break;
                    }
                }
            }
        }
    }
}
fn submissions() {
    let mut d = session();
    assert_eq!(d.poll(), encode_replies(&reply_examples()));
    let mut seed = 17u32;
    for i in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut b = fixture(seed, 3, seed % 64);
        if i == 0 || i == 8 {
            b = fixture_surface(11, 13, 23, 2);
        }
        if i == 8 {
            d.seed_stale_handle();
        }
        if i % 4 == 2 {
            b.truncate((seed % 9) as usize);
        }
        if i % 4 == 3 {
            b[0] ^= 1;
        }
        TRACE.with_borrow_mut(|t| t.frame.clear());
        let result = d.submit(u64::MAX, &b);
        println!(
            "pub fn test_submit_{i}() -> bool:\n\tvar w: FixedArray[u32,8192]=fixed_new()\n\tvar s: FixedArray[u32,5]=fixed_new()\n\tvar d: FixedArray[u8,8192]=fixed_new()"
        );
        if i >= 8 {
            println!(
                "\tif wb_start(edit s: s.as_mut_slice(), op: 20, canvas: 0, surface: 0)!=0: return false"
            );
        }
        println!(
            "\tlet code=wb_submit(s: s.as_slice(), edit w: w.as_mut_slice(), src: b\"{}\", generation: 7, web: true)",
            bytes(&b)
        );
        let frame = TRACE.take().frame;
        if let Err(e) = result {
            assert!(frame.is_empty());
            println!(
                "\treturn code!=0 and wb_refusal(code:, edit dst: d.as_mut_slice())=={} and d.as_slice().eq_at(0,b\"{}\")",
                e.0.len(),
                e.0
            );
        } else {
            assert!(!frame.is_empty());
            println!(
                "\treturn code==0 and gd_encode(edit w: w.as_mut_slice(), edit dst: d.as_mut_slice(), mode: 0, web: true)==0 and w[2]=={} and d.as_slice().eq_at(0,b\"{}\")",
                frame.len(),
                bytes(&frame)
            );
        }
    }
}
