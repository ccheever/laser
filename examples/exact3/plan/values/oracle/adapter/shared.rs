//! Immutable Rust loans over a persistent K store. The generated Session
//! is thread-affine. Serialize requests to its thread so Str stays Send+Sync.
#![allow(missing_docs)]
use crate::Value;
use core::{
    borrow::Borrow,
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
    ops::Deref,
};
use plan_values_k::{self as k, host::Session};
use std::rc::Rc;
use std::sync::{mpsc, Arc, Mutex, Weak};

type Request = Box<dyn FnOnce(&mut Session) + Send>;
struct Route(mpsc::Sender<Request>);
impl Route {
    fn connect() -> Arc<Self> {
        static LIVE: Mutex<Weak<Route>> = Mutex::new(Weak::new());
        let mut weak = LIVE.lock().unwrap();
        if let Some(route) = weak.upgrade() {
            return route;
        }
        let (tx, rx) = mpsc::channel::<Request>();
        std::thread::spawn(move || {
            let mut owner = Session::new(1).unwrap();
            owner.create(0).unwrap();
            for call in rx {
                call(&mut owner);
            }
            owner.destroy(0).unwrap();
        });
        let route = Arc::new(Route(tx));
        *weak = Arc::downgrade(&route);
        route
    }
    fn call<T: Send + 'static>(
        &self,
        request: impl FnOnce(&mut Session) -> T + Send + 'static,
    ) -> T {
        let (tx, rx) = mpsc::channel();
        self.0
            .send(Box::new(move |s| {
                let _ = tx.send(request(s));
            }))
            .unwrap();
        rx.recv().unwrap()
    }
}
thread_local! {static ROUTE:Arc<Route>=Route::connect();}

struct View<T> {
    route: Arc<Route>,
    key: u64,
    len: u32,
    data: T,
}
impl<T> View<T> {
    fn publish(items: bool, input: Vec<u8>, project: impl FnOnce(Vec<u8>) -> T) -> Self {
        let route = ROUTE.with(Arc::clone);
        let (key, len, bytes) = route.call(move |s| {
            let mut bytes = vec![0; if items { 0 } else { input.len() }];
            let key = s.publish(0, items, &input, &mut bytes).unwrap();
            assert_ne!(key, u64::MAX);
            let len = s.held(0, items, key, 3).unwrap();
            (key, u32::try_from(len).unwrap(), bytes)
        });
        Self {
            route,
            key,
            len,
            data: project(bytes),
        }
    }
    fn held(&self, items: bool, action: u32) -> u64 {
        let key = self.key;
        self.route
            .call(move |s| s.held(0, items, key, action).unwrap())
    }
    fn cmp(&self, items: bool, b: &Self) -> Ordering {
        let (l, r) = (self.key, b.key);
        self.route
            .call(move |s| s.compare(0, items, l, r).unwrap())
            .cmp(&0)
    }
    fn end(&self, n: usize) -> usize {
        k::plan_values_window(self.len, n.try_into().unwrap()).unwrap() as usize
    }
}

pub struct Str(Arc<View<String>>);
pub struct Items(Rc<View<Vec<Value>>>);
macro_rules! project {
    ($ty:ident,$items:expr) => {
        impl $ty {
            pub fn ptr_eq(a: &Self, b: &Self) -> bool {
                k::plan_values_ptr($items, a.0.key, b.0.key).unwrap()
            }
            pub fn addr(&self) -> usize {
                k::plan_values_address($items, self.0.key).unwrap() as usize
            }
            pub fn strong_count(this: &Self) -> usize {
                usize::try_from(this.0.held($items, 2)).unwrap()
            }
        }
        impl Clone for $ty {
            fn clone(&self) -> Self {
                assert_eq!(self.0.held($items, 0), 1);
                Self(self.0.clone())
            }
        }
        impl Drop for $ty {
            fn drop(&mut self) {
                assert_eq!(self.0.held($items, 1), 1)
            }
        }
        impl PartialEq for $ty {
            fn eq(&self, b: &Self) -> bool {
                self.0.cmp($items, &b.0) == Ordering::Equal
            }
        }
    };
}
project!(Str, false);
project!(Items, true);

