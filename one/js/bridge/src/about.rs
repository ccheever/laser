//! What a library says of itself, and its doors.
use crate::Arg;
use serde_json::Value as Json;
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::sync::atomic::AtomicUsize;

unsafe extern "C" {
    fn dlopen(path: *const c_char, how: c_int) -> *mut c_void;
    fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlerror() -> *const c_char;
}

/// A type, as far as JavaScript hears of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    U8, U16, U32, U64, I8, I16, I32, I64, F32, F64, Bool,
    Text,
    Record(&'static Record),
    Sum(&'static Sum),
    List(&'static Kind),
    Array(&'static Kind, usize),
    Held(&'static Class),                                   // a record that JavaScript holds. See held.rs
}

#[derive(Debug)]
pub struct Field {
    pub name: &'static str,
    pub kind: Kind,
    pub at: usize,
    pub usual: (u32, u32),                                  // the quick test for it, which `quick::usual` has
}

#[derive(Debug)]
pub struct Record {
    pub name: &'static str,
    pub size: usize,
    pub fields: Vec<Field>,
    pub names: &'static [&'static str],
    pub gaps: bool,                                         // bytes that no field has, and that have to be zero
    pub plain: bool,                                        // nothing but words of up to 32 bits, floats and booleans, and not too many of them
}

/// One of several cases. If none has parts, the library has just the number of the case.
#[derive(Debug)]
pub struct Sum {
    pub name: &'static str,
    pub size: usize,
    pub flat: bool,
    pub cases: Vec<(&'static str, Vec<Field>)>,
    pub wanted: String,                                     // their names, for whoever wrote another one
}

/// What JavaScript holds of a library, and how one begins and ends.
#[derive(Debug)]
pub struct Class {
    pub name: &'static str,
    pub new_name: &'static str,
    pub size: u32,
    pub make: unsafe extern "C" fn(u32) -> u64,
    pub end: unsafe extern "C" fn(u64),
}

macro_rules! same_place {
    ($($t:ty)*) => { $(impl PartialEq for $t { fn eq(&self, other: &Self) -> bool { std::ptr::eq(self, other) } })* };
}
same_place!(Record Sum Class);

impl Kind {
    pub fn size(self) -> usize {
        match self {
            Kind::U8 | Kind::I8 | Kind::Bool => 1,
            Kind::U16 | Kind::I16 => 2,
            Kind::U32 | Kind::I32 | Kind::F32 => 4,
            Kind::U64 | Kind::I64 | Kind::F64 => 8,
            Kind::Text | Kind::List(_) => 16,               // where it lies, how long it is, and how much room there is
            Kind::Record(r) => r.size,
            Kind::Sum(s) => s.size,
            Kind::Array(k, n) => k.size() * n,
            Kind::Held(_) => 8,
        }
    }
    /// Is there a list in it? Then the library has made memory for it.
    pub fn owns(self) -> bool {
        match self {
            Kind::Text | Kind::List(_) => true,
            Kind::Record(r) => r.fields.iter().any(|f| f.kind.owns()),
            Kind::Sum(s) => s.cases.iter().any(|(_, parts)| parts.iter().any(|f| f.kind.owns())),
            Kind::Array(k, _) => k.owns(),
            _ => false,
        }
    }
    fn word(name: &str) -> Option<Kind> {
        Some(match name {
            "u8" => Kind::U8, "u16" => Kind::U16, "u32" => Kind::U32, "u64" => Kind::U64, "i8" => Kind::I8, "i16" => Kind::I16, "i32" => Kind::I32, "i64" => Kind::I64,
            "f32" => Kind::F32, "f64" => Kind::F64, "bool" => Kind::Bool,
            _ => return None,
        })
    }
}

#[derive(Debug)]
pub struct Param {
    pub name: &'static str,
    pub kind: Kind,
    pub laid: bool,                                         // objects can be read where they lie
    pub edit: bool,                                         // what is handed over may change
    pub columns: bool,                                      // a list of records may be one array for each field
}

pub type Door = unsafe extern "C" fn(*const Arg, *mut u8) -> u32;

#[derive(Debug)]
pub struct Function {
    pub name: &'static str,
    pub takes: Vec<Param>,
    pub gives: Option<Kind>,
    pub flat: Door,
    pub in_place: Option<Door>,
    pub by_columns: Option<Door>,
    pub fails: Option<&'static Sum>,
    pub asks: Vec<usize>,                                   // which functions of JavaScript it may call, by their numbers in the library
    pub plain: bool,                                        // it takes values, and gives one or stops, and there is nothing else to look after
    pub lib: std::sync::OnceLock<&'static Library>,
    pub out_size: usize,
    pub words: &'static Words,
}

/// A function of JavaScript that the library calls.
#[derive(Debug)]
pub struct Ask {
    pub name: &'static str,
    pub takes: Vec<Kind>,
    pub gives: Option<Kind>,
}

/// What a stop says: why, and where.
#[derive(Debug)]
pub struct Words {
    kinds: Vec<String>,
    files: Vec<String>,
}

impl Words {
    pub(crate) fn stop(&self, code: u32) -> String {
        let text = |all: &[String], i: u32| all.get(i as usize).cloned().unwrap_or_default();
        let (why, file, line) = (text(&self.kinds, code >> 24), text(&self.files, code >> 16 & 255), code & 0xffff);
        if line == 0 { format!("stopped: {why}") } else { format!("stopped: {why}, {file}:{line}") }
    }
}

/// It stays as long as the process: JavaScript may hold on to its functions for as long as it likes.
#[derive(Debug)]
pub struct Library {
    pub functions: Vec<Function>,
    pub classes: Vec<&'static Class>,
    pub asks: Vec<Ask>,
    pub(crate) done: unsafe extern "C" fn(),                // whatever the last call gave has been read
    pub shut: Vec<(String, String)>,                        // functions that JavaScript cannot call, and why
    pub(crate) number: AtomicUsize,
}

impl Library {
    pub fn function(&'static self, name: &str) -> Option<&'static Function> {
        self.functions.iter().find(|f| f.name == name)
    }
}

fn keep<T>(x: T) -> &'static T {
    Box::leak(Box::new(x))
}
fn text(x: &Json) -> Result<&'static str, String> {
    Ok(keep(x.as_str().ok_or("a name is missing in what the library says")?.to_string()).as_str())
}
fn rows<'a>(x: &'a Json, name: &str) -> Result<&'a Vec<Json>, String> {
    x[name].as_array().ok_or(format!("the library says nothing about its {name}"))
}

/// Records are read when somebody asks for them, so their order does not matter.
struct Reading<'a> {
    about: &'a Json,
    known: Vec<&'static Record>,
    sums: Vec<&'static Sum>,
    classes: Vec<&'static Class>,
}

