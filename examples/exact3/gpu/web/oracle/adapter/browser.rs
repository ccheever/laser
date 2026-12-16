use exact_gpu_device::port_api as k;
use exact_gpu_device::{flat::Flat, *};
use exact_gpu_wgpu::WgpuDevice;
use wasm_bindgen::prelude::*;
type State = [u32; 5];
type ResultJs<T> = Result<T, JsValue>;

fn key(s: &State) -> JsValue {
    let mut d = [0; 64];
    let n = k::wb_key(s, &mut d).unwrap();
    JsValue::from_str(std::str::from_utf8(&d[..n as usize]).unwrap())
}
fn message(r: u32) -> JsValue {
    let mut d = [0; 128];
    let n = k::wb_message(r, &mut d).unwrap();
    JsValue::from_str(std::str::from_utf8(&d[..n as usize]).unwrap())
}
fn complete<T>(s: &mut State, r: u32, result: ResultJs<T>) -> ResultJs<(u32, T)> {
    let next = k::wb_complete(s, r, result.is_err() as u32).unwrap();
    result.map(|v| (next, v))
}
fn canvas_kind(v: &JsValue) -> u32 {
    if v.is_undefined() {
        0
    } else if v.dyn_ref::<web_sys::HtmlCanvasElement>().is_some() {
        1
    } else if v.dyn_ref::<web_sys::OffscreenCanvas>().is_some() {
        2
    } else {
        3
    }
}
fn single<T>(op: u32, effect: impl FnOnce() -> T) -> T {
    let mut s = [0; 5];
    let r = k::wb_start(&mut s, op, 0, 0).unwrap();
    assert_eq!(r, op);
    let value = effect();
    assert_eq!(k::wb_complete(&mut s, r, 0).unwrap(), 0);
    value
}
fn js(error: String) -> JsValue {
    JsValue::from_str(&error)
}
#[wasm_bindgen]
pub struct WebDevice {
    device: WgpuDevice,
    state: State,
}
impl WebDevice {
    async fn bind(&mut self, s: &mut State, r: u32, canvas: JsValue) -> ResultJs<()> {
        let (target, width, height) = match r {
            5 => {
                let c = canvas.dyn_ref::<web_sys::HtmlCanvasElement>().unwrap();
                (
                    wgpu::SurfaceTarget::Canvas(c.clone()),
                    c.width(),
                    c.height(),
                )
            }
            6 => {
                let c = canvas.dyn_ref::<web_sys::OffscreenCanvas>().unwrap();
                (
                    wgpu::SurfaceTarget::OffscreenCanvas(c.clone()),
                    c.width(),
                    c.height(),
                )
            }
            _ => return Err(message(r)),
        };
        let answer = self
            .device
            .attach(SurfaceId(s[4]), target, Size { width, height })
            .await
            .map_err(js);
        complete(s, r, answer).map(|_| ())
    }
}
#[wasm_bindgen]
impl WebDevice {
    pub async fn make(canvas: JsValue) -> ResultJs<WebDevice> {
        let mut s = [0; 5];
        let mut r = k::wb_start(&mut s, 1, canvas_kind(&canvas), 0).unwrap();
        let mut object: JsValue = js_sys::global().into();
        let mut device = None;
        loop {
            match r {
                1 | 2 => {
                    let answer = js_sys::Reflect::get(&object, &key(&s));
                    let code = match &answer {
                        Err(_) => 1,
                        Ok(v) if v.is_null() || v.is_undefined() => 2,
                        _ => 0,
                    };
                    r = k::wb_complete(&mut s, r, code).unwrap();
                    object = answer?;
                }
                3 => {
                    let result = WgpuDevice::new(Capabilities::default()).await.map_err(js);
                    let (next, d) = complete(&mut s, r, result)?;
                    device = Some(Self {
                        device: d,
                        state: [0; 5],
                    });
                    r = next;
                }
                5 | 6 => {
                    let mut d = device.unwrap();
                    d.bind(&mut s, r, canvas).await?;
                    return Ok(d);
                }
                0 => return Ok(device.unwrap()),
                _ => return Err(message(r)),
            }
        }
    }
    pub async fn attach(&mut self, surface: u32, canvas: JsValue) -> ResultJs<()> {
        let mut s = [0; 5];
        let r = k::wb_start(&mut s, 4, canvas_kind(&canvas), surface).unwrap();
        self.bind(&mut s, r, canvas).await
    }
    pub async fn recover(&mut self) -> ResultJs<()> {
        let mut s = [0; 5];
        let r = k::wb_start(&mut s, 7, 0, 0).unwrap();
        assert_eq!(r, 7);
        complete(&mut s, r, self.device.recover_device().await.map_err(js)).map(|_| ())
    }
    pub async fn resize(&mut self, surface: u32, width: u32, height: u32) -> ResultJs<()> {
        let mut s = [0; 5];
        let r = k::wb_start(&mut s, 8, 0, surface).unwrap();
        assert_eq!(r, 8);
        let answer = self
            .device
            .resize(SurfaceId(s[4]), Size { width, height })
            .await
            .map_err(js);
        complete(&mut s, r, answer).map(|_| ())
    }
    pub fn detach(&mut self, surface: u32) -> ResultJs<()> {
        let mut s = [0; 5];
        let r = k::wb_start(&mut s, 9, 0, surface).unwrap();
        assert_eq!(r, 9);
        let answer = self.device.detach(SurfaceId(s[4])).map_err(js);
        complete(&mut s, r, answer).map(|_| ())
    }
    pub fn adapter(&self) -> ResultJs<JsValue> {
        let mut s = [0; 5];
        let mut r = k::wb_start(&mut s, 10, 0, 0).unwrap();
        let mut info = None;
        let mut field = None;
        let out = js_sys::Object::new();
        loop {
            match r {
                10 | 11 => {
                    let source = if r == 10 {
                        self.device.browser_device().as_ref()
                    } else {
                        info.as_ref().unwrap()
                    };
                    let got = js_sys::Reflect::get(source, &key(&s));
                    let (next, v) = complete(&mut s, r, got)?;
                    if r == 10 {
                        info = Some(v)
                    } else {
                        field = Some(v)
                    }
                    r = next;
                }
                12 => {
                    let set = js_sys::Reflect::set(&out, &key(&s), field.as_ref().unwrap());
                    r = complete(&mut s, r, set)?.0;
                }
                0 => return Ok(out.into()),
                _ => return Err(message(r)),
            }
        }
    }
    pub fn lost(&self) -> js_sys::Promise {
        single(13, || self.device.browser_device().lost().unchecked_into())
    }
    pub fn generation(&self) -> u32 {
        single(14, || self.device.generation())
    }
    pub fn pending(&self) -> bool {
        single(15, || self.device.pending())
    }
    pub fn submit(&mut self, id: u64, bytes: &[u8]) -> ResultJs<()> {
        let mut w = vec![0; 128 + 3 * bytes.len()];
        let code =
            k::wb_submit(&self.state, &mut w, bytes, self.device.generation(), true).unwrap();
        if code != 0 {
            let mut msg = [0; 256];
            let n = k::wb_refusal(code, &mut msg).unwrap();
            return Err(JsValue::from_str(
                std::str::from_utf8(&msg[..n as usize]).unwrap(),
            ));
        }
        self.device.submit(SubmissionId(id), &Frame::read(&w, w[1]));
        Ok(())
    }
    pub fn poll(&mut self) -> Vec<u8> {
        encode_replies(&self.device.poll())
    }
}
#[cfg(debug_assertions)]
#[wasm_bindgen]
impl WebDevice {
    pub fn destroy(&self) {
        single(16, || self.device.browser_device().destroy())
    }
    #[wasm_bindgen(js_name = failRecoveryOnce)]
    pub fn fail_recovery_once(&mut self) {
        single(17, || self.device.fail_recovery_once())
    }
    #[wasm_bindgen(js_name = seedQueueOrder)]
    pub fn seed_queue_order(&mut self) {
        single(18, || self.device.seed_queue_order())
    }
    #[wasm_bindgen(js_name = seedExcessUpload)]
    pub fn seed_excess_upload(&mut self, enabled: bool) {
        single(19, || self.device.seed_excess_upload(enabled))
    }
    #[wasm_bindgen(js_name = seedLossGuard)]
    pub fn seed_loss_guard(&self) {
        single(21, || self.device.seed_browser_loss_guard())
    }
    #[wasm_bindgen(js_name = seedStaleHandle)]
    pub fn seed_stale_handle(&mut self) {
        assert_eq!(k::wb_start(&mut self.state, 20, 0, 0).unwrap(), 0)
    }
    pub fn uploaded(&self) -> u64 {
        single(22, || self.device.uploaded_bytes())
    }
}
#[cfg(debug_assertions)]
fn fixture_bytes(make: impl Fn(&mut [u8]) -> Result<u64, k::LaserError>) -> Vec<u8> {
    let mut d = vec![];
    let n = make(&mut d).unwrap();
    if n == 0 {
        panic!("unknown acceptance case")
    }
    if n == u64::MAX - 1 {
        panic!("attempt to multiply with overflow")
    }
    d.resize(usize::try_from(n).unwrap(), 0);
    assert_eq!(make(&mut d).unwrap(), n);
    d
}
#[cfg(debug_assertions)]
#[wasm_bindgen]
pub fn fixture(generation: u32, kind: u32, k: u32) -> Vec<u8> {
    fixture_bytes(|d| k::wf_case(generation, kind, k, d))
}
#[cfg(debug_assertions)]
#[wasm_bindgen(js_name = fixtureSurface)]
pub fn fixture_surface(generation: u32, surface: u32, side: u32, slot: u32) -> Vec<u8> {
    fixture_bytes(|d| k::wf_scene_at(generation, surface, side, side, slot, d))
}
