use super::V;
use exact_plan::Opcode;
use std::cell::RefCell;
use vm_extract::machine::{Host, Instruction, Trap, Val};

pub struct H {
    pub code: Vec<Instruction>,
    pub fail: &'static str,
    pub log: RefCell<Vec<String>>,
    pub credit: usize,
    pub quiet: bool,
    pub slot: V,
}
impl H {
    pub fn new(code: Vec<Instruction>, fail: &'static str) -> Self {
        Self {
            code,
            fail,
            log: RefCell::default(),
            credit: 9,
            quiet: false,
            slot: V::Unit,
        }
    }
    fn note(&self, event: impl std::fmt::Debug) {
        if !self.quiet {
            self.log.borrow_mut().push(format!("{event:?}"))
        }
    }
    fn read(&self, name: &str, i: u64, pc: usize) -> Result<V, Trap> {
        self.note((name, i, pc));
        if self.fail == name {
            return Err(Trap::Pending { pc });
        }
        Ok(V::number(i as f64))
    }
    fn build(&self, name: &str, vs: Vec<V>, pc: usize) -> Result<V, Trap> {
        self.note((name, &vs, pc));
        if self.fail == name {
            return Err(Trap::ValueTooLarge { pc });
        }
        Ok(V::Record(vs))
    }
}
impl Host<V> for H {
    type Extent = u32;
    fn fetch(&mut self, pos: usize) -> Result<Option<(Instruction, usize)>, Trap> {
        self.note(("fetch", pos));
        if self.fail == "fetch" {
            return Err(Trap::Malformed { pc: pos });
        }
        if self.fail == "wide" {
            let offset = pos.wrapping_sub(1usize << 32);
            return Ok(self.code.get(offset).copied().map(|i| (i, pos + 1)));
        }
        Ok(self.code.get(pos).copied().map(|i| (i, pos + 1)))
    }
    fn code_len(&self) -> usize {
        self.note("len");
        self.code.len() + if self.fail == "wide" { 1usize << 32 } else { 0 }
    }
    fn string(&self, i: u64, pc: usize) -> Result<V, Trap> {
        self.read("str", i, pc)?;
        Ok(V::S(format!("s{i}")))
    }
    fn load_slot(&self, i: u64, pc: usize) -> Result<V, Trap> {
        self.read("slot", i, pc)?;
        Ok(self.slot.clone())
    }
    fn load_derive(&mut self, i: u64, pc: usize) -> Result<V, Trap> {
        self.read("derive", i, pc)
    }
    fn load_resource(&mut self, i: u64, pc: usize) -> Result<V, Trap> {
        self.read("resource", i, pc)
    }
    fn load_param(&self, i: u64, pc: usize) -> Result<V, Trap> {
        self.read("param", i, pc).map_err(|_| Trap::BadParam {
            pc,
            index: i as u16,
        })
    }
    fn load_frame(&self, op: Opcode, d: u64, pc: usize) -> Result<V, Trap> {
        self.note(op);
        self.read("frame", d, pc)
    }
    fn resource_flag(&self, op: Opcode, i: u64, pc: usize) -> Result<bool, Trap> {
        self.note(op);
        self.read("flag", i, pc)?;
        Ok(i == 1)
    }
    fn resource_failure(&mut self, i: u64, pc: usize) -> Result<V, Trap> {
        self.read("failure", i, pc)
    }
    fn mutation_failure(&mut self, i: u64, pc: usize) -> Result<V, Trap> {
        self.read("mutation", i, pc)
    }
    fn mutation_failed(&self, i: u64) -> bool {
        self.note(("failed", i));
        i == 0
    }
    fn pending_mutation(&self, i: u64) -> bool {
        self.note(("pending", i));
        i != 0
    }
    fn some(&mut self, v: V, pc: usize) -> Result<V, Trap> {
        self.note(("some", &v, pc));
        if self.fail == "some" {
            return Err(Trap::ValueTooDeep { pc });
        }
        Ok(V::Some(Box::new(v)))
    }
    fn list(&mut self, vs: Vec<V>, pc: usize) -> Result<V, Trap> {
        self.note(("list", &vs, pc));
        if self.fail == "list" {
            return Err(Trap::ValueTooLarge { pc });
        }
        Ok(V::List(vs))
    }
    fn record_len(&self, i: u64, pc: usize) -> Result<usize, Trap> {
        self.read("record_len", i, pc)?;
        Ok(i as usize)
    }
    fn record(&mut self, i: u64, vs: Vec<V>, pc: usize) -> Result<V, Trap> {
        self.note(i);
        self.build("record", vs, pc)
    }
    fn native_props(&mut self, vs: Vec<V>, pc: usize) -> Result<V, Trap> {
        self.build("props", vs, pc)
    }
    fn arity(&self, i: u64, pc: usize) -> Result<usize, Trap> {
        self.read("arity", i, pc)?;
        Ok(i as usize)
    }
    fn call(&mut self, i: u64, vs: &[V], at: usize, pc: usize) -> Result<V, Trap> {
        self.note(("call", i, vs, at, pc));
        match self.fail {
            "range" => Err(Trap::RangeCount {
                pc,
                non_finite: true,
            }),
            "path" => Err(Trap::PathParameter { pc }),
            "depth" => Err(Trap::CallDepth { pc }),
            "limit" => Err(Trap::CallLimit { pc }),
            "missing" => Err(Trap::MissingCapability {
                pc,
                capability: "demo",
            }),
            _ => Ok(V::List(vs[at..].to_vec())),
        }
    }
    fn may_write(&self, i: u64) -> bool {
        self.note(("may", i));
        i == 1
    }
    fn store(&mut self, i: u64, v: V, pc: usize) -> Result<(), Trap> {
        self.read("store", i, pc)?;
        self.slot = v;
        Ok(())
    }
    fn command(&mut self, n: u64, vs: Vec<V>) {
        self.note(("command", n, vs))
    }
    fn mutation_slot(&self, i: u64, pc: usize) -> Result<u64, Trap> {
        self.read("mslot", i, pc)?;
        Ok(i.wrapping_sub(1))
    }
    fn send(&mut self, m: u64, source: u64, vs: Vec<V>) {
        self.note(("send", m, source, vs))
    }
    fn refresh(&mut self, i: u64) {
        self.note(("refresh", i))
    }
    fn steps(&mut self, n: usize, pc: usize) -> Result<(), Trap> {
        self.note(("steps", n, pc));
        self.credit = self
            .credit
            .checked_sub(n)
            .ok_or(Trap::IterationLimit { pc })?;
        Ok(())
    }
    fn extent(&self) -> u32 {
        self.note("extent");
        11
    }
    fn kept(&mut self, e: u32, v: &V, pc: usize) -> Result<u32, Trap> {
        self.note(("kept", e, v, pc));
        if self.fail == "kept" {
            return Err(Trap::ValueTooLarge { pc });
        }
        Ok(e + 3)
    }
    fn collected(&mut self, vs: Vec<V>, e: u32) -> V {
        self.note(("collected", &vs, e));
        V::List(vs)
    }
}