impl Reading<'_> {
    fn kind(&mut self, x: &Json) -> Result<Kind, String> {
        if let Some(inner) = x.get("list") {
            return Ok(Kind::List(keep(self.kind(inner)?)));
        }
        if let Some(inner) = x.get("array") {
            return Ok(Kind::Array(keep(self.kind(inner)?), x["n"].as_u64().ok_or("an array has no length")? as usize));
        }
        let name = x.as_str().ok_or("a type is missing in what the library says")?;
        if let Some(k) = Kind::word(name) {
            return Ok(k);
        }
        if let Some(c) = self.classes.iter().find(|c| c.name == name) {
            return Ok(Kind::Held(c));
        }
        if !self.about["sums"][name].is_null() {
            return self.sum(name).map(Kind::Sum);
        }
        if !self.about["records"][name].is_null() { self.record(name).map(Kind::Record) } else if name == "text" { Ok(Kind::Text) } else { Err(format!("nobody knows what a {name} is")) }
    }
    fn parts(&mut self, all: &Json, whole: &str, size: usize) -> Result<Vec<Field>, String> {
        let mut fields = vec![];
        for f in all.as_array().ok_or(format!("the library does not say what is in a {whole}"))? {
            let kind = self.kind(&f["type"])?;
            fields.push(Field { name: text(&f["name"])?, kind, usual: crate::quick::usual(kind), at: f["at"].as_u64().ok_or("a field has no place")? as usize });
        }
        if fields.iter().any(|f| f.at + f.kind.size() > size) {
            return Err(format!("a field of {whole} lies outside of it"));
        }
        Ok(fields)
    }
    fn sum(&mut self, name: &str) -> Result<&'static Sum, String> {
        if let Some(s) = self.sums.iter().find(|s| s.name == name) {
            return Ok(s);
        }
        let about = &self.about["sums"][name];
        let size = about["size"].as_u64().map(|n| n as usize);
        let mut cases = vec![];
        for k in rows(about, "cases")? {
            cases.push(match size {
                None => (text(k)?, vec![]),
                Some(size) => (text(&k["name"])?, self.parts(&k["parts"], name, size)?),
            });
        }
        let names: Vec<_> = cases.iter().map(|(n, _)| format!("'{n}'")).collect();
        let wanted = match names.split_last() {
            Some((last, most)) if !most.is_empty() => format!("{} or {last}", most.join(", ")),
            _ => names.concat(),
        };
        self.sums.push(keep(Sum { name: keep(name.to_string()), size: size.unwrap_or(4), flat: size.is_none(), cases, wanted }));
        Ok(self.sums[self.sums.len() - 1])
    }
    fn record(&mut self, name: &str) -> Result<&'static Record, String> {
        if let Some(r) = self.known.iter().find(|r| r.name == name) {
            return Ok(r);
        }
        let about = &self.about["records"][name];
        let size = about["size"].as_u64().ok_or("a record has no size")? as usize;
        let fields = self.parts(&about["fields"], name, size)?;
        let simple = |k: Kind| crate::quick::typed(k).is_some_and(|_| !matches!(k, Kind::U64 | Kind::I64)) || k == Kind::Bool;
        let made = Record {
            name: keep(name.to_string()),
            size,
            names: keep(fields.iter().map(|f| f.name).collect::<Vec<_>>()),
            gaps: about["gaps"].as_bool().unwrap_or(true),
            plain: fields.iter().all(|f| simple(f.kind)) && (1..=crate::quick::FIELDS).contains(&fields.len()),
            fields,
        };
        self.known.push(keep(made));
        Ok(self.known[self.known.len() - 1])
    }
}

