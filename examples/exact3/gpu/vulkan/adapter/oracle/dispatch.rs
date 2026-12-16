// Include Instance::open's creation path and Drop. Supply only native
// completions and record precisely when the host receives each request.
#![allow(dead_code)]
use ::ash::vk::{self, Handle};
use std::{
    cell::RefCell,
    io::Write,
    sync::{Arc, Mutex, MutexGuard},
};
type Fields = Vec<(usize, u64)>;
struct Event(u32, Fields, u32, i32, u64);
#[derive(Default)]
struct Recorder {
    events: Vec<Event>,
    fail: u32,
    null: bool,
}
thread_local! {static REC:RefCell<Recorder>=RefCell::default();}
fn emit(op: u32, args: Fields) {
    REC.with_borrow_mut(|r| r.events.push(Event(op, args, 0, 0, 0)))
}
fn make(op: u32, args: Fields) -> Result<u64, vk::Result> {
    REC.with_borrow_mut(|r| {
        let bad = op == r.fail;
        let value = if bad || (op == 12 && r.null) {
            0
        } else {
            (u64::from(op) << 50) + 5
        };
        r.events
            .push(Event(op, args, bad as u32, if bad { -3 } else { 0 }, value));
        if bad {
            Err(vk::Result::ERROR_INITIALIZATION_FAILED)
        } else {
            Ok(value)
        }
    })
}
struct Diagnostics(Mutex<Vec<String>>);
impl Diagnostics {
    fn lock(&self) -> std::sync::LockResult<MutexGuard<'_, Vec<String>>> {
        emit(14, vec![]);
        self.0.lock()
    }
}
struct Entry;
impl Entry {
    fn static_fn(&self) {}
    unsafe fn create_instance(
        &self,
        _: &vk::InstanceCreateInfo<'_>,
        _: Option<()>,
    ) -> Result<ash::Instance, vk::Result> {
        make(11, vec![(2, 0)]).map(ash::Instance)
    }
}
struct Provider;
impl Provider {
    unsafe fn create_instance(
        &self,
        _: &Entry,
        _: &vk::InstanceCreateInfo<'_>,
    ) -> Result<vk::Instance, String> {
        make(12, vec![(2, 1)])
            .map(vk::Instance::from_raw)
            .map_err(|_| "provider failure".into())
    }
}
mod ash {
    use super::*;
    pub struct Instance(pub u64);
    impl Instance {
        pub unsafe fn load(_: (), raw: vk::Instance) -> Self {
            emit(13, vec![(3, raw.as_raw())]);
            Self(raw.as_raw())
        }
        pub unsafe fn destroy_instance(&self, _: Option<()>) {
            emit(17, vec![(3, self.0), (4, 0), (5, 0)])
        }
    }
}
mod ext {
    pub mod debug_utils {
        use super::super::*;
        pub struct Instance(u64);
        impl Instance {
            pub fn new(_: &Entry, raw: &ash::Instance) -> Self {
                Self(raw.0)
            }
            pub unsafe fn create_debug_utils_messenger(
                &self,
                _: &vk::DebugUtilsMessengerCreateInfoEXT<'_>,
                _: Option<()>,
            ) -> Result<vk::DebugUtilsMessengerEXT, vk::Result> {
                make(15, vec![(3, self.0), (5, 0)]).map(vk::DebugUtilsMessengerEXT::from_raw)
            }
            pub unsafe fn destroy_debug_utils_messenger(
                &self,
                handle: vk::DebugUtilsMessengerEXT,
                _: Option<()>,
            ) {
                emit(16, vec![(3, self.0), (4, handle.as_raw()), (5, 0)])
            }
        }
    }
}
struct Instance {
    external: bool,
    api: u32,
    raw: ash::Instance,
    messenger: vk::DebugUtilsMessengerEXT,
    debug: Option<ext::debug_utils::Instance>,
    diagnostics: Arc<Diagnostics>,
    platform: Option<()>,
    maintenance: bool,
    fixed_fifo: bool,
    _entry: Entry,
}
include!("gv_instance_drop.inc");
impl Instance {
    fn create(
        validation: bool,
        provider: Option<&Provider>,
        diagnostics: Arc<Diagnostics>,
    ) -> Result<Self, String> {
        let entry = Entry;
        let info = vk::InstanceCreateInfo::default();
        let messenger = vk::DebugUtilsMessengerCreateInfoEXT::default();
        let (api, platform, maintenance) = (vk::API_VERSION_1_2, None, false);
        include!("gv_dispatch.inc")
    }
}
fn run(f: &mut std::fs::File, q: &mut [u64], events: Vec<Event>) {
    writeln!(
        f,
        "start {}",
        q.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
    )
    .unwrap();
    let (mut status, mut code, mut value) = (0, 0, q[17]);
    for Event(op, args, bad, e, v) in events {
        q[17] = value;
        let next = runtime_bridge::gv_dispatch_next(q, status, code).unwrap();
        assert_eq!(next, op, "request mismatch {q:?}");
        assert_eq!(q[0], op as u64);
        for &(k, expected) in &args {
            assert_eq!(q[k], expected, "word {k} at {op}")
        }
        writeln!(
            f,
            "step {status}|{code}|{op}|{}|{value}.",
            args.iter()
                .map(|(i, v)| format!("{i}={v}"))
                .collect::<Vec<_>>()
                .join(",")
        )
        .unwrap();
        (status, code, value) = (bad, e, v);
    }
}
fn take() -> Vec<Event> {
    REC.with_borrow_mut(|r| std::mem::take(&mut r.events))
}
#[test]
fn instance_lifetime() {
    let out = &mut std::fs::File::create(std::env::var("GV_FLOW").unwrap()).unwrap();
    let marker = "BestPractices-vkCreateInstance-specialuse-extension-debugging";
    let mut messages = vec![
        String::new(),
        "other".into(),
        marker.into(),
        format!("prefix {marker}"),
        format!("{marker} suffix"),
        format!("λ{marker}Δ"),
        format!("{marker}{marker}"),
    ];
    for i in 0..marker.len() {
        let mut s = marker.to_owned();
        s.replace_range(i..i + 1, "!");
        messages.push(s);
    }
    for external in [false, true] {
        for validation in [false, true] {
            for fail in [0, 11, 12, 15] {
                if (fail == 11 && external)
                    || (fail == 12 && !external)
                    || (fail == 15 && !validation)
                {
                    continue;
                }
                for null in [false, true] {
                    if null && (!external || fail != 0) {
                        continue;
                    }
                    REC.set(Recorder {
                        fail,
                        null,
                        ..Default::default()
                    });
                    let log = Arc::new(Diagnostics(Mutex::new(messages.clone())));
                    let result =
                        Instance::create(validation, external.then_some(&Provider), log.clone());
                    let mut q = vec![1, validation as u64, external as u64, 99, 99, 0, 99];
                    q.resize(18, 0);
                    match result {
                        Err(e) => {
                            let op = if e == "runtime returned a null Vulkan instance" {
                                92
                            } else if e.starts_with("create Vulkan diagnostics:") {
                                93
                            } else if e == "provider failure"
                                || e.starts_with("create Vulkan instance:")
                            {
                                91
                            } else {
                                panic!("{e}")
                            };
                            emit(op, vec![(3, 0), (4, 0), (5, 0), (6, (op == 93) as u64)]);
                            run(out, &mut q, take());
                        }
                        Ok(raw) => {
                            emit(
                                90,
                                vec![
                                    (2, raw.external as u64),
                                    (3, raw.raw.0),
                                    (4, raw.messenger.as_raw()),
                                    (5, 1),
                                    (6, 0),
                                ],
                            );
                            run(out, &mut q, take());
                            q[0] = 2;
                            drop(raw);
                            emit(94, vec![(3, 0), (4, 0), (5, 0)]);
                            run(out, &mut q, take());
                            if !validation && !external {
                                let kept = log.0.lock().unwrap();
                                for text in &messages {
                                    let mut m = vec![3, 0, 0, text.len() as u64, 99];
                                    for bytes in text.as_bytes().chunks(8) {
                                        let mut w = [0; 8];
                                        w[..bytes.len()].copy_from_slice(bytes);
                                        m.push(u64::from_le_bytes(w))
                                    }
                                    m.resize(m.len().max(18), 0);
                                    run(
                                        out,
                                        &mut m,
                                        vec![Event(
                                            90,
                                            vec![(4, kept.contains(text) as u64)],
                                            0,
                                            0,
                                            0,
                                        )],
                                    )
                                }
                            }
                        }
                    }
                    assert_eq!(Arc::strong_count(&log), 1);
                }
            }
        }
    }
}