impl Str {
    pub(crate) fn key(&self) -> u64 {
        self.0.key
    }
    pub fn as_str(&self) -> &str {
        &self.0.data[..self.0.end(self.0.data.len())]
    }
}
impl From<String> for Str {
    fn from(s: String) -> Self {
        Self(Arc::new(View::publish(false, s.into_bytes(), |v| {
            String::from_utf8(v).unwrap()
        })))
    }
}
impl From<&str> for Str {
    fn from(s: &str) -> Self {
        String::from(s).into()
    }
}
impl Default for Str {
    fn default() -> Self {
        Self::from("")
    }
}
impl Deref for Str {
    type Target = str;
    fn deref(&self) -> &str {
        self.as_str()
    }
}
impl AsRef<str> for Str {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
impl Borrow<str> for Str {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}
impl Eq for Str {}
impl Ord for Str {
    fn cmp(&self, b: &Self) -> Ordering {
        self.0.cmp(false, &b.0)
    }
}
impl PartialOrd for Str {
    fn partial_cmp(&self, b: &Self) -> Option<Ordering> {
        Some(self.cmp(b))
    }
}
impl PartialEq<str> for Str {
    fn eq(&self, b: &str) -> bool {
        k::plan_values_compare_bytes(self.as_bytes(), b.as_bytes()).unwrap() == 0
    }
}
impl Hash for Str {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.as_str().hash(h)
    }
}
impl exact_num::Piece for Str {
    fn push_to(&self, out: &mut String) {
        out.push_str(self.as_str())
    }
}
impl fmt::Display for Str {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}
impl fmt::Debug for Str {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::value::shared_debug(&Value::str(self.as_str()), true, f)
    }
}

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct HeapStr(pub(crate) Str);
impl fmt::Debug for HeapStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

#[derive(Clone, Copy)]
pub struct InlineStr {
    len: u8,
    bytes: [u8; 14],
}
impl InlineStr {
    pub const CAP: usize = 14;
    pub(crate) fn new(s: &str) -> Option<Self> {
        let mut bytes = [0; Self::CAP];
        let id = k::plan_values_inline_abi(s.as_bytes(), &mut bytes).unwrap();
        (id != 0).then(|| Self {
            len: u8::try_from(s.len()).unwrap(),
            bytes,
        })
    }
    pub(crate) fn len(&self) -> usize {
        k::plan_values_window(self.len.into(), 14).unwrap() as usize
    }
    pub(crate) fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len()]).unwrap()
    }
}
impl PartialEq for InlineStr {
    fn eq(&self, b: &Self) -> bool {
        k::plan_values_compare_bytes(self.as_str().as_bytes(), b.as_str().as_bytes()).unwrap() == 0
    }
}
impl Eq for InlineStr {}
impl Hash for InlineStr {
    fn hash<H: Hasher>(&self, h: &mut H) {
        u8::try_from(self.len()).unwrap().hash(h);
        self.bytes.hash(h)
    }
}
impl fmt::Debug for InlineStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::value::shared_debug(&Value::InlineStr(*self), true, f)
    }
}

impl Items {
    pub fn as_slice(&self) -> &[Value] {
        &self.0.data[..self.0.end(self.0.data.len())]
    }
}
impl Deref for Items {
    type Target = [Value];
    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}
impl AsRef<[Value]> for Items {
    fn as_ref(&self) -> &[Value] {
        self.as_slice()
    }
}
impl Borrow<[Value]> for Items {
    fn borrow(&self) -> &[Value] {
        self.as_slice()
    }
}
impl Default for Items {
    fn default() -> Self {
        Self::from(Vec::new())
    }
}
impl fmt::Debug for Items {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::value::shared_debug(&Value::List(self.clone()), false, f)
    }
}
impl From<Vec<Value>> for Items {
    fn from(values: Vec<Value>) -> Self {
        let input = crate::value::tx::items(&values);
        Self(Rc::new(View::publish(true, input, |_| values)))
    }
}
impl<const N: usize> From<[Value; N]> for Items {
    fn from(v: [Value; N]) -> Self {
        v.into_iter().collect()
    }
}
impl<'a> From<std::vec::Drain<'a, Value>> for Items {
    fn from(v: std::vec::Drain<'a, Value>) -> Self {
        v.collect()
    }
}
impl From<&[Value]> for Items {
    fn from(v: &[Value]) -> Self {
        v.iter().cloned().collect()
    }
}
impl FromIterator<Value> for Items {
    fn from_iter<I: IntoIterator<Item = Value>>(i: I) -> Self {
        Self::from(i.into_iter().collect::<Vec<_>>())
    }
}
impl<'a> IntoIterator for &'a Items {
    type Item = &'a Value;
    type IntoIter = core::slice::Iter<'a, Value>;
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}
