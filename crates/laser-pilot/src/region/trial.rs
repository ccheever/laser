//! @ref LLP 0046.044#a-bounded-hardware-trial — static differential
//! test only. This module neither builds nor selects an implementation.
mod assembly;
mod calls;
pub use calls::CallerSample;
pub(crate) use calls::Calls;
mod credit;
mod direct;
mod expected;
use super::{Op, Region, Result, Source, Width};
use std::fmt::Write;

#[derive(Clone, Copy)]
struct Address {
    arg: usize,
    base: usize,
}

#[derive(Default)]
pub(super) struct Capture {
    pub input: Vec<u8>,
    pub trace: Vec<u64>,
    pub expected: Vec<u8>,
}

pub struct Trial {
    pub field_plan: Option<laser_ir::columns::Plan>,
    pub assembly: String,
    pub driver: String,
    pub words: Vec<u32>,
    pub guards: usize,
    pub branches: usize,
}

pub struct Sample {
    pub bytes: Vec<u8>,
    pub steps: usize,
    pub oracle: bool,
}
pub const LIMIT: u64 = 10_000_000;
// @ref LLP 0046.044.003#limit-revision — termination coverage only.
pub const MAX_STATIC_STEPS: u64 = 1 << 42;

impl Region<'_> {
    fn address(&self, pc: usize) -> Result<Option<Address>> {
        let site = &self.report.instructions[pc];
        let error = || format!("no unambiguous permitted view for +{}", pc * 4);
        let base = match self.code[pc].op {
            Op::Memory(m) => {
                let arg = site.origin.ok_or_else(error)?;
                let p = &self.params[arg];
                let mem = site.memory.as_ref().ok_or_else(error)?;
                if (!m.load && !p.edit) || mem.view.as_ref() != Some(&p.name) || !p.slice {
                    return Err(error());
                }
                m.base
            }
            Op::Add(_, a, ..) | Op::AddImm(_, a, ..) => a,
            _ => return Ok(None),
        };
        Ok(site.origin.map(|arg| Address { arg, base }))
    }

    /// A fixture is usable only after comparison to K and to any
    /// supplied independent expectation. No application pointers enter it.
    pub fn trial_sample(&mut self, line: &str) -> Result<Sample> {
        self.standalone()?;
        let mut c = Capture::default();
        let oracle = self.compare_inner(line, LIMIT, LIMIT, Some(&mut c))?;
        let steps = c.trace.len();
        let mut bytes = (steps as u64).to_le_bytes().to_vec();
        bytes.extend_from_slice(&c.input);
        for event in c.trace {
            bytes.extend_from_slice(&event.to_le_bytes());
        }
        bytes.extend_from_slice(&c.expected);
        Ok(Sample {
            steps,
            oracle,
            bytes,
        })
    }

    pub fn arm64_trial(&self) -> Result<Trial> {
        self.render(None)
    }

    /// Numeric proposal for a separate, unchanged test body. The caller
    /// must first run the guarded control, then verify the certificate.
    pub fn exact_candidate(&self) -> Result<(String, Trial)> {
        self.exact_candidate_with_limit(LIMIT)
    }

    /// Only the ceiling on the certified time inequality changes.
    /// The guarded trace and portable fuel allowances stay fixed.
    pub fn exact_candidate_with_limit(&self, limit: u64) -> Result<(String, Trial)> {
        if !(1..=MAX_STATIC_STEPS).contains(&limit) {
            return Err("static step limit out of range".into());
        }
        let (proof, guard) = credit::propose(self, limit)?;
        Ok((proof, self.render(Some(guard))?))
    }

    fn render(&self, guard: Option<String>) -> Result<Trial> {
        self.render_for(guard, None, false)
    }

    fn render_for(
        &self,
        guard: Option<String>,
        caller: Option<&str>,
        registers: bool,
    ) -> Result<Trial> {
        if self.calls.is_some() && caller.is_none() {
            return Err("private procedures require an exact caller".into());
        }
        if caller.is_none() {
            self.standalone()?;
        }
        let exact = guard.is_some();
        if !self.report.diagnostics.is_empty() {
            return Err(self.report.diagnostics.join("\n"));
        }
        let mut words = expected::words(self, exact)?;
        let mut assembly = if registers {
            if !exact || caller.is_none() {
                return Err("direct call requires an exact caller".into());
            }
            if let Some(linked) = self.call_image() {
                words = linked.to_owned();
            } else {
                words.drain(..words.len() - self.code.len());
            }
            assembly::leaf(self)
        } else {
            assembly::emit(self, exact)?
        };
        let guards = self
            .report
            .instructions
            .iter()
            .filter(|p| p.origin.is_some())
            .count();
        let branches = self
            .code
            .iter()
            .filter(|i| matches!(i.op, Op::Branch(..)))
            .count();
        let mut driver = String::new();
        writeln!(
            driver,
            "#define LIMIT {LIMIT}\n#define NARGS {}",
            self.params.len()
        )
        .unwrap();
        writeln!(
            driver,
            "static const unsigned required[]={{{}}};",
            words
                .iter()
                .map(|w| format!("0x{w:08x}"))
                .collect::<Vec<_>>()
                .join(",")
        )
        .unwrap();
        // Input format: one length in bytes and that many bytes per
        // slice, one zero-extended u64 per scalar. OUT uses declaration order.
        let mut prepare = String::new();
        let mut check = String::new();
        for (i, p) in self.params.iter().enumerate() {
            if p.slice {
                writeln!(prepare, "view({i},{});", p.bytes).unwrap();
            } else {
                writeln!(prepare, "scalar({i},{});", p.bytes).unwrap();
            }
        }
        let mut bind = String::new();
        // Rebuild the private calling convention independently in C.
        // A W binding deliberately has nonzero high bits on this run.
        for &(r, b) in &self.bindings {
            let value = match b {
                Source::Address(i, None) => format!("frame.bounds[{i}][0]"),
                Source::Address(i, Some(j)) => format!("at({i},arg[{j}],{})", self.params[i].bytes),
                Source::Length(i, d) => format!("poison(arg[{i}]/{} / {d}u)", self.params[i].bytes),
                Source::MinLength(mask) => {
                    let mut count = "UINT32_MAX".to_owned();
                    for i in super::members(mask) {
                        count = format!("lesser({count},arg[{i}]/{}u)", self.params[i].bytes);
                    }
                    format!("poison({count})")
                }
                Source::Value(i) if self.params[i].bytes == 4 => format!("poison(arg[{i}])"),
                Source::Value(i) => format!("arg[{i}]"),
                Source::Groups(a, b, d) => format!("groups(arg[{a}],arg[{b}],{d}u)"),
                Source::Pair(a, b) => {
                    writeln!(bind, "frame.reg[{r}][1]=arg[{b}];").unwrap();
                    format!("arg[{a}]")
                }
            };
            writeln!(bind, "frame.reg[{r}][0]={value};").unwrap();
        }
        self.bind_rows(&mut bind);
        for &(r, w) in &self.outputs {
            writeln!(
                check,
                "equal(frame.reg[{r}],{},\"{}{}\");",
                w.bytes(),
                match w {
                    Width::W => "w",
                    Width::X => "x",
                    Width::Q => "q",
                },
                if w == Width::Q { r - 16 } else { r }
            )
            .unwrap();
        }
        if exact {
            driver.push_str("#define EXACT_BODY 1\n");
        }
        let mut site = String::new();
        if registers {
            driver.push_str("#define DIRECT 1\n");
            site = direct::site(self)?;
        }
        let (common, direct) = include_str!("trial/runner.c")
            .split_once("/* STANDALONE */")
            .expect("standalone test main");
        let mut compose = direct.to_owned();
        if let Some(name) = caller {
            driver.push_str("#define CALLER 1\n");
            if let Some(plan) = &self.reuse {
                driver.push_str(&plan.link_header());
            }
            if registers {
                direct::observers(self, &mut assembly);
            } else {
                assembly::caller_probe(&mut assembly);
            }
            compose = self.composition(name)?;
        }
        driver.push_str(
            &format!("{common}\n{compose}")
                .replace("/* REGISTERS */", &site)
                .replace("/* BIND */", &bind)
                .replace(
                    "/* SAVE */",
                    &format!("frame.reg[{}][0]", self.outputs[0].0),
                )
                .replace("/* ENTRY */", guard.as_deref().unwrap_or(""))
                .replace("/* LOAD */", &prepare)
                .replace("/* OUTPUT */", &check),
        );
        Ok(Trial {
            field_plan: self.reuse.clone(),
            assembly,
            driver,
            words,
            guards: if exact { 0 } else { guards },
            branches: if exact { 0 } else { branches },
        })
    }
}
