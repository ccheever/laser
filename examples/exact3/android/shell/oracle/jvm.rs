// Exercise the original JNI-facing code with deterministic method completions.
// The separate JVM tests supply real references, fields and exceptions.
#![allow(dead_code, unused_imports, unused_macros)]
extern crate self as jni;
use std::{
    marker::PhantomData,
    sync::{Arc, Mutex},
};
pub mod errors {
    pub type Result<T> = std::result::Result<T, u32>;
}
pub mod strings {
    pub type JNIStr = str;
    pub type JNIString = String;
}
#[macro_export]
macro_rules! jni_str {
    ($s:literal) => {
        $s
    };
}
#[macro_export]
macro_rules! jni_sig {
    ($s:literal) => {
        $s
    };
}
pub mod objects {
    use super::*;
    pub struct JObject<'a>(pub u32, pub Option<String>, pub PhantomData<&'a ()>);
    impl JObject<'_> {
        pub fn null() -> Self {
            Self(0, None, PhantomData)
        }
    }
    impl From<String> for JObject<'_> {
        fn from(s: String) -> Self {
            Self(1, Some(s), PhantomData)
        }
    }
    pub enum JValue<'a> {
        Object(&'a JObject<'a>),
    }
}
use objects::{JObject, JValue};
#[derive(Default, Debug, PartialEq, Eq, Clone)]
struct Log {
    calls: Vec<u32>,
    reason: Option<String>,
    changed: Option<(i64, i32, i32, u32, u64)>,
    insets: Option<([[i32; 4]; 4], u32, u64)>,
}
#[derive(Clone)]
pub struct Env<'a> {
    log: Arc<Mutex<Log>>,
    fail: u32,
    seed: u32,
    life: PhantomData<&'a ()>,
}
impl Env<'_> {
    fn new(fail: u32, seed: u32) -> Self {
        Self {
            log: Default::default(),
            fail,
            seed,
            life: PhantomData,
        }
    }
    fn enter(&self, op: u32) -> errors::Result<()> {
        self.log.lock().unwrap().calls.push(op);
        if op == self.fail {
            Err(op)
        } else {
            Ok(())
        }
    }
    fn global(&self) -> Env<'static> {
        Env {
            log: self.log.clone(),
            fail: self.fail,
            seed: self.seed,
            life: PhantomData,
        }
    }
    fn get_java_vm(&self) -> errors::Result<Env<'static>> {
        self.enter(1)?;
        Ok(self.global())
    }
    fn new_weak_ref(&self, _: JObject<'_>) -> errors::Result<Env<'static>> {
        self.enter(2)?;
        Ok(self.global())
    }
    fn attach_current_thread_for_scope(
        &self,
        f: impl FnOnce(&mut Self) -> errors::Result<()>,
    ) -> errors::Result<()> {
        self.enter(3)?;
        f(&mut self.clone())
    }
    fn upgrade_local(&self, _: &mut Self) -> errors::Result<Option<JObject<'static>>> {
        self.enter(4)?;
        Ok((self.fail != 5).then_some(JObject(self.seed, None, PhantomData)))
    }
    fn new_string(&self, s: impl AsRef<str>) -> errors::Result<String> {
        self.enter(6)?;
        Ok(s.as_ref().to_owned())
    }
    fn call_method(
        &self,
        obj: &JObject<'_>,
        name: &str,
        sig: &str,
        args: &[JValue<'_>],
    ) -> errors::Result<()> {
        assert_eq!(
            (obj.0, name, sig),
            (self.seed, "onNativeStatus", "(Ljava/lang/String;)V")
        );
        let [JValue::Object(s)] = args else {
            panic!("bad call")
        };
        self.log.lock().unwrap().reason = s.1.clone();
        self.enter(7)
    }
    fn get_field(&mut self, obj: &JObject<'_>, name: &str, sig: &str) -> errors::Result<Field> {
        assert_eq!(sig, "I");
        let side = ["left", "top", "right", "bottom"]
            .iter()
            .position(|&s| s == name)
            .unwrap() as u32;
        let slot = 4 * obj.0 + side;
        self.enter(10 + slot)?;
        Ok(Field(
            self.seed.rotate_left(slot).wrapping_add(slot) as i32,
            self.fail == 30 + slot,
        ))
    }
    fn throw(&self, (class, reason): (&str, &str)) -> errors::Result<()> {
        assert_eq!(class, "java/lang/IllegalStateException");
        self.log.lock().unwrap().reason = Some(reason.into());
        self.enter(50)?;
        Err(51)
    }
}
struct Field(i32, bool);
impl Field {
    fn i(self) -> errors::Result<i32> {
        if self.1 {
            Err(46)
        } else {
            Ok(self.0)
        }
    }
}
pub mod boundary {
    pub mod handlers {
        use super::super::*;
        pub type LaunchStatus = Arc<dyn Fn(Result<(), String>) + Send + Sync>;
        pub enum ExtentRefusal {
            Negative,
            UnsupportedExtent,
            Projection,
        }
        pub enum InsetRefusal {
            Negative,
            Projection,
        }
        pub struct Surface<W>(pub Env<'static>, pub u32, pub PhantomData<W>);
        impl<W> Surface<W> {
            pub fn changed(
                &mut self,
                holder: i64,
                w: i32,
                h: i32,
                d: f32,
                t: u64,
            ) -> Result<(), ExtentRefusal> {
                self.0.log.lock().unwrap().changed = Some((holder, w, h, d.to_bits(), t));
                match self.1 % 4 {
                    0 => Ok(()),
                    1 => Err(ExtentRefusal::Negative),
                    2 => Err(ExtentRefusal::UnsupportedExtent),
                    _ => Err(ExtentRefusal::Projection),
                }
            }
            pub fn insets(&mut self, s: [[i32; 4]; 4], d: f32, t: u64) -> Result<(), InsetRefusal> {
                self.0.log.lock().unwrap().insets = Some((s, d.to_bits(), t));
                match self.1 % 3 {
                    0 => Ok(()),
                    1 => Err(InsetRefusal::Negative),
                    _ => Err(InsetRefusal::Projection),
                }
            }
        }
    }
}
mod original {
    pub mod reports {
        include!(concat!(
            env!("RUST_TREE"),
            "/android/shell/src/android/view_reports.rs"
        ));
    }
    pub mod status {
        include!(concat!(
            env!("RUST_TREE"),
            "/android/shell/src/android/status.rs"
        ));
    }
}
mod mixed {
    pub mod reports {
        use crate::ash;
        include!(concat!(env!("ASH_SRC"), "/android/view_reports.rs"));
    }
    pub mod status {
        use crate::ash;
        include!(concat!(env!("ASH_SRC"), "/android/status.rs"));
    }
}
macro_rules! call {
    ($m:ident,$op:expr,$x:expr,$i:expr,$fault:expr) => {{
        let (x, i) = ($x, $i);
        let mut env = Env::new($fault, x);
        let mut surface = boundary::handlers::Surface::<()>(env.clone(), x, PhantomData);
        let d = f32::from_bits(
            [
                0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00001, 1, x, 0x3f800000,
            ][i as usize % 8],
        );
        let t = ((x as u64) << 32) | i as u64;
        let result = match $op {
            0 => $m::reports::changed(&mut env, &mut surface, t as i64, x as i32, !x as i32, d, t),
            1 => $m::reports::insets(
                &mut env,
                &mut surface,
                std::array::from_fn(|j| JObject(j as u32, None, PhantomData)),
                d,
                t,
            ),
            _ => $m::status::report_to(&env, JObject(x, None, PhantomData)).map(|send| {
                send(if x & 1 == 0 {
                    Ok(())
                } else {
                    Err(format!("{x}🦀\0"))
                })
            }),
        };
        let log = env.log.lock().unwrap().clone();
        (result, log)
    }};
}
fn main() {
    // Isolate a shared binding by caller. A refusal in insets cannot
    // establish that changed consumes the same K response.
    let selected = std::env::args().nth(2).map(|s| s.parse::<usize>().unwrap());
    let mut x = 0x349bda87u32;
    let mut counts = [0; 3];
    for i in 0..1_000_000u32 {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        for op in 0..3 {
            if selected.is_some_and(|caller| caller != op) {
                continue;
            }
            let fault = match op {
                0 => {
                    if i % 7 == 1 {
                        50
                    } else {
                        0
                    }
                }
                1 => i % 52,
                _ => i % 9,
            };
            let a = call!(original, op, x, i, fault);
            let b = call!(mixed, op, x, i, fault);
            assert_eq!(a, b, "op={op} input={i} seed={x} fault={fault}");
            counts[op] += 1;
        }
    }
    println!("{counts:?}");
}
mod ash {
    include!(concat!(env!("ASH_ABI"), "/witness.rs"));
}
