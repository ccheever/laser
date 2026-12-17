//! @ref LLP 0047.001#follow-the-validated-field — emit an obligation,
//! never a proof status. Discovery contributes data only. Lean checks
//! the cut, words, semantics and extent independently of the proposal.
pub(super) mod interval;
use super::flow::Loan;
use super::isa::{Op, Test, Z};
use super::{Region, Result, Source};

const WALK: &str = include_str!("../../../../lean/LaserCheck/LaserCheck/RegionBounds.lean");
const PRELUDE: &str = include_str!("../../../../lean/LaserCheck/LaserCheck/RegionLoan.lean");
const CHECK: &str = r#"
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
theorem checkedLoan : Checked scan claim cold words := by
  have sem : Meaning scan.stride scan.group (body scan words) := by
    rw [show body scan words = ops by decide]
    intro x cap n c z h
    by_cases ok : x < cap ∧ x % scan.group = 0 <;> by_cases done : n = scan.stride
    all_goals simp only [ok, done, ite_true, ite_false]
    all_goals simp [ops, scan, eval] at *
    all_goals repeat' split
    all_goals try rfl
    all_goals try (exfalso; omega)
    all_goals congr 1 <;> omega
  have cut : cutOK scan claim cold words := by decide +kernel
  have access : consumer claim words = some (expected claim) := by decide
  exact ⟨by decide, by decide, cut, access, sem,
    projectedExample (route := route) sem (by decide) (by decide) (by decide)
      (by decide) (by decide +kernel),
    fun h => decodedBound cut sem access (by decide) (by decide) (by decide) h⟩

#print axioms checkedLoan
"#;

impl Region<'_> {
    // Propose a set closed over all edges except the completion
    // fallthrough and an empty-input shortcut. Lean independently
    // recovers successors, including every edge into both windows.
    fn cold(&self, l: &Loan) -> Result<String> {
        let mut work = vec![0];
        let mut bits = vec![b'0'; self.code.len()];
        while let Some(pc) = work.pop() {
            let i = bits.len() - pc - 1;
            if bits[i] == b'1' {
                continue;
            }
            bits[i] = b'1';
            if pc * 4 == l.reload {
                return Err("reload reachable without validation".into());
            }
            for e in &self.report.instructions[pc].edges {
                let Some(to) = e.to else { continue };
                if to * 4 == l.exit + 4 && (pc * 4 == l.exit || Some(pc) == l.scan.skip) {
                    continue;
                }
                work.push(to);
            }
        }
        let note = l.scan.skip.map(|i| i * 4).map_or(String::new(), |pc| {
            format!(
                "-- At +{pc} x{} must equal the source extent.\n",
                l.scan.counter
            )
        });
        Ok(format!(
            "{note}def cold : Nat := 0b{}",
            String::from_utf8(bits).unwrap()
        ))
    }

    // A second witness guards against an unreachable reload. Propose a
    // concrete graph route with no empty-input shortcut. Lean checks it
    // together with a satisfying example for all projected assumptions.
    fn route(&self, l: &Loan) -> Result<Vec<usize>> {
        let mut pred = vec![None; self.code.len()];
        let mut work = std::collections::VecDeque::from([0]);
        let goal = l.reload / 4;
        while let Some(pc) = work.pop_front() {
            if pc == goal {
                break;
            }
            for e in &self.report.instructions[pc].edges {
                let Some(to) = e.to else { continue };
                if to == 0 || pred[to].is_some() || (to * 4 == l.exit + 4 && pc * 4 != l.exit) {
                    continue;
                }
                pred[to] = Some(pc);
                work.push_back(to);
            }
        }
        let mut route = Vec::new();
        let mut pc = goal;
        while pc != 0 {
            route.push(pc);
            pc = pred[pc].ok_or("missing path via validation")?;
        }
        route.reverse();
        Ok(route)
    }

    pub fn loan_proof(
        &self,
        source: &str,
        reload: usize,
        lane: usize,
        target: &str,
        access: usize,
    ) -> Result<String> {
        let l = self
            .report
            .instructions
            .get(access / 4)
            .and_then(|s| s.loan.as_ref())
            .filter(|l| {
                (
                    l.source.as_str(),
                    l.reload,
                    l.lane,
                    l.target.as_str(),
                    l.access,
                ) == (source, reload, lane, target, access)
            })
            .ok_or("no matching conditional field loan at requested byte offsets and lane")?;
        if !self.report.diagnostics.is_empty() {
            return Err("unresolved region diagnostics".into());
        }
        let Op::Memory(read) = self.code[l.reload / 4].op else {
            unreachable!()
        };
        let Op::Add(_, base, ..) = self.code[l.add / 4].op else {
            unreachable!()
        };
        let Op::Memory(m) = self.code[l.access / 4].op else {
            unreachable!()
        };
        if read.pair().is_none()
            || read.updates() && read.delta != 8
            || l.element_bytes != 8
            || !matches!((m.size(), m.load), (8, _) | (32, true))
        {
            return Err("expected paired u32 reload and scalar or paired-vector u64 access".into());
        }
        let len = self
            .bindings
            .iter()
            .find_map(|&(r, src)| match src {
                Source::Length(a, 1) if a == l.immutable => Some(r),
                _ => None,
            })
            .ok_or("missing source length register")?;
        let s = &l.scan;
        let cold = self.cold(l)?;
        let skip = s
            .skip
            .map_or_else(|| "none".to_string(), |pc| format!("some {pc}"));
        let route = self.route(l)?;
        let mut ops = vec![];
        for i in &self.code[l.start / 4 + 1..=l.exit / 4] {
            let op = match i.op {
                Op::Branch(Test::BitZero(_, k, _), _) => format!(".low {k}"),
                Op::Branch(Test::Bit(Z, _), _) => ".ne".into(),
                Op::Branch(Test::Zero(..), _) => ".nz".into(),
                Op::Branch(..) => ".hs".into(),
                Op::Sub(_, _, _, true) => ".subs".into(),
                Op::Sub(..) => ".sub".into(),
                Op::Cmp(..) => ".cmp".into(),
                _ => return Err("unsupported validation operation".into()),
            };
            ops.push(op);
        }
        let ops = ops.join(", ");
        let model = PRELUDE.replace("import LaserCheck.RegionBounds", WALK);
        let words = self
            .code
            .iter()
            .map(|i| format!("0x{:08x}", i.word))
            .collect::<Vec<_>>()
            .join(", ");
        Ok(format!(
            "{model}
-- Conditional field extent only. PCs below are word indices.
-- Assume ABI roles, nonwrapping disjoint views, no other writers,
-- scan and reload cutpoints in Assumptions, length in register {len}
-- at its pre-scan zero tests, and faithful ISA projection.
-- Route checks graph reachability in the projection only.
-- No claim about linked bytes, termination or portable equivalence.
open Laser.RegionLoan
def words : List Nat := [{words}]
def scan : Scan := ⟨{}, {}, {}, {}, {}, {}, {}, {}, {}, {len}, {skip}⟩
def claim : Claim := ⟨{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}⟩
{cold}
def ops : List Op := [{ops}]
def route : List Nat := {route:?}
{CHECK}",
            l.start / 4,
            l.exit / 4,
            s.reject / 4,
            s.cursor,
            s.index,
            s.cap,
            s.counter,
            l.stride,
            m.size() / l.element_bytes,
            l.immutable,
            l.destination,
            l.reload / 4,
            read.base,
            base,
            l.lane,
            l.add / 4,
            l.access / 4,
            l.element_bytes,
            m.size(),
            !m.load
        ))
    }
}
