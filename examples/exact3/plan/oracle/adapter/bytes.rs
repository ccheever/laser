//! Native adapter for the K byte codec.
#![allow(missing_docs)]
use crate::PlanError;
use alloc::{string::String, vec, vec::Vec};
use core::{cell::RefCell, fmt};
use plan_k_bindings::{host::Session, plan_bridge_read, plan_bridge_string};

pub const MAX_COUNT: usize = 1 << 26;
pub const RESERVE: usize = 1024;

#[derive(Debug, Clone)]
pub struct Reader<'a> {
    bytes: &'a [u8],
    pub(super) pos: u32,
}

pub(super) fn error(tag: u64, x: u64, y: u64) -> PlanError {
    match tag {
        1 => PlanError::Truncated {
            needed: x as usize,
            available: y as usize,
        },
        10 => PlanError::BadCount(x as u32),
        11 => PlanError::BadUtf8,
        _ => panic!("K refusal {tag} ({x}, {y})"),
    }
}

impl<'a> Reader<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn call(&self, op: u32, n: usize, each: usize, sticky: bool, prior: bool) -> [u64; 6] {
        let mut t = [0; 6];
        assert!(plan_bridge_read(
            self.bytes,
            self.pos,
            op,
            n as u64,
            each as u64,
            sticky,
            prior,
            &mut t
        )
        .unwrap());
        t
    }
    fn query(&self, op: u32, n: usize, each: usize) -> usize {
        self.call(op, n, each, false, false)[4] as usize
    }
    fn read(&mut self, op: u32, n: usize) -> Result<[u64; 6], PlanError> {
        let t = self.call(op, n, 0, false, false);
        self.pos = t[0] as u32;
        if t[1] == 0 {
            Ok(t)
        } else {
            Err(error(t[1], t[2], t[3]))
        }
    }
    pub fn position(&self) -> usize {
        self.query(0, 0, 0)
    }
    pub fn remaining(&self) -> usize {
        self.query(1, 0, 0)
    }
    pub fn reserve(&self, n: usize, each: usize) -> usize {
        self.query(2, n, each)
    }
    pub fn is_empty(&self) -> bool {
        self.query(3, 0, 0) != 0
    }
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], PlanError> {
        let t = self.read(4, n)?;
        Ok(&self.bytes[t[4] as usize..t[0] as usize])
    }
    pub fn count(&mut self) -> Result<usize, PlanError> {
        Ok(self.read(5, 0)?[4] as usize)
    }
    pub fn peek(&self) -> Option<u8> {
        self.query(6, 0, 0).try_into().ok()
    }
    pub fn u8(&mut self) -> Result<u8, PlanError> {
        Ok(self.read(7, 0)?[4] as u8)
    }
    pub fn u16(&mut self) -> Result<u16, PlanError> {
        Ok(self.read(8, 0)?[4] as u16)
    }
    pub fn u32(&mut self) -> Result<u32, PlanError> {
        Ok(self.read(9, 0)?[4] as u32)
    }
    pub fn i32(&mut self) -> Result<i32, PlanError> {
        Ok(self.read(10, 0)?[4] as i32)
    }
    pub fn u64(&mut self) -> Result<u64, PlanError> {
        Ok(self.read(11, 0)?[4])
    }
    pub fn f64(&mut self) -> Result<f64, PlanError> {
        Ok(f64::from_bits(self.read(12, 0)?[4]))
    }
    pub fn str(&mut self) -> Result<&'a str, PlanError> {
        let t = self.read(13, 0)?;
        Ok(core::str::from_utf8(&self.bytes[t[4] as usize..t[0] as usize]).unwrap())
    }
    pub fn string(&mut self) -> Result<String, PlanError> {
        let start = self.pos;
        let t = self.read(13, 0)?;
        let mut bytes = vec![0; t[5] as usize];
        assert!(plan_bridge_string(self.bytes, start, &mut bytes).unwrap());
        Ok(String::from_utf8(bytes).unwrap())
    }
}