/// Load a library that `laser.py build --js` made.
pub fn load(path: &str) -> Result<&'static Library, String> {
    let name = CString::new(path).map_err(|_| "a path has no zero in it")?;
    let lib = unsafe { dlopen(name.as_ptr(), 2) };
    if lib.is_null() {
        return Err(unsafe { CStr::from_ptr(dlerror()) }.to_string_lossy().into_owned());
    }
    let find = |n: &str| Some(unsafe { dlsym(lib, CString::new(n).ok()?.as_ptr()) }).filter(|p| !p.is_null());
    let about = find("js_about").ok_or(format!("{path} was not built with --js"))?;
    let about: Json = serde_json::from_slice(unsafe { CStr::from_ptr(about as *const c_char) }.to_bytes()).map_err(|e| e.to_string())?;
    if about["form"].as_u64() != Some(2) {
        return Err(format!("{path} was built for another version of this bridge"));
    }
    let words = |n: &str| -> Result<Vec<String>, String> { Ok(rows(&about, n)?.iter().filter_map(|x| x.as_str().map(String::from)).collect()) };
    let shut = rows(&about, "shut")?.iter().map(|x| (x["name"].as_str().unwrap_or("").into(), x["why"].as_str().unwrap_or("").into())).collect();
    let words = keep(Words { kinds: words("kinds")?, files: words("files")? });
    let mut functions = vec![];
    let in_place = crate::quick::knows(&about["heap"]);      // if Ibex's heap is another one by now, everything is written out
    let need = |n: &str| find(n).ok_or(format!("{path} has no {n}"));
    let (make, end, done) = unsafe {
        (std::mem::transmute::<*mut c_void, unsafe extern "C" fn(u32) -> u64>(need("js_new")?), std::mem::transmute::<*mut c_void, unsafe extern "C" fn(u64)>(need("js_end")?),
            std::mem::transmute::<*mut c_void, unsafe extern "C" fn()>(need("js_done")?))
    };
    unsafe { (need("js_ask")? as *mut crate::asks::Ask).write(crate::asks::ask) };
    let mut reading = Reading { about: &about, known: vec![], sums: vec![], classes: vec![] };
    for (name, r) in about["records"].as_object().ok_or("the library says nothing about its records")?.iter().filter(|(_, r)| r["held"].as_bool() == Some(true)) {
        reading.classes.push(keep(Class { name: keep(name.clone()), new_name: keep(format!("$new_{name}")), size: r["size"].as_u64().ok_or("a record has no size")? as u32, make, end }));
    }
    let mut asks = vec![];
    for a in rows(&about, "asks")? {
        let mut takes = vec![];
        for p in rows(a, "takes")? {
            takes.push(reading.kind(&p["type"])?);
        }
        asks.push(Ask { name: text(&a["name"])?, takes, gives: if a["gives"].is_null() { None } else { Some(reading.kind(&a["gives"])?) } });
    }
    for f in rows(&about, "functions")? {
        let name = text(&f["name"])?;
        let door = |form: &str| find(&format!("{form}_{name}")).map(|p| unsafe { std::mem::transmute::<*mut c_void, Door>(p) }).ok_or(format!("{path} has no {form} for {name}"));
        let mut takes = vec![];
        let is = |p: &Json, what: &str| p[what].as_bool() == Some(true);
        for p in rows(f, "takes")? {
            takes.push(Param { name: text(&p["name"])?, kind: reading.kind(&p["type"])?, laid: in_place && is(p, "laid"), edit: is(p, "edit"), columns: is(p, "columns") });
        }
        let gives = if f["gives"].is_null() { None } else { Some(reading.kind(&f["gives"])?) };
        let fails = if f["fails"].is_null() { None } else { Some(reading.sum(f["fails"].as_str().unwrap_or(""))?) };
        let mut mine = vec![];
        for n in f["asks"].as_array().into_iter().flatten() {
            mine.push(asks.iter().position(|a| Some(a.name) == n.as_str()).ok_or("a function asks for one that nobody knows")?);
        }
        let laid = takes.iter().any(|p| p.laid);
        let held = |k| matches!(k, Kind::Held(_));
        let plain = mine.is_empty() && fails.is_none() && !gives.is_some_and(|k| k.owns() || held(k)) && takes.iter().all(|p| !p.edit && !held(p.kind));
        functions.push(Function {
            name, takes, gives, fails, words,
            plain,
            asks: mine,
            lib: std::sync::OnceLock::new(),
            flat: door("jscall")?,
            in_place: if laid { Some(door("jslaid")?) } else { None },
            by_columns: if is(f, "cols") { Some(door("jscols")?) } else { None },
            out_size: gives.map_or(8, |k| k.size().max(8)),
        });
    }
    let lib: &'static Library = keep(Library { functions, classes: reading.classes, asks, done, shut, number: AtomicUsize::new(usize::MAX) });
    for f in &lib.functions {
        let _ = f.lib.set(lib);
    }
    Ok(lib)
}