#[derive(Debug)]
pub struct Sticky<'a> {
    r: Reader<'a>,
    error: Option<PlanError>,
}

impl<'a> Sticky<'a> {
    pub fn new(r: Reader<'a>) -> Self {
        Self { r, error: None }
    }
    fn read(&mut self, op: u32, explicit: Option<PlanError>) -> u64 {
        let t = self.r.call(op, 0, 0, true, self.error.is_some());
        self.r.pos = t[0] as u32;
        match t[1] {
            0 | 100 => (),
            101 => self.error = explicit,
            tag => self.error = Some(error(tag, t[2], t[3])),
        }
        t[4]
    }
    pub fn failed(&self) -> bool {
        self.r.call(14, 0, 0, true, self.error.is_some())[4] != 0
    }
    pub fn fail<T>(&mut self, error: PlanError, placeholder: T) -> T {
        self.read(15, Some(error));
        placeholder
    }
    pub fn position(&self) -> usize {
        self.r.position()
    }
    pub fn reserve(&self, n: usize, each: usize) -> usize {
        self.r.reserve(n, each)
    }
    pub fn count(&mut self) -> usize {
        self.read(5, None) as usize
    }
    pub fn u8(&mut self) -> u8 {
        self.read(7, None) as u8
    }
    pub fn u16(&mut self) -> u16 {
        self.read(8, None) as u16
    }
    pub fn u32(&mut self) -> u32 {
        self.read(9, None) as u32
    }
    pub fn i32(&mut self) -> i32 {
        self.read(10, None) as i32
    }
    pub fn f64(&mut self) -> f64 {
        f64::from_bits(self.read(12, None))
    }
    pub fn finish(mut self) -> Result<Reader<'a>, PlanError> {
        self.read(16, None);
        self.error.map_or(Ok(self.r), Err)
    }
}

pub(super) fn session() -> Session {
    let mut s = Session::new(1).unwrap();
    s.create(0).unwrap();
    s
}
pub struct Writer(RefCell<Session>);

impl Default for Writer {
    fn default() -> Self {
        Self(RefCell::new(session()))
    }
}
impl Clone for Writer {
    fn clone(&self) -> Self {
        let mut copy = Self::default();
        copy.bytes(&self.transfer(false));
        copy
    }
}
impl fmt::Debug for Writer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Writer")
            .field("buf", &self.transfer(false))
            .finish()
    }
}
impl Writer {
    fn transfer(&self, consume: bool) -> Vec<u8> {
        let mut output = vec![0; self.len()];
        assert!(self
            .0
            .borrow_mut()
            .extract(0, &mut output, consume)
            .unwrap());
        output
    }
    pub fn into_vec(self) -> Vec<u8> {
        self.transfer(true)
    }
    pub fn len(&self) -> usize {
        self.0.borrow_mut().size(0).unwrap() as usize
    }
    pub fn is_empty(&self) -> bool {
        self.0.borrow_mut().empty(0).unwrap()
    }
    pub fn bytes(&mut self, b: &[u8]) {
        assert!(self.0.get_mut().write(0, b, false).unwrap());
    }
    pub fn string(&mut self, s: &str) {
        assert!(self.0.get_mut().write(0, s.as_bytes(), true).unwrap());
    }
    fn append(&mut self, op: u32, v: u64) {
        assert!(self.0.get_mut().append(0, op, v).unwrap());
        static FIRST: std::sync::Once = std::sync::Once::new();
        FIRST.call_once(|| eprintln!("K adapter called: writer"));
    }
    pub fn u8(&mut self, v: u8) {
        self.append(1, v.into());
    }
    pub fn u16(&mut self, v: u16) {
        self.append(2, v.into());
    }
    pub fn u32(&mut self, v: u32) {
        self.append(3, v.into());
    }
    pub fn i32(&mut self, v: i32) {
        self.append(4, v as u64);
    }
    pub fn u64(&mut self, v: u64) {
        self.append(5, v);
    }
    pub fn f64(&mut self, v: f64) {
        self.append(6, v.to_bits());
    }
}
