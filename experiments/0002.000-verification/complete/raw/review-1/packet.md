You are one independent reviewer of an isolated Laser verification experiment. Work alone: no spawning, no clones, no remote commands, no tools. Review only this frozen packet. No prior review findings are included. The author needs a trustworthy complete integer-codec branch claim and a real application law-reuse trial, with honest costs. Find MATERIAL soundness/correspondence/specification/binding or overclaim defects; give concrete source location, counterexample/argument and minimal repair. Do not demand proof of every trusted tool: parser/typechecker/translation/Python model/Pilot correspondence/Z3 UNSAT are openly trusted. Host resource abort has no observable poststate; normal/None/LaserTrap claims conditional on reaching those outcomes. The branch is the exact complete Int/tag2 arms, not outer traversal/UTF8/all compiler. Consumer is Snapback scan_range integer gte/lt case with arbitrary prefix and suffix, not all bounds or deployment. Tests are evidence, not correspondence theorem. Source/hashes freeze below; branch pipeline corpus currently executing; prior local baseline7goals+8nonvacuity passed, 210 source/Pilot differential cases passed. Reuse final matrix:16pairedpositive proofs/108originalRust fixtures,3consumer edits+2codec edits;2semantic defects detected,2benign unsupported edits rejected; freshness controls reject. Your task is code/theorem review, not to assume these results prove soundness. Begin final response VERDICT: READY or VERDICT: CHANGES, then concise numbered material findings or explicit remaining trusted assumptions. No progress-only response.


--- FILE experiments/0002.000-verification/complete/PLAN.md SHA256 4e26867a02e387d20790ccee57d2f48a94bd525ac2a12728fdb4090c6c4334b8 ---
# Complete integer branch: requirements and proof boundary

[confirmed] ccheever, 2026-10-23: set the active goal to achieve a trustworthy
proof of the complete integer-codec branch by strengthening source correspondence,
proving surrounding behavior, and exercising real reuse with measured maintenance
cost. This follow-up preserves the earlier pilot and its evidence.

[observed] The source is `examples/key_encoder/codec.lsr`. The selected units
are the complete `Value.Int` encoder arm and tag-2 decoder arm, together with
the checked entry/exit connection to their enclosing functions. They are not
the string codec or an arbitrary compiler correctness theorem.

## Required completion evidence

1. The actual parsed, typechecked source yields an explicit statement model.
   Guards, absolute cursor/index expressions, returns, arithmetic traps, and
   append operations retain their evaluation order. Unsupported constructs
   reject extraction; accepted semantic mutations must change execution and
   verification results. Old source hashes alone are insufficient evidence.
2. Universal obligations cover all `i64` integers, arbitrary input bytes and
   prefixes, and target-representable lengths. The selected branch's normal,
   `None`, and Laser-trap outcomes are explicit. Numeric roundtrip and order,
   read safety, truncation rejection, exact append, and prefix/input preservation
   must all be checked. No sampled input-length limit substitutes for a proof.
3. Host allocation failure and type/ownership premises have an explicit boundary
   tied to Pilot implementation. No proof silently assumes away an observable
   checked failure or promises a catchable out-of-memory exception that Pilot
   does not implement.
4. Independent Pilot comparisons exercise actual source, including valid,
   truncated, overflow-sensitive and deliberately mutated programs. Tests of
   correspondence are labeled tests; they are not a theorem about Rust/Pilot.
5. A real application consumer uses the proved laws. The candidate is the
   integer `gte`/`lt` case of Snapback's existing ordered-index `scan_range`,
   with arbitrary encoded prefix and row suffix. Preserve provenance and test
   original application behavior. A synthetic minimum helper does not satisfy
   this requirement. No production deployment or wire compatibility is implied
   by an experimental port.
6. Direct expansion and law reuse prove the same consumer claim under the same
   assumptions. Record shared setup, extraction, checking, reviews, repairs,
   and failures, with several legitimate source edits. Report measured costs
   and unavailable costs separately; solver latency is not total labor.
7. Fresh results bind all executable source/tool dependencies. Unsupported,
   timeout, failed launch, malformed report and stale evidence cannot produce
   a successful verification classification. Independent reviews and actual
   negative controls must support the final completion audit.
8. Update the covering LLP and report, preserve earlier contrary evidence, and
   run the relevant Rust/Laser checks and `npm run check` with new files tracked.

## Governing context

[observed] Foundation is empty. The applicable current documents are
[LLP 0002.000 §§6,10](../../../llp/0002.000-cheaper-formal-verification.research.md),
[numeric semantics](../../../llp/0001.002-fire-language.spec.md#6-numeric-semantics),
and the implemented v0 behavior recorded in
[LLP 0007](../../../llp/0007-v0-implementation.plan.md). Draft proposals do not
override implementation evidence. The root goal and previous experiment
authorize isolated verification tooling; no production solver or new CI gate
is added by implication.

## Semantic decisions to preserve

[observed] Pilot checks each numeric operation and cast. `i53` ranges from
`-(2^53-1)` through `2^53-1`, `size` from zero through `2^53-1`, and `i64` has
the usual signed 64-bit range. Source right shifts are arithmetic, with checked
shift counts. Decoder multiplication occurs and is checked before addition.

[observed] `Value::size(usize)` constructs a value without checking its numeric
range. Consequently a host list length can mathematically exceed `size`'s
range on a 64-bit host. The complete model must represent that positive length
and the actual subsequent checked-overflow outcome. It cannot use a signed
64-bit interpretation that turns a large host length negative. Such abstract
lengths do not assert that the local machine can allocate those buffers.

[observed] `list.push` uses Rust `Vec::push`; Pilot does not expose a fallible
allocation result for this operation. Allocation may also occur while preparing
arguments and evaluator state. Resource exhaustion is a possible fatal host
abort, not an invented recoverable Laser trap. Any abstract abort model must
be clearly distinguished from normal and language-trap postconditions and
cannot claim an externally observable post-abort state.

[inferred] Use one complete symbolic-execution route for this follow-up. The
prior arithmetic/unrolling comparison remains historical evidence. The new
comparison is direct caller expansion versus reuse of a successfully checked
branch law, with common setup charged to both.

[inferred] Keep the source parser/typechecker, statement translator, primitive
contracts, and pinned solver visible in the trusted computing base. Seek
independent checks of each connection and minimize what is assumed. This task
does not claim to prove the entire Rust compiler or remove every trusted
component; it must nevertheless cover every selected branch statement and
every promised outcome rather than relabeling the old numeric-only result.


--- FILE experiments/0002.000-verification/complete/PROOFS.md SHA256 3c9a4293d4194e48ec696b23fec640712572dac8526434f8cfcf7d1c44e51fc3 ---
# Complete integer branch experiment

[observed] This sidecar consumes `laser-codec-integer-complete-ir-v1`, emitted
by the repository parser/checker bridge. It executes every translated statement
in the selected `Value.Int` encoder and tag `2` decoder branches. It preserves
absolute input indices, source operation order, conditional and short-circuit
evaluation, checked arithmetic and casts, each cursor write, `return None`, and
every output push. It adds no production language or evaluator feature.
The scope follows [LLP 0002.000 §6](../../../llp/0002.000-cheaper-formal-verification.research.md#6-how-to-find-out-whether-this-is-cheaper).
The source is [codec.lsr](../../../examples/key_encoder/codec.lsr); primitive
correspondence is based on [numbers.rs](../../../crates/laser-pilot/src/numbers.rs),
[expression evaluation](../../../crates/laser-pilot/src/eval/expr.rs),
[statement evaluation](../../../crates/laser-pilot/src/eval/stmt.rs),
[collection primitives](../../../crates/laser-pilot/src/builtins/collections.rs),
and [numeric storage](../../../crates/laser-pilot/src/value.rs).

[observed] `semantics.py` provides the symbolic interpreter and
`concrete_result(ir, branch, n=..., input=..., offset=..., output=...)` for
successful-host differential checks. The concrete result includes the exact
`Continue`, `None`, `Trap`, or explicit capacity `HostAbort` status, trap code,
absolute final offset, output list including its prior prefix, ordered completed
pushes, ordered successful reads, and source spans. A completed selected decoder
branch is `Continue`; it is not the whole decoder's `Some(values)` return.

[observed] `proofs.py` performs one complete symbolic expansion of the actual
fixed source loops. Nine encoder pushes and eight decoder reads are program
bounds, not sampled loop cutoffs. Other source-constant loop bounds up to the
experiment's expansion resource limit are interpreted with their actual value;
larger bounds yield `unsupported`, never a proof at a smaller bound. Guards of
`9`, absolute `input[0]`, and direct absolute cursor observations are translated
and evaluated; their obligations may fail. They are not rejected simply for
violating the frozen codec specification.

[observed] Solver claims use Z3 package `4.15.3.0`, library `4.15.3`. `unsat` is
trusted. There is no Lean proof, independently checked certificate, or proved
source translator. Saved compressed SMT2 inputs reproduce the queries but are
not certificates. Every query retains its status, direct goal dependencies,
elapsed wall/CPU time, solver statistics, and counterexample or unknown reason.
An unproved prerequisite prevents a dependent claim from being reported proved.
The artifact binding includes the source and complete IR hashes; the enclosing
runner binds translator, parser/checker, semantics, solver, and other inputs.

[observed] Numeric terms use signed BV128 to match Pilot's `i128` value storage.
Addition, subtraction, and multiplication widen to BV256 before checking the
actual source expression's primitive range and narrowing. Shifts check their
source-kind count; right shift is signed. Bit operations act on the actual
two's-complement storage value. This representation covers all `i64` inputs
and every nonnegative 64-bit host length without signed BV64 misinterpretation.
Input bytes are an unrestricted array into BV8, so byte validity needs no
quantifier. The old encoder prefix is an arbitrary byte array; the old decoder
prefix is an arbitrary array of the actual four-variant Value datatype, with
64-bit Int payloads. No sampled buffer-length cutoff is used.

[observed] Pilot's `Value::size(usize)` does not check the nominal size range.
Consequently `input.len()` may denote a positive value above `2^53-1` in the
host-length overapproximation. The proof models that behavior instead of silently
restricting every buffer to the nominal size maximum. Decoder entry is immediately
after the outer loop's successful tag read and advance:
`1 <= cursor <= min(input_length, 2^53-1)`, with byte `cursor-1` equal to `2`.
The input length and prior output length range over `0..2^64-1`. The type/ownership
entry premises require a valid immutable input view and a uniquely reserved,
disjoint mutable output place; arbitrary aliases are not modeled.

[observed] Successful list push appends one item and preserves the old prefix
and disjoint state. Actual host allocation may fatally abort during argument or
receiver cloning, Vec growth, constructors, frames, heap operations, or other
evaluator transitions. The model permits fatal host abort at any transition as a
safe resource-failure overapproximation. It invents no catchable Laser allocation
error and claims no observable state after fatal abort. Explicit primitive sites
are illustrative, not a complete census of Rust allocation calls. Push at the
abstract host-index maximum also has a fatal capacity outcome. Actual Vec limits
and available memory may cause earlier aborts. Completed `Continue`, `None`, and
Laser `Trap` theorems are conditional on host execution reaching those outcomes.
They do not assert total successful execution for physically unrealizable arrays.
The compressed semantic artifact explicitly records possible fatal resource
outcomes at expression, statement, completed-writeback and branch-exit transitions.

[observed] [Mutating call evaluation](../../../crates/laser-pilot/src/eval/call.rs)
writes the cloned receiver back only after the primitive returns successfully.
Earlier completed pushes remain in the output place when a later numeric check
traps; there is no whole-function rollback. Entry ownership/validity premises
exclude writeback access conflicts. Heap snapshots after a Laser trap record
state for the experiment; they do not imply resumption of a damaged Laser domain.

[inferred] Subject to those entry, primitive, source-correspondence, and solver
assumptions, the seven selected goal statements are:

| Goal | Universal claim |
| --- | --- |
| G01 | Every i64 encodes as exact tag `2` plus eight big-endian bytes of its sign-biased representation, with all source numeric checks satisfied. |
| G02 | Every eight-byte payload has safe actual accumulator intermediates on the normal cursor/length domain, and a completed decoder appends its exact signed value. |
| G03 | The complete selected encoder/decoder composition recovers every i64 at every successful representable absolute cursor, advancing eight and appending once. |
| G04 | For every i64 pair, strict signed order is equivalent to lexicographic order of the exact nine-byte branch results. |
| G05 | For all modeled host lengths and valid branch entries, a bounds trap is unreachable. Normal completion advances eight and appends the exact integer; excessive remaining length or cursor arithmetic has the actual checked overflow outcome. |
| G06 | Every completed normal, None, Laser trap, and explicit capacity outcome preserves each old output-prefix position; normal encoder completion appends exactly the specified nine bytes. |
| G07 | Zero through seven bytes after tag `2` cause None with unchanged cursor/output and zero payload reads or pushes, without a Laser trap. |

[observed] Prefix preservation uses an arbitrary free index within the old
prefix. The solver proves the property for every such index; it does not enumerate
prefix elements or impose a finite sample size. Nonvacuity queries separately
find entries for normal, truncated, excessive-length, and high-cursor domains.
G05 also proves the complete input array and length unchanged on every completed
modeled outcome. Generic fatal resource termination has no observable postcondition.

[observed] This is a complete selected-branch claim, not a proof of the outer
variable-length traversal, other enum/tag arms, UTF-8 handling, all Rust evaluator
paths, arbitrary heap aliases, or eventual resource availability. Differential
Pilot fixtures and source mutation controls can reveal correspondence errors;
their success is testing evidence rather than a proof of correspondence.


--- FILE examples/key_encoder/codec.lsr SHA256 9e6e43c8ec5e672a0d8d613ffc8f2aa4ce206fdffe0b71df6f0e14f65213f124 ---
#[profile(systems)]

#[id("003383b8d878")]
#[derive(Eq, Ord, Clone)]
pub enum Value {
  Null,
  Bool(bool),
  Int(i64),
  String(string),
}

#[id("dd0ca033c66b")]
pub fn encode(values: []Value, inout out: List<u8>) ! {alloc, trap} {
  for value in values {
    match value {
      Value.Null => out.push(0),
      Value.Bool(b) => {
        out.push(1)
        out.push(if b {
          1
        } else {
          0
        })
      },
      Value.Int(n) => {
        out.push(2)
        for i in 0..8 {
          let shift = ((7 - i) * 8) as i64
          let byte = n >> shift & 255
          out.push(if i == 0 {
            byte ^ 128
          } else {
            byte
          } as u8)
        }
      },
      Value.String(s) => {
        out.push(3)
        for byte in s.bytes().to_list() {
          out.push(byte)
          if byte == 0 {
            out.push(255)
          }
        }
        out.push(0)
        out.push(0)
      },
    }
  }
}

#[id("19e9d412f775")]
pub fn decode(input: []u8) -> Option<List<Value>> ! {alloc, trap} {
  let mut values: List<Value> = List.empty()
  let mut offset: size = 0
  while offset < input.len() {
    let tag = input[offset]
    offset += 1
    match tag {
      0 => values.push(Value.Null),
      1 => {
        if offset == input.len() || input[offset] > 1 {
          return None
        }
        values.push(Value.Bool(input[offset] == 1))
        offset += 1
      },
      2 => {
        if input.len() - offset < 8 {
          return None
        }
        let high = (input[offset] ^ 128) as i64
        let mut n: i64 = if high >= 128 {
          high - 256
        } else {
          high
        }
        offset += 1
        for i in 0..7 {
          n = n * 256 + input[offset] as i64
          offset += 1
        }
        values.push(Value.Int(n))
      },
      3 => {
        let mut raw: List<u8> = List.empty()
        let mut ended = false
        while offset < input.len() {
          let byte = input[offset]
          offset += 1
          if byte != 0 {
            raw.push(byte)
            continue
          }
          if offset == input.len() {
            return None
          }
          let escape = input[offset]
          offset += 1
          if escape == 0 {
            ended = true
            break
          }
          if escape != 255 {
            return None
          }
          raw.push(0)
        }
        if !ended {
          return None
        }
        let text = match string.from_utf8(bytes.from_list(raw)) {
          Ok(s) => s,
          Err(_) => return None,
        }
        values.push(Value.String(text))
      },
      _ => return None,
    }
  }
  Some(values)
}


--- FILE experiments/0002.000-verification/bridge/extract.py SHA256 8918f55c5dbd4e6ebd3d0a66f8bf756998ae6e8155864df7702086d85e7fc532 ---
#!/usr/bin/env python3
"""Bind the exact stdin bytes consumed by the Rust AST bridge to SHA256."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def main():
    args = sys.argv[1:]
    complete = "--complete" in args
    if complete:
        args.remove("--complete")
    if len(args) != 1:
        raise SystemExit("usage: extract.py [--complete] SOURCE.lsr")
    path = Path(args[0])
    source = path.read_bytes()
    binary = Path(__file__).resolve().parent / "target/debug/codec-bridge"
    command = [str(binary), str(path), "--stdin"]
    if complete:
        command.append("--complete")
    result = subprocess.run(command, input=source,
                            capture_output=True)
    if result.returncode:
        sys.stderr.buffer.write(result.stderr)
        raise SystemExit(result.returncode)
    ir = json.loads(result.stdout)
    ir["source"]["sha256"] = hashlib.sha256(source).hexdigest()
    if complete:
        canonical = json.dumps(ir, sort_keys=True, separators=(",", ":")).encode()
        ir["ir_sha256"] = hashlib.sha256(canonical).hexdigest()
    print(json.dumps(ir, sort_keys=True, separators=(",", ":")))


if __name__ == "__main__":
    main()


--- FILE experiments/0002.000-verification/bridge/src/main.rs SHA256 11de2024861d9f7ed7e94104ef3f8e0e416f753bb85d644b79defa3a99db3ea3 ---
//! @ref LLP 0002.000#62-baselines-edits-and-measurements — retain actual source terms
//! and checked intermediates; extraction remains an explicit trust boundary.

use laser_core::{FileId, Json, Span, diag::Diagnostics};
use laser_sema::{Tables, Ty};
use laser_syntax::ast::*;
use std::{collections::BTreeMap, io::Read};

mod complete;

type R<T> = Result<T, String>;

fn require(ok: bool, message: &str) -> R<()> {
    if ok { Ok(()) } else { Err(message.to_string()) }
}
fn object(entries: Vec<(&str, Json)>) -> Json {
    let mut value = Json::object();
    for (key, entry) in entries {
        value.set(key, entry);
    }
    value
}
fn array(entries: Vec<Json>) -> Json {
    Json::Array(entries)
}
fn string(value: &str) -> Json {
    Json::from(value)
}
fn span(value: Span) -> Json {
    array(vec![value.start.into(), value.end.into()])
}
fn path_name(path: &Path) -> R<String> {
    require(
        path.segments.iter().all(|s| s.args.is_empty()),
        "generic expression paths unsupported",
    )?;
    Ok(path
        .segments
        .iter()
        .map(|s| s.name.name.as_str())
        .collect::<Vec<_>>()
        .join("."))
}
fn expr_name(expr: &Expr) -> R<String> {
    match &expr.kind {
        ExprKind::Path(path) => path_name(path),
        ExprKind::Field { base, name } => Ok(format!("{}.{}", expr_name(base)?, name.name)),
        _ => Err("expected a plain name".into()),
    }
}
fn is_name(expr: &Expr, name: &str) -> bool {
    expr_name(expr).is_ok_and(|p| p == name)
}
fn binding(pattern: &Pattern) -> R<&str> {
    match &pattern.kind {
        PatternKind::Binding { name, sub: None } => Ok(&name.name),
        _ => Err("expected a single unqualified binding".into()),
    }
}
fn variant<'a>(pattern: &'a Pattern, expected: &str, fields: usize) -> R<Vec<&'a str>> {
    match &pattern.kind {
        PatternKind::Path(path) if fields == 0 => {
            require(path_name(path)? == expected, "unexpected enum arm pattern")?;
            Ok(vec![])
        }
        PatternKind::TupleStruct { path, fields: pats } => {
            require(
                path_name(path)? == expected && pats.len() == fields,
                "unexpected enum arm pattern",
            )?;
            pats.iter().map(binding).collect()
        }
        _ => Err("unexpected enum arm pattern".into()),
    }
}
fn type_name(ty: &Type) -> R<String> {
    match &ty.kind {
        TypeKind::Path(path) => {
            let mut parts = vec![];
            for part in &path.segments {
                let mut name = part.name.name.clone();
                if !part.args.is_empty() {
                    name.push('<');
                    name.push_str(
                        &part
                            .args
                            .iter()
                            .map(type_name)
                            .collect::<R<Vec<_>>>()?
                            .join(","),
                    );
                    name.push('>');
                }
                parts.push(name);
            }
            Ok(parts.join("."))
        }
        TypeKind::View {
            mutable: false,
            elem,
        } => Ok(format!("[]{}", type_name(elem)?)),
        TypeKind::Tuple(types) if types.is_empty() => Ok("()".into()),
        _ => Err("unsupported runtime type syntax".into()),
    }
}
fn block(expr: &Expr) -> R<&Block> {
    match &expr.kind {
        ExprKind::Block(body) => Ok(body),
        _ => Err("expected block".into()),
    }
}
fn expression(stmt: &Stmt) -> R<&Expr> {
    match &stmt.kind {
        StmtKind::Expr(expr) => Ok(expr),
        _ => Err("expected expression statement".into()),
    }
}
fn one_expression(body: &Block) -> R<&Expr> {
    require(
        body.stmts.len() == 1,
        "extra/missing statement in expression block",
    )?;
    expression(&body.stmts[0])
}
fn let_binding<'a>(
    stmt: &'a Stmt,
    mutable: bool,
    annotation: Option<&str>,
) -> R<(&'a str, &'a Expr)> {
    match &stmt.kind {
        StmtKind::Let {
            mutable: actual,
            pat,
            ty,
            init,
        } => {
            require(*actual == mutable, "unexpected binding mutability")?;
            require(
                ty.as_ref().map(type_name).transpose()?.as_deref() == annotation,
                "unexpected binding type annotation",
            )?;
            Ok((binding(pat)?, init))
        }
        _ => Err("expected let binding".into()),
    }
}
fn literal(expr: &Expr) -> R<u32> {
    match &expr.kind {
        ExprKind::Lit(Lit::Int(value)) => u32::try_from(*value)
            .map_err(|_| "literal outside bridge's u32 literal fragment".into()),
        _ => Err("expected integer literal".into()),
    }
}
fn push<'a>(expr: &'a Expr, receiver_name: &str) -> R<&'a Expr> {
    match &expr.kind {
        ExprKind::MethodCall {
            receiver,
            method,
            turbofish,
            args,
        } => {
            require(
                is_name(receiver, receiver_name)
                    && method.name == "push"
                    && turbofish.is_empty()
                    && args.len() == 1,
                "expected one ordinary push to the selected output",
            )?;
            Ok(&args[0])
        }
        _ => Err("expected push statement".into()),
    }
}
fn call<'a>(expr: &'a Expr, expected: &str, count: usize) -> R<&'a [Expr]> {
    match &expr.kind {
        ExprKind::Call { callee, args } if is_name(callee, expected) && args.len() == count => {
            Ok(args)
        }
        _ => Err(format!("expected {expected} call with {count} arguments")),
    }
}
fn for_loop(expr: &Expr) -> R<(&str, &Expr, &Block)> {
    match &expr.kind {
        ExprKind::For {
            label: None,
            pat,
            iter,
            body,
        } => Ok((binding(pat)?, iter, body)),
        _ => Err("expected unlabeled for loop".into()),
    }
}
fn match_arms(expr: &Expr) -> R<(&Expr, &[Arm])> {
    match &expr.kind {
        ExprKind::Match { scrutinee, arms } => {
            require(
                arms.iter().all(|arm| arm.guard.is_none()),
                "match guards unsupported",
            )?;
            Ok((scrutinee, arms))
        }
        _ => Err("expected match".into()),
    }
}
fn add_assign<'a>(stmt: &'a Stmt, target_name: &str) -> R<&'a Expr> {
    match &stmt.kind {
        StmtKind::Assign {
            target,
            op: Some(BinOp::Add),
            value,
        } if is_name(target, target_name) => Ok(value),
        _ => Err("expected selected cursor += expression".into()),
    }
}
fn empty_call(expr: &Expr, name: &str) -> R<()> {
    if call(expr, name, 0).is_ok() {
        return Ok(());
    }
    match &expr.kind {
        ExprKind::MethodCall {
            receiver,
            method,
            turbofish,
            args,
        } => require(
            format!("{}.{}", expr_name(receiver)?, method.name) == name
                && turbofish.is_empty()
                && args.is_empty(),
            "expected empty constructor",
        ),
        _ => Err("expected empty constructor".into()),
    }
}
fn return_none(expr: &Expr) -> R<()> {
    match &expr.kind {
        ExprKind::Return(Some(value)) => require(is_name(value, "None"), "expected return None"),
        _ => Err("expected return None".into()),
    }
}

fn validate_payload_reads(expr: &Json) -> R<()> {
    let parts = expr.as_array().ok_or("expected selected expression tree")?;
    if parts.first().and_then(Json::as_str) == Some("index") {
        let canonical = array(vec![
            string("index"),
            array(vec![string("var"), string("input")]),
            array(vec![string("var"), string("offset")]),
        ]);
        return require(
            expr == &canonical,
            "selected decoder numeric reads require exactly input[offset]",
        );
    }
    if parts.first().and_then(Json::as_str) == Some("var") {
        require(
            !matches!(
                parts.get(1).and_then(Json::as_str),
                Some("input" | "offset")
            ),
            "selected decoder numeric expressions cannot observe input/offset outside input[offset]",
        )?;
    }
    for operand in parts.iter().skip(1) {
        if matches!(operand, Json::Array(_)) {
            validate_payload_reads(operand)?;
        }
    }
    Ok(())
}

struct Extractor<'a> {
    tables: &'a Tables,
    names: BTreeMap<String, String>,
    nodes: Vec<Json>,
}
impl<'a> Extractor<'a> {
    fn new(tables: &'a Tables) -> Self {
        Self {
            tables,
            names: BTreeMap::new(),
            nodes: vec![],
        }
    }
    fn bind(&mut self, source: &str, normalized: &str) -> R<()> {
        require(
            !self.names.contains_key(source),
            "shadowing/duplicate selected bindings unsupported",
        )?;
        self.names.insert(source.into(), normalized.into());
        Ok(())
    }
    fn unbind(&mut self, source: &str) {
        self.names.remove(source);
    }
    fn ty(&self, expr: &Expr) -> R<String> {
        match self.tables.ty(expr.id) {
            Some(Ty::Int(kind)) => Ok(kind.name().into()),
            Some(Ty::Bool) => Ok("bool".into()),
            Some(Ty::View { .. }) => Ok("[]u8".into()),
            other => Err(format!("non-numeric selected expression type: {other:?}")),
        }
    }
    fn expr(&mut self, expr: &Expr, role: &str) -> R<Json> {
        let ir = self.expr_at(expr, role, vec![])?;
        // The proof term rebases the payload cursor. Absolute cursor observations
        // have no faithful interpretation in that deliberately smaller model.
        if matches!(role, "decode.high" | "decode.init" | "decode.step") {
            validate_payload_reads(&ir)?;
        }
        Ok(ir)
    }
    fn child(&mut self, expr: &Expr, role: &str, path: &[usize], index: usize) -> R<Json> {
        let mut child = path.to_vec();
        child.push(index);
        self.expr_at(expr, role, child)
    }
    fn expr_at(&mut self, expr: &Expr, role: &str, path: Vec<usize>) -> R<Json> {
        let ty = self.ty(expr)?;
        self.nodes.push(object(vec![
            ("role", role.into()),
            ("path", array(path.iter().map(|i| (*i).into()).collect())),
            ("ast_node_id", expr.id.0.into()),
            ("type", ty.into()),
            ("span", span(expr.span)),
        ]));
        match &expr.kind {
            ExprKind::Lit(Lit::Int(_)) => Ok(array(vec![string("int"), literal(expr)?.into()])),
            ExprKind::Path(path_expr) => {
                let source_name = path_name(path_expr)?;
                let normalized = self
                    .names
                    .get(&source_name)
                    .ok_or_else(|| format!("unbound selected name {source_name}"))?;
                Ok(array(vec![string("var"), normalized.as_str().into()]))
            }
            ExprKind::Binary { op, lhs, rhs }
                if matches!(
                    op,
                    BinOp::Add
                        | BinOp::Sub
                        | BinOp::Mul
                        | BinOp::Shr
                        | BinOp::BitAnd
                        | BinOp::BitXor
                        | BinOp::Eq
                        | BinOp::Ne
                        | BinOp::Lt
                        | BinOp::Le
                        | BinOp::Gt
                        | BinOp::Ge
                ) =>
            {
                Ok(array(vec![
                    string("binary"),
                    op.symbol().into(),
                    self.child(lhs, role, &path, 2)?,
                    self.child(rhs, role, &path, 3)?,
                ]))
            }
            ExprKind::Cast { expr: inner, ty } => {
                let dest = type_name(ty)?;
                require(
                    matches!(dest.as_str(), "i64" | "u8"),
                    "unsupported selected cast target",
                )?;
                Ok(array(vec![
                    string("cast"),
                    dest.into(),
                    self.child(inner, role, &path, 2)?,
                ]))
            }
            ExprKind::If {
                cond,
                then,
                else_: Some(other),
            } => Ok(array(vec![
                string("if"),
                self.child(cond, role, &path, 1)?,
                self.child(one_expression(then)?, role, &path, 2)?,
                self.child(one_expression(block(other)?)?, role, &path, 3)?,
            ])),
            ExprKind::Index { base, index } => {
                let base_name = expr_name(base)?;
                require(
                    self.names.get(&base_name).map(String::as_str) == Some("input"),
                    "only input indexing is supported",
                )?;
                Ok(array(vec![
                    string("index"),
                    self.child(base, role, &path, 1)?,
                    self.child(index, role, &path, 2)?,
                ]))
            }
            ExprKind::MethodCall {
                receiver,
                method,
                turbofish,
                args,
            } => {
                let receiver_name = expr_name(receiver)?;
                require(
                    self.names.get(&receiver_name).map(String::as_str) == Some("input")
                        && method.name == "len"
                        && args.is_empty()
                        && turbofish.is_empty(),
                    "effectful/unknown selected method call unsupported",
                )?;
                Ok(array(vec![
                    string("len"),
                    self.child(receiver, role, &path, 1)?,
                ]))
            }
            _ => Err(format!(
                "unsupported selected expression at byte {}",
                expr.span.start
            )),
        }
    }
    fn range(&mut self, iter: &Expr, role: &str) -> R<Json> {
        match &iter.kind {
            ExprKind::Range { lo, hi, inclusive } => Ok(object(vec![
                ("start", literal(lo)?.into()),
                ("end", literal(hi)?.into()),
                ("inclusive", (*inclusive).into()),
                ("var", "i".into()),
                ("bound_type", self.ty(lo)?.into()),
                ("start_expr", self.expr(lo, &format!("{role}.start"))?),
                ("end_expr", self.expr(hi, &format!("{role}.end"))?),
            ])),
            _ => Err("selected loop requires literal bounded range".into()),
        }
    }
}

fn validate_attrs(item: &Item, enum_item: bool) -> R<()> {
    for attr in &item.attrs {
        match attr.name.name.as_str() {
            "id" => require(
                matches!(attr.args.as_slice(), [AttrArg::Str(_, _)]),
                "malformed id attribute",
            )?,
            "derive" if enum_item => {
                let names = attr
                    .args
                    .iter()
                    .map(|arg| match arg {
                        AttrArg::Ident(i) => Ok(i.name.as_str()),
                        _ => Err("unsupported derive argument".to_string()),
                    })
                    .collect::<R<Vec<_>>>()?;
                require(names == ["Eq", "Ord", "Clone"], "unexpected enum derives")?;
            }
            _ => return Err("unsupported attribute may alter runtime meaning".into()),
        }
    }
    Ok(())
}
fn validate_function<'a>(
    item: &'a Item,
    types: &[(&str, ParamMode)],
    ret: Option<&str>,
) -> R<&'a FnDecl> {
    validate_attrs(item, false)?;
    let ItemKind::Fn(function) = &item.kind else {
        return Err("expected function".into());
    };
    require(
        item.is_pub
            && !function.is_async
            && function.generics.is_empty()
            && function.self_param.is_none()
            && function.uses.is_empty()
            && function.requires.is_empty()
            && function.ensures.is_empty(),
        "unsupported function envelope",
    )?;
    require(
        function.params.len() == types.len(),
        "unexpected function parameter count",
    )?;
    for (param, (ty, mode)) in function.params.iter().zip(types) {
        require(
            param.mode == *mode && type_name(&param.ty)? == *ty && param.attrs.is_empty(),
            "unexpected function parameter type/mode",
        )?;
    }
    require(
        function.ret.as_ref().map(type_name).transpose()?.as_deref() == ret,
        "unexpected function return type",
    )?;
    let effects = function
        .effects
        .as_ref()
        .ok_or("explicit effects required")?;
    require(
        effects.plus.is_empty()
            && effects
                .effects
                .iter()
                .map(|x| x.name.as_str())
                .collect::<Vec<_>>()
                == ["alloc", "trap"],
        "unexpected declared effects",
    )?;
    Ok(function)
}
fn function_body(function: &FnDecl) -> R<&Block> {
    match &function.body {
        FnBody::Block(body) => Ok(body),
        _ => Err("function body unavailable".into()),
    }
}
fn encode(item: &Item, tables: &Tables) -> R<(Json, Vec<Json>)> {
    let f = validate_function(
        item,
        &[
            ("[]Value", ParamMode::Default),
            ("List<u8>", ParamMode::Inout),
        ],
        None,
    )?;
    let input = &f.params[0].name.name;
    let out = &f.params[1].name.name;
    let (value, iter, outer) = for_loop(one_expression(function_body(f)?)?)?;
    require(is_name(iter, input), "encoder outer iteration changed")?;
    let (scrutinee, arms) = match_arms(one_expression(outer)?)?;
    require(
        is_name(scrutinee, value) && arms.len() == 4,
        "encoder outer dispatch changed",
    )?;
    variant(&arms[0].pat, "Value.Null", 0)?;
    variant(&arms[1].pat, "Value.Bool", 1)?;
    let integer = variant(&arms[2].pat, "Value.Int", 1)?[0];
    variant(&arms[3].pat, "Value.String", 1)?;
    let body = block(&arms[2].body)?;
    require(
        body.stmts.len() == 2,
        "extra/missing statement in integer encoder branch",
    )?;
    let tag_expr = push(expression(&body.stmts[0])?, out)?;
    let tag = literal(tag_expr)?;
    let (index, iter, kernel) = for_loop(expression(&body.stmts[1])?)?;
    require(
        kernel.stmts.len() == 3,
        "extra/missing statement in encoder loop",
    )?;
    let mut ex = Extractor::new(tables);
    ex.bind(input, "values")?;
    ex.bind(out, "out")?;
    ex.bind(value, "value")?;
    ex.bind(integer, "n")?;
    let tag_ir = ex.expr(tag_expr, "encode.tag")?;
    let loop_ir = ex.range(iter, "encode.loop")?;
    ex.bind(index, "i")?;
    let (shift_name, shift_expr) = let_binding(&kernel.stmts[0], false, None)?;
    let shift = ex.expr(shift_expr, "encode.shift")?;
    require(ex.ty(shift_expr)? == "i64", "encoder shift must be i64")?;
    ex.bind(shift_name, "shift")?;
    let (byte_name, byte_expr) = let_binding(&kernel.stmts[1], false, None)?;
    let byte = ex.expr(byte_expr, "encode.byte")?;
    require(
        ex.ty(byte_expr)? == "i64",
        "encoder byte intermediate must be i64",
    )?;
    ex.bind(byte_name, "byte")?;
    let emit_expr = push(expression(&kernel.stmts[2])?, out)?;
    require(ex.ty(emit_expr)? == "u8", "encoder emission must be u8")?;
    let emit = ex.expr(emit_expr, "encode.emit")?;
    Ok((
        object(vec![
            ("tag", tag.into()),
            ("tag_expr", tag_ir),
            ("loop", loop_ir),
            ("shift", shift),
            ("byte", byte),
            ("emit", emit),
            (
                "operation_order",
                array(
                    ["tag", "loop:shift", "loop:byte", "loop:emit"]
                        .map(string)
                        .to_vec(),
                ),
            ),
            ("selected_span", span(body.span)),
            (
                "parameters",
                object(vec![
                    ("values", "[]Value".into()),
                    ("out", "inout List<u8>".into()),
                    ("n", "i64".into()),
                ]),
            ),
        ]),
        ex.nodes,
    ))
}
fn decode(item: &Item, tables: &Tables) -> R<(Json, Vec<Json>)> {
    let f = validate_function(
        item,
        &[("[]u8", ParamMode::Default)],
        Some("Option<List<Value>>"),
    )?;
    let input = &f.params[0].name.name;
    let outer = function_body(f)?;
    require(
        outer.stmts.len() == 4,
        "extra/missing statement in decoder envelope",
    )?;
    let (values, values_init) = let_binding(&outer.stmts[0], true, Some("List<Value>"))?;
    empty_call(values_init, "List.empty")?;
    let (offset, offset_init) = let_binding(&outer.stmts[1], true, Some("size"))?;
    let (condition, while_body) = match &expression(&outer.stmts[2])?.kind {
        ExprKind::While {
            label: None,
            cond,
            body,
        } => (cond.as_ref(), body),
        _ => return Err("expected decoder while loop".into()),
    };
    require(
        while_body.stmts.len() == 3,
        "extra/missing statement in decoder dispatch",
    )?;
    let (tag_name, tag_read) = let_binding(&while_body.stmts[0], false, None)?;
    let after_tag = add_assign(&while_body.stmts[1], offset)?;
    let (tag_expr, arms) = match_arms(expression(&while_body.stmts[2])?)?;
    require(
        is_name(tag_expr, tag_name) && arms.len() == 5,
        "decoder dispatch changed",
    )?;
    for (arm, expected) in arms[..4].iter().zip(0..4u128) {
        require(
            matches!(arm.pat.kind, PatternKind::Lit(Lit::Int(value)) if value == expected),
            "decoder tag arms changed",
        )?;
    }
    require(
        matches!(arms[4].pat.kind, PatternKind::Wild),
        "decoder fallback changed",
    )?;
    return_none(&arms[4].body)?;
    let tail_args = call(expression(&outer.stmts[3])?, "Some", 1)?;
    require(is_name(&tail_args[0], values), "decoder completion changed")?;
    let mut ex = Extractor::new(tables);
    ex.bind(input, "input")?;
    ex.bind(values, "values")?;
    ex.bind(offset, "offset")?;
    let condition_ir = ex.expr(condition, "decode.envelope.while")?;
    let expected_cond = array(vec![
        string("binary"),
        string("<"),
        array(vec![string("var"), string("offset")]),
        array(vec![
            string("len"),
            array(vec![string("var"), string("input")]),
        ]),
    ]);
    require(
        condition_ir == expected_cond,
        "decoder while condition changed",
    )?;
    let tag_read_ir = ex.expr(tag_read, "decode.envelope.tag_read")?;
    require(
        tag_read_ir
            == array(vec![
                string("index"),
                array(vec![string("var"), string("input")]),
                array(vec![string("var"), string("offset")]),
            ]),
        "decoder tag read changed",
    )?;
    let offset_init_ir = ex.expr(offset_init, "decode.envelope.offset_init")?;
    require(
        literal(offset_init)? == 0 && literal(after_tag)? == 1,
        "decoder initial cursor/tag advance changed",
    )?;
    let after_tag_ir = ex.expr(after_tag, "decode.envelope.offset_after_tag")?;
    let PatternKind::Lit(Lit::Int(tag_value)) = &arms[2].pat.kind else {
        return Err("expected literal selected tag".into());
    };
    let tag_value = u32::try_from(*tag_value).map_err(|_| "selected tag out of range")?;
    let body = block(&arms[2].body)?;
    require(
        body.stmts.len() == 6,
        "extra/missing statement in integer decoder branch",
    )?;
    let guard = expression(&body.stmts[0])?;
    let guard_condition = match &guard.kind {
        ExprKind::If {
            cond,
            then,
            else_: None,
        } => {
            return_none(one_expression(then)?)?;
            cond.as_ref()
        }
        _ => return Err("expected fail-closed truncation check".into()),
    };
    let required_remaining = match &guard_condition.kind {
        ExprKind::Binary {
            op: BinOp::Lt,
            lhs,
            rhs,
        } => {
            let ExprKind::Binary {
                op: BinOp::Sub,
                lhs: len,
                rhs: cursor,
            } = &lhs.kind
            else {
                return Err("truncation check shape changed".into());
            };
            require(is_name(cursor, offset), "truncation cursor changed")?;
            let len_ir = ex.expr(len, "decode.remaining_length")?;
            require(
                len_ir
                    == array(vec![
                        string("len"),
                        array(vec![string("var"), string("input")]),
                    ]),
                "truncation length changed",
            )?;
            literal(rhs)?
        }
        _ => return Err("truncation comparison changed".into()),
    };
    let check = ex.expr(guard_condition, "decode.check")?;
    let (high_name, high_expr) = let_binding(&body.stmts[1], false, None)?;
    require(ex.ty(high_expr)? == "i64", "decoder high must be i64")?;
    let high = ex.expr(high_expr, "decode.high")?;
    ex.bind(high_name, "high")?;
    let (n_name, init_expr) = let_binding(&body.stmts[2], true, Some("i64"))?;
    let init = ex.expr(init_expr, "decode.init")?;
    ex.bind(n_name, "n")?;
    let after_high_expr = add_assign(&body.stmts[3], offset)?;
    let offset_after_high = literal(after_high_expr)?;
    let offset_after_high_ir = ex.expr(after_high_expr, "decode.offset_after_high")?;
    let (index, iter, kernel) = for_loop(expression(&body.stmts[4])?)?;
    let loop_ir = ex.range(iter, "decode.loop")?;
    ex.bind(index, "i")?;
    require(
        kernel.stmts.len() == 2,
        "extra/missing statement in decoder loop",
    )?;
    let step_expr = match &kernel.stmts[0].kind {
        StmtKind::Assign {
            target,
            op: None,
            value,
        } if is_name(target, n_name) => value,
        _ => return Err("decoder accumulator assignment changed".into()),
    };
    let step = ex.expr(step_expr, "decode.step")?;
    let per_step_expr = add_assign(&kernel.stmts[1], offset)?;
    let offset_per_step = literal(per_step_expr)?;
    let per_step_ir = ex.expr(per_step_expr, "decode.offset_per_step")?;
    ex.unbind(index);
    let output = push(expression(&body.stmts[5])?, values)?;
    let payload = call(output, "Value.Int", 1)?;
    require(
        is_name(&payload[0], n_name),
        "decoder result payload changed",
    )?;
    Ok((
        object(vec![
            ("tag", tag_value.into()),
            ("required_remaining", required_remaining.into()),
            ("check", check),
            ("high", high),
            ("init", init),
            ("offset_after_high", offset_after_high.into()),
            ("loop", loop_ir),
            ("step", step),
            ("offset_per_step", offset_per_step.into()),
            ("offset_after_high_expr", offset_after_high_ir),
            ("offset_per_step_expr", per_step_ir),
            (
                "operation_order",
                array(
                    [
                        "check:return_None_if_true",
                        "high",
                        "init",
                        "offset_after_high",
                        "loop:step",
                        "loop:offset_per_step",
                        "push:Value.Int(n)",
                    ]
                    .map(string)
                    .to_vec(),
                ),
            ),
            (
                "envelope",
                object(vec![
                    ("offset_init", offset_init_ir),
                    ("while", condition_ir),
                    ("tag_read", tag_read_ir),
                    ("offset_after_tag", after_tag_ir),
                    ("completion", "Some(values)".into()),
                ]),
            ),
            ("selected_span", span(body.span)),
            (
                "parameters",
                object(vec![
                    ("input", "[]u8".into()),
                    ("offset", "size".into()),
                    ("n", "i64".into()),
                ]),
            ),
        ]),
        ex.nodes,
    ))
}

fn extract(path: &str, source: &str) -> R<Json> {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut diagnostics);
    require(
        diagnostics.items.is_empty(),
        &format!("parser diagnostics: {:?}", diagnostics.items),
    )?;
    let profile = file.profile.as_ref().ok_or("systems profile required")?;
    require(
        profile.name.name == "profile"
            && matches!(profile.args.as_slice(), [AttrArg::Ident(i)] if i.name == "systems"),
        "unexpected source profile",
    )?;
    require(
        file.items.len() == 3,
        "only the original enum and two functions are supported; extra items may shadow primitive names",
    )?;
    let enum_item = &file.items[0];
    validate_attrs(enum_item, true)?;
    let ItemKind::Enum(value_enum) = &enum_item.kind else {
        return Err("expected Value enum first".into());
    };
    require(
        enum_item.is_pub
            && value_enum.name.name == "Value"
            && value_enum.generics.is_empty()
            && value_enum.variants.len() == 4,
        "Value enum changed",
    )?;
    for (variant, (name, expected_type)) in value_enum.variants.iter().zip([
        ("Null", None),
        ("Bool", Some("bool")),
        ("Int", Some("i64")),
        ("String", Some("string")),
    ]) {
        require(
            variant.name.name == name,
            "Value variant names/order changed",
        )?;
        match (&variant.payload, expected_type) {
            (VariantPayload::Unit, None) => {}
            (VariantPayload::Tuple(types), Some(expected)) if types.len() == 1 => require(
                type_name(&types[0])? == expected,
                "Value payload runtime type changed",
            )?,
            _ => return Err("Value payload shape changed".into()),
        }
    }
    require(
        file.items[1].name().is_some_and(|n| n.name == "encode")
            && file.items[2].name().is_some_and(|n| n.name == "decode"),
        "expected unique encode and decode declarations",
    )?;
    let tables = laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    require(
        !diagnostics.has_errors(),
        &format!("semantic diagnostics: {:?}", diagnostics.items),
    )?;
    let (encode, mut nodes) =
        encode(&file.items[1], &tables).map_err(|e| format!("encode: {e}"))?;
    let (decode, decode_nodes) =
        decode(&file.items[2], &tables).map_err(|e| format!("decode: {e}"))?;
    nodes.extend(decode_nodes);
    Ok(object(vec![
        ("schema", "laser-codec-integer-ir-v1".into()),
        ("source", object(vec![("path", path.into()), ("bytes", source.len().into()), ("hash_bound_externally", true.into())])),
        ("encode", encode), ("decode", decode), ("expression_nodes", array(nodes)),
        ("scope", array([
            "G01-G04 numeric integer-payload claims only, conditional on valid buffer offsets and successful allocation",
            "Integer encode branch and decode tag-2 branch statements/order checked exhaustively; function signatures and dispatch envelopes checked",
            "Other Null/Bool/String/tag arm bodies typechecked but not translated or claimed; input-list/whole-decoder traversal not modeled",
            "No general heap, prefix frame, cursor safety, allocation failure, or truncated-input theorem (G05-G08 not run)",
        ].map(string).to_vec())),
        ("trust", array([
            "This JSON is a trusted source-to-model translation, not a proved correspondence theorem",
            "laser-syntax parser, laser-sema types, bridge validation/serialization, Python SHA256 binding, Pilot primitive model remain trusted",
            "Checked arithmetic and casts follow crates/laser-pilot/src/numbers.rs and eval/expr.rs; exact source AST expression order retained",
            "Mathematical proof interpretation must preserve every checked intermediate and typed operation, including cast and shift guards",
        ].map(string).to_vec())),
    ]))
}
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let result = (|| {
        let complete = args.iter().any(|arg| arg == "--complete");
        let args = args
            .iter()
            .filter(|arg| *arg != "--complete")
            .collect::<Vec<_>>();
        require(
            args.len() == 1 || (args.len() == 2 && args[1] == "--stdin"),
            "usage: codec-bridge SOURCE.lsr [--stdin] [--complete]",
        )?;
        let mut source = String::new();
        if args.len() == 2 {
            std::io::stdin()
                .read_to_string(&mut source)
                .map_err(|e| e.to_string())?;
        } else {
            source = std::fs::read_to_string(&args[0]).map_err(|e| e.to_string())?;
        }
        if complete {
            complete::extract(&args[0], &source)
        } else {
            extract(&args[0], &source)
        }
    })();
    match result {
        Ok(ir) => println!("{}", ir.to_string_compact()),
        Err(error) => {
            eprintln!("unsupported extraction: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests;


--- FILE experiments/0002.000-verification/bridge/src/complete.rs SHA256 c1021c16ab68ca792a1bc87960b9598f0afe6033cc066cf24a79fde1b0782d7b ---
//! @ref LLP 0002.000#62-baselines-edits-and-measurements — the larger claim
//! package retains source control flow, absolute cursors, and buffer operations.

use super::*;
use laser_core::NodeId;
use laser_sema::{DefId, Res, types::IntKind};
use std::collections::BTreeSet;

fn resolved(tables: &Tables, node: NodeId) -> R<DefId> {
    match tables.res(node) {
        Some(Res::Def(def)) => Ok(def),
        _ => Err(format!(
            "missing checked binding resolution at node {}",
            node.0
        )),
    }
}

struct Complete<'a> {
    tables: &'a Tables,
    bindings: BTreeMap<DefId, String>,
    active_names: BTreeSet<String>,
    next_binding: usize,
    prefix: &'static str,
    output: Option<DefId>,
    allow_return_none: bool,
}

impl<'a> Complete<'a> {
    fn new(tables: &'a Tables, prefix: &'static str, allow_return_none: bool) -> Self {
        Self {
            tables,
            bindings: BTreeMap::new(),
            active_names: BTreeSet::new(),
            next_binding: 0,
            prefix,
            output: None,
            allow_return_none,
        }
    }

    fn ty(&self, ty: &Ty) -> R<String> {
        match ty {
            Ty::Int(kind)
                if matches!(
                    kind,
                    IntKind::I53 | IntKind::I64 | IntKind::U8 | IntKind::Size
                ) =>
            {
                Ok(kind.name().into())
            }
            Ty::Bool => Ok("bool".into()),
            Ty::Unit => Ok("()".into()),
            Ty::Never => Ok("never".into()),
            Ty::View {
                mutable: false,
                elem,
            } => Ok(format!("[]{}", self.ty(elem)?)),
            Ty::Adt { def, args } => {
                let name = &self.tables.def(*def).name;
                require(
                    matches!(name.as_str(), "List" | "Value"),
                    "unsupported nominal type",
                )?;
                if args.is_empty() {
                    Ok(name.clone())
                } else {
                    Ok(format!(
                        "{}<{}>",
                        name,
                        args.iter()
                            .map(|arg| self.ty(arg))
                            .collect::<R<Vec<_>>>()?
                            .join(",")
                    ))
                }
            }
            _ => Err(format!("unsupported complete expression type {ty:?}")),
        }
    }

    fn node_ty(&self, node: NodeId) -> R<String> {
        self.ty(self.tables.ty(node).ok_or("missing sema expression type")?)
    }

    fn bind(&mut self, name: &Ident, role: Option<&str>) -> R<(String, String, DefId)> {
        require(
            !self.active_names.contains(&name.name),
            "shadowing is unsupported in complete extraction",
        )?;
        let def = resolved(self.tables, name.id)?;
        require(
            !self.bindings.contains_key(&def),
            "binding introduced twice",
        )?;
        let normalized = match role {
            Some(role) => role.to_string(),
            None => {
                let name = format!("{}{}", self.prefix, self.next_binding);
                self.next_binding += 1;
                name
            }
        };
        let ty = self.ty(self
            .tables
            .def_types
            .get(&def)
            .ok_or("missing sema binding type")?)?;
        self.active_names.insert(name.name.clone());
        self.bindings.insert(def, normalized.clone());
        Ok((normalized, ty, def))
    }

    fn bind_pattern(&mut self, pat: &Pattern, role: Option<&str>) -> R<(String, String, DefId)> {
        match &pat.kind {
            PatternKind::Binding { name, sub: None } => self.bind(name, role),
            _ => Err("complete extraction requires a simple binding pattern".into()),
        }
    }

    fn variable(&self, expr: &Expr) -> R<(String, DefId)> {
        let ExprKind::Path(path) = &expr.kind else {
            return Err("expected a checked local variable".into());
        };
        // Sema records simple assignment destinations on the path, while reads
        // also copy that resolution to the enclosing expression.
        let def = resolved(self.tables, expr.id).or_else(|_| resolved(self.tables, path.id))?;
        Ok((
            self.bindings
                .get(&def)
                .ok_or("unbound or out-of-scope selected variable")?
                .clone(),
            def,
        ))
    }

    fn expr(&mut self, expr: &Expr) -> R<Json> {
        let mut node = object(vec![
            ("type", self.node_ty(expr.id)?.into()),
            ("span", span(expr.span)),
        ]);
        match &expr.kind {
            ExprKind::Lit(Lit::Int(value)) => {
                node.set("kind", "int");
                node.set("value", value.to_string());
            }
            ExprKind::Lit(Lit::Bool(value)) => {
                node.set("kind", "bool");
                node.set("value", *value);
            }
            ExprKind::Path(_) => {
                let (binding, _) = self.variable(expr)?;
                node.set("kind", "var");
                node.set("binding", binding);
            }
            ExprKind::Binary { op, lhs, rhs } => {
                require(
                    !matches!(op, BinOp::Div | BinOp::Rem),
                    "division/remainder unsupported in complete extraction",
                )?;
                node.set("kind", "binary");
                node.set("op", op.symbol());
                node.set("left", self.expr(lhs)?);
                node.set("right", self.expr(rhs)?);
            }
            ExprKind::Unary { op, expr: value } => {
                if let (UnOp::Neg, ExprKind::Lit(Lit::Int(raw))) = (op, &value.kind) {
                    // Pilot checks the signed literal directly: evaluating the
                    // positive magnitude first would falsely reject i64::MIN.
                    node.set("kind", "int");
                    node.set("value", format!("-{raw}"));
                    node.set("source_form", "negative_literal");
                } else {
                    node.set("kind", "unary");
                    node.set(
                        "op",
                        match op {
                            UnOp::Neg => "-",
                            UnOp::Not => "!",
                        },
                    );
                    node.set("value", self.expr(value)?);
                }
            }
            ExprKind::Cast { expr: value, ty } => {
                let target = type_name(ty)?;
                require(
                    matches!(target.as_str(), "i53" | "i64" | "u8" | "size"),
                    "unsupported complete cast target",
                )?;
                node.set("kind", "cast");
                node.set("to", target);
                node.set("value", self.expr(value)?);
            }
            ExprKind::If {
                cond,
                then,
                else_: Some(other),
            } => {
                node.set("kind", "if");
                node.set("condition", self.expr(cond)?);
                node.set("then", self.expr(one_expression(then)?)?);
                node.set("else", self.expr(one_expression(block(other)?)?)?);
            }
            ExprKind::Index { base, index } => {
                require(
                    matches!(self.node_ty(base.id)?.as_str(), "[]u8" | "List<u8>"),
                    "only byte-buffer indexing is supported",
                )?;
                self.variable(base)?;
                node.set("kind", "index");
                node.set("buffer", self.expr(base)?);
                node.set("index", self.expr(index)?);
            }
            ExprKind::MethodCall {
                receiver,
                method,
                turbofish,
                args,
            } if method.name == "len" && turbofish.is_empty() && args.is_empty() => {
                self.variable(receiver)?;
                let receiver_type = self.node_ty(receiver.id)?;
                require(
                    matches!(receiver_type.as_str(), "[]u8" | "List<u8>" | "List<Value>"),
                    "unsupported length receiver",
                )?;
                let method = self
                    .tables
                    .methods
                    .get(&expr.id)
                    .ok_or("missing checked len method")?;
                let expected = if receiver_type == "[]u8" {
                    "view.len"
                } else {
                    "list.len"
                };
                require(
                    self.tables.def(method.fn_def).builtin.as_deref() == Some(expected),
                    "length call did not resolve to the expected buffer primitive",
                )?;
                node.set("kind", "len");
                node.set("buffer", self.expr(receiver)?);
            }
            ExprKind::Call { callee, args } if is_name(callee, "Value.Int") && args.len() == 1 => {
                let def = resolved(self.tables, callee.id)?;
                require(
                    self.tables.def(def).kind == laser_sema::DefKind::Variant
                        && self.tables.def(def).name == "Int",
                    "selected constructor resolution changed",
                )?;
                node.set("kind", "value_int");
                node.set("value", self.expr(&args[0])?);
            }
            _ => {
                return Err(format!(
                    "unsupported complete expression at byte {}",
                    expr.span.start
                ));
            }
        }
        Ok(node)
    }

    fn scoped_block(&mut self, body: &Block) -> R<Vec<Json>> {
        let bindings = self.bindings.clone();
        let names = self.active_names.clone();
        let result = self.statements(body);
        self.bindings = bindings;
        self.active_names = names;
        result
    }

    fn statements(&mut self, body: &Block) -> R<Vec<Json>> {
        body.stmts.iter().map(|stmt| self.stmt(stmt)).collect()
    }

    fn stmt(&mut self, stmt: &Stmt) -> R<Json> {
        let mut node = object(vec![("span", span(stmt.span))]);
        match &stmt.kind {
            StmtKind::Let {
                mutable, pat, init, ..
            } => {
                let value = self.expr(init)?;
                let (binding, ty, _) = self.bind_pattern(pat, None)?;
                require(
                    !ty.starts_with('[') && !ty.starts_with("List<"),
                    "buffer aliases are unsupported",
                )?;
                node.set("kind", "let");
                node.set("binding", binding);
                node.set("type", ty);
                node.set("mutable", *mutable);
                node.set("value", value);
            }
            StmtKind::Assign { target, op, value } => {
                let (binding, def) = self.variable(target)?;
                require(
                    self.tables.def(def).mutable,
                    "assignment to immutable selected binding",
                )?;
                require(
                    op.is_none_or(|op| !matches!(op, BinOp::Div | BinOp::Rem)),
                    "unsupported compound assignment operator",
                )?;
                node.set("kind", "assign");
                node.set("binding", binding);
                node.set("type", self.node_ty(target.id)?);
                node.set("op", op.map_or(Json::Null, |op| op.symbol().into()));
                node.set("value", self.expr(value)?);
            }
            StmtKind::Expr(expr) => match &expr.kind {
                ExprKind::If { cond, then, else_ } => {
                    node.set("kind", "if");
                    node.set("condition", self.expr(cond)?);
                    node.set("then", array(self.scoped_block(then)?));
                    node.set(
                        "else",
                        match else_ {
                            Some(other) => array(self.scoped_block(block(other)?)?),
                            None => array(vec![]),
                        },
                    );
                }
                ExprKind::For {
                    label: None,
                    pat,
                    iter,
                    body,
                } => {
                    let ExprKind::Range { lo, hi, inclusive } = &iter.kind else {
                        return Err("selected for loop requires a numeric range".into());
                    };
                    let start = self.expr(lo)?;
                    let end = self.expr(hi)?;
                    let bindings = self.bindings.clone();
                    let names = self.active_names.clone();
                    let (binding, ty, _) = self.bind_pattern(pat, None)?;
                    require(
                        matches!(ty.as_str(), "i53" | "i64" | "u8" | "size"),
                        "unsupported range binder type",
                    )?;
                    let body_ir = self.scoped_block(body)?;
                    self.bindings = bindings;
                    self.active_names = names;
                    node.set("kind", "for");
                    node.set("binding", binding);
                    node.set("type", ty);
                    node.set("start", start);
                    node.set("end", end);
                    node.set("inclusive", *inclusive);
                    node.set("body", array(body_ir));
                }
                ExprKind::Return(_) => {
                    require(
                        self.allow_return_none,
                        "return None is unavailable in encoder",
                    )?;
                    return_none(expr)?;
                    node.set("kind", "return_none");
                }
                ExprKind::MethodCall {
                    receiver,
                    method,
                    turbofish,
                    args,
                } if method.name == "push" && turbofish.is_empty() && args.len() == 1 => {
                    let (_, def) = self.variable(receiver)?;
                    require(
                        Some(def) == self.output,
                        "only the selected output may be pushed",
                    )?;
                    let method = self
                        .tables
                        .methods
                        .get(&expr.id)
                        .ok_or("missing checked push method")?;
                    require(
                        self.tables.def(method.fn_def).builtin.as_deref() == Some("list.push"),
                        "push call did not resolve to list.push",
                    )?;
                    node.set("kind", "push");
                    node.set("buffer", self.expr(receiver)?);
                    node.set("value", self.expr(&args[0])?);
                }
                _ => {
                    return Err(format!(
                        "unsupported complete statement expression at byte {}",
                        expr.span.start
                    ));
                }
            },
            _ => {
                return Err(format!(
                    "unsupported complete statement at byte {}",
                    stmt.span.start
                ));
            }
        }
        Ok(node)
    }

    fn parameter(&mut self, param: &Param, role: &str) -> R<Json> {
        let (binding, ty, def) = self.bind(&param.name, Some(role))?;
        if role == "out" {
            self.output = Some(def);
        }
        Ok(object(vec![
            ("binding", binding.into()),
            ("type", ty.into()),
            (
                "mode",
                match param.mode {
                    ParamMode::Default => "default",
                    ParamMode::Inout => "inout",
                    _ => return Err("unsupported parameter mode".into()),
                }
                .into(),
            ),
        ]))
    }
}

fn encode(item: &Item, tables: &Tables) -> R<Json> {
    let function = validate_function(
        item,
        &[
            ("[]Value", ParamMode::Default),
            ("List<u8>", ParamMode::Inout),
        ],
        None,
    )?;
    let input = &function.params[0].name.name;
    let (value, iter, outer) = for_loop(one_expression(function_body(function)?)?)?;
    require(is_name(iter, input), "encoder outer iteration changed")?;
    let (scrutinee, arms) = match_arms(one_expression(outer)?)?;
    require(
        is_name(scrutinee, value) && arms.len() == 4,
        "encoder dispatch changed",
    )?;
    variant(&arms[0].pat, "Value.Null", 0)?;
    variant(&arms[1].pat, "Value.Bool", 1)?;
    variant(&arms[2].pat, "Value.Int", 1)?;
    variant(&arms[3].pat, "Value.String", 1)?;
    let PatternKind::TupleStruct { fields, .. } = &arms[2].pat.kind else {
        return Err("expected integer payload binding".into());
    };
    let mut ex = Complete::new(tables, "e", false);
    let parameters = array(vec![
        ex.parameter(&function.params[0], "values")?,
        ex.parameter(&function.params[1], "out")?,
    ]);
    let (_, ty, _) = ex.bind_pattern(&fields[0], Some("n"))?;
    require(ty == "i64", "integer branch payload type changed")?;
    let body = block(&arms[2].body)?;
    let body_ir = ex.statements(body)?;
    Ok(object(vec![
        ("parameters", parameters),
        (
            "entry",
            object(vec![
                ("integer", "n".into()),
                ("output", "out".into()),
                ("input", "values".into()),
                ("selected_variant", "Value.Int".into()),
                (
                    "outer_iteration",
                    "for value in values; one selected element with payload n".into(),
                ),
            ]),
        ),
        ("body", array(body_ir)),
        ("selected_span", span(body.span)),
    ]))
}

fn decode(item: &Item, tables: &Tables) -> R<Json> {
    let function = validate_function(
        item,
        &[("[]u8", ParamMode::Default)],
        Some("Option<List<Value>>"),
    )?;
    let outer = function_body(function)?;
    require(
        outer.stmts.len() == 4,
        "decoder envelope statement count changed",
    )?;
    let (values, values_init) = let_binding(&outer.stmts[0], true, Some("List<Value>"))?;
    empty_call(values_init, "List.empty")?;
    let (offset, offset_init) = let_binding(&outer.stmts[1], true, Some("size"))?;
    let (condition, while_body) = match &expression(&outer.stmts[2])?.kind {
        ExprKind::While {
            label: None,
            cond,
            body,
        } => (cond.as_ref(), body),
        _ => return Err("expected canonical decoder while envelope".into()),
    };
    require(
        while_body.stmts.len() == 3,
        "decoder dispatch statement count changed",
    )?;
    let (tag_name, tag_read) = let_binding(&while_body.stmts[0], false, None)?;
    let advance = add_assign(&while_body.stmts[1], offset)?;
    let (tag_expr, arms) = match_arms(expression(&while_body.stmts[2])?)?;
    require(
        is_name(tag_expr, tag_name) && arms.len() == 5,
        "decoder tag dispatch changed",
    )?;
    for (arm, expected) in arms[..4].iter().zip(0..4u128) {
        require(
            matches!(arm.pat.kind, PatternKind::Lit(Lit::Int(value)) if value == expected),
            "decoder tag selector changed",
        )?;
    }
    require(
        matches!(arms[4].pat.kind, PatternKind::Wild),
        "decoder fallback changed",
    )?;
    return_none(&arms[4].body)?;
    let tail = call(expression(&outer.stmts[3])?, "Some", 1)?;
    require(is_name(&tail[0], values), "decoder completion changed")?;
    require(
        literal(offset_init)? == 0 && literal(advance)? == 1,
        "decoder initial cursor/tag advance changed",
    )?;
    let ExprKind::Binary {
        op: BinOp::Lt,
        lhs,
        rhs,
    } = &condition.kind
    else {
        return Err("decoder while condition changed".into());
    };
    require(is_name(lhs, offset), "decoder while cursor changed")?;
    let input = &function.params[0].name.name;
    match &rhs.kind {
        ExprKind::MethodCall {
            receiver,
            method,
            turbofish,
            args,
        } => require(
            is_name(receiver, input)
                && method.name == "len"
                && turbofish.is_empty()
                && args.is_empty(),
            "decoder while length changed",
        )?,
        _ => return Err("decoder while length changed".into()),
    }
    match &tag_read.kind {
        ExprKind::Index { base, index } => require(
            is_name(base, input) && is_name(index, offset),
            "decoder tag read changed",
        )?,
        _ => return Err("decoder tag read changed".into()),
    }
    let mut ex = Complete::new(tables, "d", true);
    let parameters = array(vec![ex.parameter(&function.params[0], "input")?]);
    let StmtKind::Let {
        pat: values_pat, ..
    } = &outer.stmts[0].kind
    else {
        unreachable!()
    };
    let (value_binding, value_type, value_def) = ex.bind_pattern(values_pat, Some("values"))?;
    ex.output = Some(value_def);
    let empty = object(vec![
        ("kind", "empty_list".into()),
        ("type", value_type.clone().into()),
        ("span", span(values_init.span)),
    ]);
    let initial_values = object(vec![
        ("kind", "let".into()),
        ("span", span(outer.stmts[0].span)),
        ("binding", value_binding.into()),
        ("type", value_type.into()),
        ("mutable", true.into()),
        ("value", empty),
    ]);
    let init_expr = ex.expr(offset_init)?;
    let StmtKind::Let {
        pat: offset_pat, ..
    } = &outer.stmts[1].kind
    else {
        unreachable!()
    };
    let (offset_binding, offset_type, _) = ex.bind_pattern(offset_pat, Some("offset"))?;
    let initial_offset = object(vec![
        ("kind", "let".into()),
        ("span", span(outer.stmts[1].span)),
        ("binding", offset_binding.into()),
        ("type", offset_type.into()),
        ("mutable", true.into()),
        ("value", init_expr),
    ]);
    let condition_ir = ex.expr(condition)?;
    let tag_ir = ex.expr(tag_read)?;
    let StmtKind::Let { pat: tag_pat, .. } = &while_body.stmts[0].kind else {
        unreachable!()
    };
    let (tag_binding, tag_type, _) = ex.bind_pattern(tag_pat, Some("tag"))?;
    let tag_stmt = object(vec![
        ("kind", "let".into()),
        ("span", span(while_body.stmts[0].span)),
        ("binding", tag_binding.into()),
        ("type", tag_type.into()),
        ("mutable", false.into()),
        ("value", tag_ir),
    ]);
    let advance_stmt = ex.stmt(&while_body.stmts[1])?;
    let body = block(&arms[2].body)?;
    let body_ir = ex.statements(body)?;
    Ok(object(vec![
        ("parameters", parameters),
        ("entry", object(vec![
            ("input", "input".into()), ("output", "values".into()), ("cursor", "offset".into()), ("tag", "tag".into()),
            ("selected_tag", 2u32.into()),
            ("cursor_position", "after tag advance; absolute in input".into()),
            ("relation", "1 <= offset <= input.len(); input[offset - 1] == 2; values is the prior output prefix".into()),
        ])),
        ("envelope", object(vec![
            ("initial", array(vec![initial_values, initial_offset])),
            ("condition", condition_ir),
            ("dispatch_prefix", array(vec![tag_stmt, advance_stmt])),
            ("completion", "Some(values)".into()),
        ])),
        ("body", array(body_ir)),
        ("selected_span", span(body.span)),
    ]))
}

fn checked_source(source: &str) -> R<(File, Tables)> {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut diagnostics);
    require(
        diagnostics.items.is_empty(),
        &format!("parser diagnostics: {:?}", diagnostics.items),
    )?;
    let profile = file.profile.as_ref().ok_or("systems profile required")?;
    require(
        profile.name.name == "profile"
            && matches!(profile.args.as_slice(), [AttrArg::Ident(i)] if i.name == "systems"),
        "unexpected source profile",
    )?;
    require(
        file.items.len() == 3,
        "only Value, encode, decode are supported; extra declarations could shadow primitives",
    )?;
    let item = &file.items[0];
    validate_attrs(item, true)?;
    let ItemKind::Enum(value) = &item.kind else {
        return Err("expected Value enum first".into());
    };
    require(
        item.is_pub
            && value.name.name == "Value"
            && value.generics.is_empty()
            && value.variants.len() == 4,
        "Value enum changed",
    )?;
    for (variant, (name, expected)) in value.variants.iter().zip([
        ("Null", None),
        ("Bool", Some("bool")),
        ("Int", Some("i64")),
        ("String", Some("string")),
    ]) {
        require(variant.name.name == name, "Value variants changed")?;
        match (&variant.payload, expected) {
            (VariantPayload::Unit, None) => {}
            (VariantPayload::Tuple(types), Some(expected)) if types.len() == 1 => require(
                type_name(&types[0])? == expected,
                "Value payload type changed",
            )?,
            _ => return Err("Value payload shape changed".into()),
        }
    }
    require(
        file.items[1].name().is_some_and(|n| n.name == "encode")
            && file.items[2].name().is_some_and(|n| n.name == "decode"),
        "expected unique encode/decode functions",
    )?;
    let tables = laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    require(
        !diagnostics.has_errors(),
        &format!("semantic diagnostics: {:?}", diagnostics.items),
    )?;
    Ok((file, tables))
}

pub(super) fn extract(path: &str, source: &str) -> R<Json> {
    let (file, tables) = checked_source(source)?;
    let mut ranges = Json::object();
    for kind in [IntKind::I53, IntKind::I64, IntKind::U8, IntKind::Size] {
        let (low, high) = kind.range();
        ranges.set(
            kind.name(),
            object(vec![
                ("minimum", low.to_string().into()),
                ("maximum", high.to_string().into()),
            ]),
        );
    }
    Ok(object(vec![
        ("schema", "laser-codec-integer-complete-ir-v1".into()),
        ("source", object(vec![("path", path.into()), ("bytes", source.len().into()), ("hash_bound_externally", true.into())])),
        ("integer_ranges", ranges),
        ("encode", encode(&file.items[1], &tables).map_err(|e| format!("complete encode: {e}"))?),
        ("decode", decode(&file.items[2], &tables).map_err(|e| format!("complete decode: {e}"))?),
        ("scope", array([
            "All selected Value.Int encoder and tag-2 decoder branch statements, including guards, checked intermediates, absolute indices, cursor writes, early None, and output pushes are represented in source order",
            "Decoder entry is one whole-function while iteration after its validated tag read/advance, with arbitrary prior values and absolute cursor; outer traversal and other arm bodies are not translated",
            "Input storage is valid and disjoint from exclusively writable output; consumer must state host admission and fatal HostAbort outcomes explicitly; no general heap or whole heterogeneous decoder theorem",
        ].map(string).to_vec())),
        ("trust", array([
            "Trusted source translation, not a proved compiler correspondence: laser-syntax, laser-sema, this bridge, Python SHA256 binding, and primitive interpretation remain trusted",
            "Expression and statement spans identify exact source syntax; normalized bindings use checked sema DefIds and lexical scope; unsupported forms fail extraction",
            "Every arithmetic/cast/shift intermediate requires actual typed Pilot checks, and every absolute read requires bounds checks before observation",
        ].map(string).to_vec())),
    ]))
}

#[cfg(test)]
mod tests;


--- FILE experiments/0002.000-verification/complete/semantics.py SHA256 b5956a2200c6ea287609f7d1c77a8f52c31d4e1442bf07924dbbc6c45ef360de ---
"""Outcome-complete, source-IR interpreter for the selected integer branches.

This is isolated research tooling. It does not prove its correspondence to Pilot.
Numeric BV128 values represent Pilot's signed i128 storage, including unchecked
usize-to-size length results. Every source arithmetic result is checked before
use; widened BV256 avoids mistaking wrapped arithmetic for a valid result.
"""
from __future__ import annotations

import copy
import hashlib
import json
from dataclasses import dataclass, field
from pathlib import Path

import z3

WIDTH = 128
SIZE_MAX = (1 << 53) - 1
USIZE_MAX = (1 << 64) - 1
MIN_I64, MAX_I64 = -(1 << 63), (1 << 63) - 1
RANGES = {"i64": (MIN_I64, MAX_I64), "i53": (-SIZE_MAX, SIZE_MAX),
          "size": (0, SIZE_MAX), "u8": (0, 255)}
BITS = {"i64": 64, "i53": 54, "size": 53, "u8": 8}


def canonical_hash(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def load_ir(path):
    ir = json.loads(Path(path).read_text())
    if ir.get("schema") != "laser-codec-integer-complete-ir-v1":
        raise ValueError("unsupported complete branch IR schema")
    source = Path(ir["source"]["path"])
    if hashlib.sha256(source.read_bytes()).hexdigest() != ir["source"]["sha256"]:
        raise ValueError("source/IR hash mismatch")
    recorded = ir.get("ir_sha256")
    unsigned = {k: v for k, v in ir.items() if k != "ir_sha256"}
    if recorded != canonical_hash(unsigned):
        raise ValueError("complete IR hash mismatch")
    expected_ranges = {kind: {"minimum": str(low), "maximum": str(high)} for kind, (low, high) in RANGES.items()}
    if ir.get("integer_ranges") != expected_ranges:
        raise ValueError("source integer primitive ranges differ from frozen complete model")
    if ir["decode"]["entry"]["selected_tag"] != 2 or ir["encode"]["entry"]["selected_variant"] != "Value.Int":
        raise ValueError("complete theorem requires the selected integer branch/tag2")
    return ir


def conjunction(items):
    return z3.simplify(z3.And(*items))


def disjunction(items):
    return z3.simplify(z3.Or(*items))


def live(path):
    return not z3.is_false(z3.simplify(path)) if isinstance(path, z3.AstRef) else bool(path)


@dataclass
class Buffer:
    name: str
    contents: object
    length: object
    kind: str


@dataclass
class State:
    env: dict
    path: object = True
    status: str = "Continue"
    trap: str | None = None
    span: object = None
    reads: list = field(default_factory=list)
    pushes: list = field(default_factory=list)
    steps: list = field(default_factory=list)

    def fork(self):
        return State(dict(self.env), self.path, self.status, self.trap, self.span,
                     list(self.reads), list(self.pushes), list(self.steps))


class Machine:
    def __init__(self, symbolic=True):
        self.symbolic = symbolic
        self.terminals = []
        self.checks = []
        self.allocations = []
        self.resource_outcomes = []
        if symbolic:
            # The complete prior Value prefix includes every enum variant.
            value = z3.Datatype("CompleteCodecValue")
            value.declare("VNull")
            value.declare("VBool", ("bool_value", z3.BoolSort()))
            value.declare("VInt", ("int_value", z3.BitVecSort(64)))
            value.declare("VString", ("string_value", z3.StringSort()))
            self.value_sort = value.create()

    def num(self, value):
        return z3.BitVecVal(value, WIDTH) if self.symbolic else int(value)

    def truth(self, value):
        return z3.BoolVal(value) if self.symbolic else bool(value)

    def both(self, *values):
        return conjunction(values) if self.symbolic else all(values)

    def negate(self, value):
        return z3.Not(value) if self.symbolic else not value

    def bounded(self, value, low, high):
        return self.both(value >= self.num(low), value <= self.num(high))

    def constrain(self, state, predicate):
        branch = state.fork()
        branch.path = self.both(branch.path, predicate)
        return branch

    def check(self, state, predicate, code, label, span):
        before = state.path
        self.checks.append({"path": before, "condition": predicate, "kind": label,
                            "code": code, "span": span})
        failed = self.constrain(state, self.negate(predicate))
        if live(failed.path):
            failed.status, failed.trap, failed.span = "Trap", code, span
            self.terminals.append(failed)
        state.path = self.both(before, predicate)

    def checked(self, state, raw, type_, label, span):
        low, high = RANGES[type_]
        if self.symbolic and raw.size() == 256:
            good = self.both(raw >= z3.BitVecVal(low, 256), raw <= z3.BitVecVal(high, 256))
            self.check(state, good, "E_OVERFLOW", label + ":" + type_, span)
            return z3.simplify(z3.Extract(127, 0, raw))
        self.check(state, self.bounded(raw, low, high), "E_OVERFLOW", label + ":" + type_, span)
        return z3.simplify(raw) if self.symbolic else raw

    def binary(self, state, op, left, right, type_, span):
        if op in ("==", "!=", "<", "<=", ">", ">="):
            return {"==": lambda: left == right, "!=": lambda: left != right,
                    "<": lambda: left < right, "<=": lambda: left <= right,
                    ">": lambda: left > right, ">=": lambda: left >= right}[op]()
        if op in ("&&", "||"):
            return self.both(left, right) if op == "&&" else self.negate(self.both(self.negate(left), self.negate(right)))
        if op in ("+", "-", "*"):
            a = z3.SignExt(128, left) if self.symbolic else left
            b = z3.SignExt(128, right) if self.symbolic else right
            raw = {"+": lambda: a + b, "-": lambda: a - b, "*": lambda: a * b}[op]()
            return self.checked(state, raw, type_, op, span)
        if op in (">>", "<<"):
            self.check(state, self.bounded(right, 0, BITS[type_] - 1), "E_OVERFLOW", "shift-count:" + type_, span)
            if self.symbolic:
                raw = left >> right if op == ">>" else z3.SignExt(128, left) << z3.ZeroExt(128, right)
            else:
                raw = (left >> right if op == ">>" else left << right) if 0 <= right < BITS[type_] else 0
            return self.checked(state, raw, type_, op, span)
        if op in ("&", "|", "^"):
            raw = {"&": lambda: left & right, "|": lambda: left | right, "^": lambda: left ^ right}[op]()
            return self.checked(state, raw, type_, op, span)
        raise ValueError("unsupported binary operator " + op)

    def allocation(self, state, primitive, span):
        # Resource failure is fatal Rust host failure, never a catchable Laser trap.
        self.allocations.append({"path": state.path, "primitive": primitive, "span": span,
                                 "completed_pushes": len(state.pushes)})

    def host_abort_point(self, state, transition, span):
        if self.symbolic and live(state.path):
            snapshot = state.fork()
            snapshot.status, snapshot.trap, snapshot.span = "HostAbort", "fatal host resource failure", span
            self.resource_outcomes.append({"transition": transition, "state": snapshot})

    def expr(self, node, state):
        if not live(state.path):
            return []
        kind, span, type_ = node["kind"], node.get("span"), node["type"]
        self.host_abort_point(state, "evaluate " + kind, span)
        if kind == "int":
            return [(state, self.checked(state, self.num(int(node["value"])), type_, "literal", span))]
        if kind == "bool":
            return [(state, self.truth(node["value"]))]
        if kind == "var":
            return [(state, state.env[node["binding"]])]
        if kind == "empty_list":
            self.allocation(state, "list.empty", span)
            contents = z3.K(z3.BitVecSort(WIDTH), self.value_sort.VNull) if self.symbolic else []
            return [(state, Buffer("values", contents, self.num(0), "Value"))]
        if kind in ("cast", "unary", "value_int", "len"):
            child = node["buffer"] if kind == "len" else node["value"]
            answer = []
            for branch, value in self.expr(child, state):
                if kind == "len":
                    result = value.length  # Value::size does not check its range.
                elif kind == "cast":
                    result = self.checked(branch, value, node["to"], "cast", span)
                elif kind == "value_int":
                    result = self.value_sort.VInt(z3.Extract(63, 0, value)) if self.symbolic else {"Int": value}
                    self.allocation(branch, "Value.Int constructor payload", span)
                elif node["op"] == "-":
                    wide = -z3.SignExt(128, value) if self.symbolic else -value
                    result = self.checked(branch, wide, type_, "negate", span)
                elif node["op"] == "!":
                    if type_ == "bool":
                        result = self.negate(value)
                    else:
                        raw = ~value
                        if type_ in ("u8", "size"):
                            raw = raw & self.num(RANGES[type_][1])
                        result = self.checked(branch, raw, type_, "not", span)
                else:
                    raise ValueError("unsupported unary operator")
                answer.append((branch, result))
            return answer
        if kind == "binary":
            answer = []
            for branch, left in self.expr(node["left"], state):
                if node["op"] in ("&&", "||"):
                    take = left if node["op"] == "&&" else self.negate(left)
                    skip = self.constrain(branch, self.negate(take))
                    if live(skip.path):
                        answer.append((skip, self.truth(node["op"] == "||")))
                    branch = self.constrain(branch, take)
                for done, right in self.expr(node["right"], branch):
                    answer.append((done, self.binary(done, node["op"], left, right, type_, span)))
            return answer
        if kind == "if":
            answer = []
            for branch, condition in self.expr(node["condition"], state):
                answer.extend(self.expr(node["then"], self.constrain(branch, condition)))
                answer.extend(self.expr(node["else"], self.constrain(branch, self.negate(condition))))
            return answer
        if kind == "index":
            answer = []
            for branch, buffer in self.expr(node["buffer"], state):
                for done, index in self.expr(node["index"], branch):
                    good = self.both(index >= self.num(0), index <= self.num(USIZE_MAX), index < buffer.length)
                    self.check(done, good, "E_INDEX_OUT_OF_RANGE", "input-bounds", span)
                    if not live(done.path):
                        continue
                    value = z3.ZeroExt(120, z3.Select(buffer.contents, index)) if self.symbolic else buffer.contents[index]
                    done.reads.append({"index": index, "value": value, "span": span})
                    answer.append((done, value))
            return answer
        raise ValueError("unsupported expression " + kind)

    def block(self, statements, states):
        for statement in statements:
            states = [result for state in states if live(state.path) for result in self.stmt(statement, state)]
        return states

    def stmt(self, node, state):
        state.steps.append(node.get("span"))
        kind, span = node["kind"], node.get("span")
        self.host_abort_point(state, "statement " + kind, span)
        if kind in ("let", "assign"):
            # Assignment target reservation and old compound value precede RHS.
            old = state.env.get(node["binding"])
            answer = []
            for branch, value in self.expr(node["value"], state):
                if kind == "assign" and node["op"] is not None:
                    value = self.binary(branch, node["op"], old, value, node["type"], span)
                branch.env[node["binding"]] = value
                answer.append(branch)
            return answer
        if kind == "if":
            answer = []
            for branch, condition in self.expr(node["condition"], state):
                answer.extend(self.block(node["then"], [self.constrain(branch, condition)]))
                answer.extend(self.block(node["else"], [self.constrain(branch, self.negate(condition))]))
            return answer
        if kind == "return_none":
            state.status = "None"
            self.terminals.append(state)
            return []
        if kind == "push":
            answer = []
            for branch, buffer in self.expr(node["buffer"], state):
                for done, value in self.expr(node["value"], branch):
                    self.allocation(done, "list.push argument/receiver cloning and Vec growth", span)
                    # Actual Vec cannot append after usize::MAX; that is fatal host
                    # capacity failure, not an invented E_OVERFLOW Laser trap.
                    can_append = buffer.length < self.num(USIZE_MAX)
                    fatal = self.constrain(done, self.negate(can_append))
                    if live(fatal.path):
                        fatal.status, fatal.trap, fatal.span = "HostAbort", "capacity overflow", span
                        self.terminals.append(fatal)
                    done.path = self.both(done.path, can_append)
                    item = z3.Extract(7, 0, value) if self.symbolic and buffer.kind == "u8" else value
                    if self.symbolic:
                        contents = z3.Store(buffer.contents, buffer.length, item)
                    else:
                        contents = [*buffer.contents, item]
                    done.env[buffer.name] = Buffer(buffer.name, contents, buffer.length + self.num(1), buffer.kind)
                    done.pushes.append({"buffer": buffer.name, "index": buffer.length, "value": value, "span": span})
                    self.host_abort_point(done, "completed push writeback", span)
                    answer.append(done)
            return answer
        if kind == "for":
            answer = []
            for branch, start in self.expr(node["start"], state):
                for ready, end in self.expr(node["end"], branch):
                    if self.symbolic:
                        start, end = z3.simplify(start), z3.simplify(end)
                        if not z3.is_bv_value(start) or not z3.is_bv_value(end):
                            raise ValueError("complete expansion requires source-constant loop bounds")
                        lo, hi = start.as_signed_long(), end.as_signed_long()
                    else:
                        lo, hi = start, end
                    hi += int(node["inclusive"])
                    if hi - lo > 256:
                        raise ValueError("source loop exceeds experiment expansion resource limit; no proof claimed")
                    states = [ready]
                    for i in range(lo, hi):
                        for current in states:
                            current.env[node["binding"]] = self.num(i)
                        states = self.block(node["body"], states)
                    answer.extend(states)
            return answer
        raise ValueError("unsupported statement " + kind)

    def execute(self, body, env, path=True):
        active = self.block(body, [State(env, self.truth(True) if path is True else path)])
        for state in active:
            self.host_abort_point(state, "leave selected branch", None)
        return [*self.terminals, *[state for state in active if live(state.path)]]


def concrete_result(ir, branch, *, n=None, input=None, offset=1, output=None):
    """Successful-host differential API. Offset is absolute, immediately after tag.

    Result retains Continue/None/Trap/HostAbort, cursor, prior prefix, exact pushes,
    successful reads, and source spans. Host allocation aborts are not sampled.
    """
    machine = Machine(False)
    output = [] if output is None else copy.deepcopy(output)
    if branch == "encode":
        if type(n) is not int or not MIN_I64 <= n <= MAX_I64 or any(type(x) is not int or not 0 <= x <= 255 for x in output):
            raise ValueError("invalid typed encoder entry")
        env = {"n": n, "out": Buffer("out", output, len(output), "u8")}
        target = "out"
    elif branch == "decode":
        if not input or not 1 <= offset <= len(input) or input[offset - 1] != 2 or any(type(x) is not int or not 0 <= x <= 255 for x in input):
            raise ValueError("invalid selected decoder entry")
        env = {"input": Buffer("input", list(input), len(input), "u8"), "values": Buffer("values", output, len(output), "Value"), "offset": offset, "tag": 2}
        target = "values"
    else:
        raise ValueError("branch must be encode or decode")
    outcomes = machine.execute(ir[branch]["body"], env)
    selected = [state for state in outcomes if live(state.path)]
    if len(selected) != 1:
        raise ValueError("concrete interpretation did not produce exactly one outcome")
    state = selected[0]
    return {"status": state.status, "trap": state.trap, "offset": state.env.get("offset"),
            "output": state.env[target].contents, "pushes": state.pushes,
            "reads": state.reads, "span": state.span, "steps": state.steps}


def concrete_batch(ir, request):
    """Use the independent Pilot oracle's JSON case schema without an IR rebase."""
    answers = []
    for case in request["cases"]:
        branch = case["kind"]
        arguments = {"output": case.get("output", [])}
        if branch == "encode":
            arguments["n"] = int(case["n"])
        else:
            arguments.update(input=case["input"], offset=int(case["offset"]))
        result = concrete_result(ir, branch, **arguments)
        output = [{"kind": "Int", "value": str(value["Int"])}
                  if isinstance(value, dict) and set(value) == {"Int"} else value for value in result["output"]]
        answers.append({"status": result["status"], "trap": result["trap"],
                        "offset": str(result["offset"]) if result["offset"] is not None else None,
                        "output": output, "input": case.get("input"), "span": result["span"],
                        "reads": result["reads"], "pushes": result["pushes"]})
    return {"schema": "laser-complete-concrete-model-v1", "ir_sha256": ir["ir_sha256"], "cases": answers}


if __name__ == "__main__":
    import argparse
    import sys
    parser = argparse.ArgumentParser()
    parser.add_argument("--ir", required=True)
    parser.add_argument("--cases", default="-")
    arguments = parser.parse_args()
    request = json.load(sys.stdin) if arguments.cases == "-" else json.loads(Path(arguments.cases).read_text())
    print(json.dumps(concrete_batch(load_ir(arguments.ir), request)))


--- FILE experiments/0002.000-verification/complete/proofs.py SHA256 8216688f350627289e1a7933e3e975883427ac0268fe8954c2b39c512bd22bdb ---
#!/usr/bin/env python3
"""Universal solver-trusted proofs for complete source-selected integer branches."""
from __future__ import annotations

import argparse
import gzip
import hashlib
import importlib.metadata
import json
import platform
import resource
import sys
import time
from pathlib import Path

import z3

from semantics import (Buffer, Machine, MAX_I64, MIN_I64, SIZE_MAX, USIZE_MAX, WIDTH,
                       canonical_hash, conjunction, disjunction, load_ir)


def encoder(ir, n, prefix="enc", length=None):
    machine = Machine()
    length = machine.num(0) if length is None else length
    contents = z3.Array(prefix + "_prefix", z3.BitVecSort(WIDTH), z3.BitVecSort(8))
    initial = Buffer("out", contents, length, "u8")
    outcomes = machine.execute(ir["encode"]["body"], {"n": n, "out": initial})
    return {"machine": machine, "outcomes": outcomes, "initial": initial, "n": n}


def decoder(ir, prefix="dec", length=None, cursor=None, output_length=None, contents=None):
    machine = Machine()
    length = z3.BitVec(prefix + "_length", WIDTH) if length is None else length
    cursor = z3.BitVec(prefix + "_cursor", WIDTH) if cursor is None else cursor
    output_length = z3.BitVec(prefix + "_output_length", WIDTH) if output_length is None else output_length
    contents = z3.Array(prefix + "_input", z3.BitVecSort(WIDTH), z3.BitVecSort(8)) if contents is None else contents
    output = z3.Array(prefix + "_values", z3.BitVecSort(WIDTH), machine.value_sort)
    input_ = Buffer("input", contents, length, "u8")
    initial = Buffer("values", output, output_length, "Value")
    outcomes = machine.execute(ir["decode"]["body"], {"input": input_, "values": initial,
                                                       "offset": cursor, "tag": machine.num(2)})
    domain = conjunction([machine.bounded(length, 1, USIZE_MAX),
                          machine.bounded(cursor, 1, SIZE_MAX), cursor <= length,
                          z3.Select(contents, cursor - machine.num(1)) == z3.BitVecVal(2, 8),
                          machine.bounded(output_length, 0, USIZE_MAX)])
    return {"machine": machine, "outcomes": outcomes, "initial": initial, "input": input_,
            "cursor": cursor, "length": length, "output_length": output_length, "domain": domain}


def encoded_bytes(bundle):
    """Read the first nine output positions on actual continuing paths.

    The specification separately checks length/push count. Wrong-size supported
    programs therefore produce failed obligations rather than being excluded.
    """
    machine = bundle["machine"]
    good = [state for state in bundle["outcomes"] if state.status == "Continue"]
    answer = []
    for i in range(9):
        value = machine.num(0)
        for state in reversed(good):
            item = z3.ZeroExt(120, z3.Select(state.env["out"].contents, bundle["initial"].length + machine.num(i)))
            value = z3.If(state.path, item, value)
        answer.append(z3.simplify(value))
    return answer


def lex_lt(left, right):
    return disjunction(conjunction([*[left[j] == right[j] for j in range(i)], left[i] < right[i]])
                       for i in range(len(left)))


def canonical_bytes(n):
    bits = z3.Extract(63, 0, n) ^ z3.BitVecVal(1 << 63, 64)
    return [z3.BitVecVal(2, WIDTH), *[z3.ZeroExt(120, z3.Extract(63 - 8 * i, 56 - 8 * i, bits)) for i in range(8)]]


def payload_value(contents, cursor):
    raw = z3.Concat(*[z3.Select(contents, cursor + z3.BitVecVal(i, WIDTH)) for i in range(8)])
    return raw ^ z3.BitVecVal(1 << 63, 64)


class Checker:
    def __init__(self, seed=17, timeout_ms=10000):
        self.seed, self.timeout_ms = seed, timeout_ms
        self.queries, self.proved = [], {}

    def prove(self, name, assumptions, theorem, dependencies=(), witness=()):
        missing = [dep for dep in dependencies if dep not in self.proved]
        if missing:
            self.queries.append({"name": name, "status": "dependency-unproved", "dependencies": list(dependencies),
                                 "missing": missing, "wall_seconds": 0, "cpu_seconds": 0})
            return False
        solver = z3.Solver()
        solver.set(timeout=self.timeout_ms, random_seed=self.seed)
        solver.add(*assumptions, z3.Not(theorem))
        smt = solver.to_smt2()
        start, cpu = time.perf_counter(), time.process_time()
        status = solver.check()
        result = {"name": name, "status": "proved" if status == z3.unsat else "counterexample" if status == z3.sat else "unknown",
                  "dependencies": list(dependencies), "wall_seconds": time.perf_counter() - start,
                  "cpu_seconds": time.process_time() - cpu, "seed": self.seed, "timeout_ms": self.timeout_ms,
                  "smt2_sha256": hashlib.sha256(smt.encode()).hexdigest(), "smt2_bytes": len(smt.encode()),
                  "statistics": str(solver.statistics()), "_smt2": smt}
        if status == z3.sat:
            model = solver.model()
            result["counterexample"] = str(model)
            result["witness"] = {label: str(model.eval(value, model_completion=True)) for label, value in witness}
        elif status == z3.unknown:
            result["reason"] = solver.reason_unknown()
        else:
            self.proved[name] = z3.Implies(conjunction(assumptions), theorem)
        self.queries.append(result)
        print(json.dumps({"query": name, "status": result["status"], "wall_seconds": result["wall_seconds"]}), file=sys.stderr, flush=True)
        return status == z3.unsat

    def satisfiable(self, name, assumptions, witness=()):
        # Nonvacuity is an existence query, deliberately distinct from a proof.
        solver = z3.Solver()
        solver.set(timeout=self.timeout_ms, random_seed=self.seed)
        solver.add(*assumptions)
        start, cpu = time.perf_counter(), time.process_time()
        status = solver.check()
        smt = solver.to_smt2()
        result = {"name": name, "status": "satisfiable" if status == z3.sat else "inconsistent" if status == z3.unsat else "unknown",
                  "query_kind": "nonvacuity", "dependencies": [], "wall_seconds": time.perf_counter() - start,
                  "cpu_seconds": time.process_time() - cpu, "_smt2": smt,
                  "smt2_sha256": hashlib.sha256(smt.encode()).hexdigest(), "smt2_bytes": len(smt.encode())}
        if status == z3.sat:
            result["witness"] = {label: str(solver.model().eval(value, model_completion=True)) for label, value in witness}
        elif status == z3.unknown:
            result["reason"] = solver.reason_unknown()
        self.queries.append(result)

    def goal(self, goal, statement, names):
        selected = [q for q in self.queries if q["name"] in names]
        statuses = {q["status"] for q in selected}
        status = next((s for s in ("counterexample", "unknown", "dependency-unproved") if s in statuses), "proved")
        if not names or len(selected) != len(names):
            status = "unsupported"
        return {"goal": goal, "status": status, "statement": statement, "queries": names,
                "wall_seconds": sum(q["wall_seconds"] for q in selected)}


def status_path(bundle, status, trap=None):
    return disjunction(state.path for state in bundle["outcomes"]
                       if state.status == status and (trap is None or state.trap == trap))


def all_paths(bundle, predicate):
    return conjunction(z3.Implies(state.path, predicate(state)) for state in bundle["outcomes"])


def no_trap(bundle, code=None):
    return z3.Not(status_path(bundle, "Trap", code))


def prove_complete(ir, checker):
    n64, m64 = z3.BitVecs("integer_n integer_m", 64)
    n, m = z3.SignExt(64, n64), z3.SignExt(64, m64)
    enc = encoder(ir, n)
    other = encoder(ir, m, "other")
    machine = enc["machine"]
    encoded = encoded_bytes(enc)
    canonical = canonical_bytes(n)
    g01 = ["G01.checked-outcome", "G01.exact-bytes"]
    checker.prove(g01[0], [], status_path(enc, "Continue"), witness=[("n", n)])
    exact_empty_output = all_paths(enc, lambda state: conjunction([
        state.env["out"].length == machine.num(9), machine.truth(len(state.pushes) == 9),
        *[z3.ZeroExt(120, z3.Select(state.env["out"].contents, machine.num(i))) == byte for i, byte in enumerate(canonical)]])
        if state.status == "Continue" else machine.truth(True))
    checker.prove(g01[1], [], conjunction([exact_empty_output, *[a == b for a, b in zip(encoded, canonical)]]), witness=[("n", n)])

    dec = decoder(ir)
    dm, cursor, length = dec["machine"], dec["cursor"], dec["length"]
    remaining = length - cursor
    domain = dec["domain"]
    success_domain = conjunction([domain, remaining >= dm.num(8), remaining <= dm.num(SIZE_MAX),
                                  cursor <= dm.num(SIZE_MAX - 8), dec["output_length"] < dm.num(USIZE_MAX)])
    input_ = dec["input"]
    expected = payload_value(input_.contents, cursor)
    witness = [("cursor", cursor), ("length", length), ("output_length", dec["output_length"]),
               *[("byte" + str(i), z3.Select(input_.contents, cursor + dm.num(i))) for i in range(8)]]
    g02 = ["G02.complete-payload-outcome", "G02.checked-intermediates"]
    source_value = all_paths(dec, lambda state: conjunction([
        state.env["values"].length == dec["initial"].length + dm.num(1),
        state.env["offset"] == cursor + dm.num(8),
        z3.Select(state.env["values"].contents, dec["initial"].length) == dm.value_sort.VInt(expected)])
        if state.status == "Continue" else dm.truth(True))
    checker.prove(g02[0], [success_domain], conjunction([status_path(dec, "Continue"), source_value]), witness=witness)
    arithmetic_checks = [z3.Implies(check["path"], check["condition"]) for check in dm.checks
                         if check["code"] == "E_OVERFLOW"]
    checker.prove(g02[1], [success_domain], conjunction(arithmetic_checks), witness=witness)

    # Compose actual complete branches, with the tag and payload written at an
    # arbitrary absolute position, preserving every other input byte.
    rt_cursor = z3.BitVec("roundtrip_cursor", WIDTH)
    rt_array = z3.Array("roundtrip_input_prefix", z3.BitVecSort(WIDTH), z3.BitVecSort(8))
    for i, byte in enumerate(encoded):
        rt_array = z3.Store(rt_array, rt_cursor - machine.num(1) + machine.num(i), z3.Extract(7, 0, byte))
    rt = decoder(ir, "roundtrip", length=rt_cursor + machine.num(8), cursor=rt_cursor,
                 output_length=machine.num(0), contents=rt_array)
    rt_domain = machine.bounded(rt_cursor, 1, SIZE_MAX - 8)
    rt_correct = all_paths(rt, lambda state: conjunction([
        state.env["offset"] == rt_cursor + machine.num(8),
        state.env["values"].length == machine.num(1),
        z3.Select(state.env["values"].contents, machine.num(0)) == rt["machine"].value_sort.VInt(n64)])
        if state.status == "Continue" else machine.truth(True))
    g03 = ["G03.roundtrip-complete"]
    checker.prove(g03[0], [rt_domain], conjunction([status_path(rt, "Continue"), rt_correct]), g01 + g02,
                  witness=[("n", n), ("cursor", rt_cursor)])
    g04 = ["G04.order-iff"]
    checker.prove(g04[0], [], (n64 < m64) == lex_lt(encoded, encoded_bytes(other)), g01,
                  witness=[("n", n), ("m", m)])

    g05 = ["G05.no-bounds-trap", "G05.outcome-cover", "G05.exact-normal", "G05.large-length-overflow", "G05.high-cursor-overflow", "G05.input-frame"]
    checker.prove(g05[0], [domain], no_trap(dec, "E_INDEX_OUT_OF_RANGE"), witness=witness)
    checker.prove(g05[1], [domain], disjunction(state.path for state in dec["outcomes"]), witness=witness)
    normal = all_paths(dec, lambda state: conjunction([
        state.env["offset"] == cursor + dm.num(8),
        state.env["values"].length == dec["initial"].length + dm.num(1),
        z3.Select(state.env["values"].contents, dec["initial"].length) == dm.value_sort.VInt(expected),
        dm.truth(len(state.reads) == 8 and len(state.pushes) == 1)]) if state.status == "Continue" else dm.truth(True))
    checker.prove(g05[2], [success_domain], conjunction([status_path(dec, "Continue"), normal]), witness=witness)
    checker.prove(g05[3], [domain, remaining > dm.num(SIZE_MAX)],
                  conjunction([status_path(dec, "Trap", "E_OVERFLOW"), all_paths(dec, lambda state: conjunction([
                      state.env["offset"] == cursor, state.env["values"].contents == dec["initial"].contents,
                      dm.truth(len(state.reads) == 0 and len(state.pushes) == 0)]))]), witness=witness)
    checker.prove(g05[4], [domain, remaining >= dm.num(8), remaining <= dm.num(SIZE_MAX), cursor > dm.num(SIZE_MAX - 8)],
                  conjunction([status_path(dec, "Trap", "E_OVERFLOW"), all_paths(dec, lambda state: conjunction([
                      state.env["offset"] == dm.num(SIZE_MAX), state.env["values"].contents == dec["initial"].contents,
                      dm.truth(len(state.pushes) == 0), dm.num(len(state.reads)) == dm.num(SIZE_MAX) - cursor + dm.num(1)]))]), witness=witness)
    checker.prove(g05[5], [domain], all_paths(dec, lambda state: conjunction([
        state.env["input"].contents == input_.contents, state.env["input"].length == length])), witness=witness)

    # Universal framing uses a free arbitrary index rather than quantifying over
    # a finite list or imposing a sampled maximum input/prefix length.
    initial_len, index = z3.BitVecs("encoder_output_length arbitrary_prefix_index", WIDTH)
    framed = encoder(ir, n, "framed", initial_len)
    frame_domain = machine.bounded(initial_len, 0, USIZE_MAX)
    frame_index = conjunction([index >= machine.num(0), index < initial_len])
    g06 = ["G06.old-prefix-all-outcomes", "G06.append-exact-normal", "G06.capacity-outcome", "G06.decode-prefix-all-outcomes"]
    checker.prove(g06[0], [frame_domain, frame_index], all_paths(framed, lambda state:
                  z3.Select(state.env["out"].contents, index) == z3.Select(framed["initial"].contents, index)), witness=[("length", initial_len), ("index", index)])
    exact_append = all_paths(framed, lambda state: conjunction([
        state.env["out"].length == initial_len + machine.num(9), machine.truth(len(state.pushes) == 9),
        *[z3.Select(state.env["out"].contents, initial_len + machine.num(i)) == z3.Extract(7, 0, byte) for i, byte in enumerate(canonical)]])
        if state.status == "Continue" else machine.truth(True))
    checker.prove(g06[1], [frame_domain, initial_len <= machine.num(USIZE_MAX - 9)],
                  conjunction([status_path(framed, "Continue"), exact_append]), g01, witness=[("n", n), ("length", initial_len)])
    checker.prove(g06[2], [frame_domain, initial_len > machine.num(USIZE_MAX - 9)],
                  conjunction([status_path(framed, "HostAbort"), no_trap(framed),
                  all_paths(framed, lambda state: conjunction([state.env["out"].length == machine.num(USIZE_MAX),
                      machine.num(len(state.pushes)) == machine.num(USIZE_MAX) - initial_len]))]),
                  witness=[("length", initial_len)])
    checker.prove(g06[3], [domain, index >= dm.num(0), index < dec["initial"].length],
                  all_paths(dec, lambda state: z3.Select(state.env["values"].contents, index) == z3.Select(dec["initial"].contents, index)), witness=witness)

    g07 = ["G07.truncated-none-no-read"]
    truncated = conjunction([domain, remaining >= dm.num(0), remaining < dm.num(8)])
    checker.prove(g07[0], [truncated], conjunction([status_path(dec, "None"), no_trap(dec),
        all_paths(dec, lambda state: conjunction([state.env["offset"] == cursor,
            state.env["values"].contents == dec["initial"].contents, state.env["values"].length == dec["initial"].length,
            dm.truth(len(state.reads) == 0 and len(state.pushes) == 0)]))]), witness=witness)

    checker.satisfiable("nonvacuity.decode-entry", [domain], witness)
    checker.satisfiable("nonvacuity.normal", [success_domain], witness)
    checker.satisfiable("nonvacuity.truncated", [truncated], witness)
    checker.satisfiable("nonvacuity.large-length-overflow", [domain, remaining > dm.num(SIZE_MAX)], witness)
    checker.satisfiable("nonvacuity.high-cursor-overflow", [domain, remaining >= dm.num(8), remaining <= dm.num(SIZE_MAX), cursor > dm.num(SIZE_MAX - 8)], witness)
    checker.satisfiable("nonvacuity.roundtrip", [rt_domain], [("cursor", rt_cursor)])
    checker.satisfiable("nonvacuity.output-prefix", [frame_domain, frame_index], [("length", initial_len), ("index", index)])
    checker.satisfiable("nonvacuity.abstract-capacity", [frame_domain, initial_len > machine.num(USIZE_MAX - 9)], [("length", initial_len)])

    statements = [
        ("G01", "All i64 values: complete selected encoder continues with exact tag2 and eight specified bytes on a successful host.", g01),
        ("G02", "All eight-byte payloads: each actual decoder intermediate remains in range on the normal cursor/length domain.", g02),
        ("G03", "All i64 values and absolute representable successful cursors: complete selected branch composition recovers the value, advances eight and appends once.", g03),
        ("G04", "All i64 pairs: strict integer order iff exact complete nine-byte branch output compares lexicographically.", g04),
        ("G05", "All host usize64 input lengths and reachable typed cursors: no bounds trap; exact normal, large-length and high-cursor overflow outcomes.", g05),
        ("G06", "Arbitrary input/output prefixes: every modeled completed outcome preserves old prefix; normal encoder appends exact bytes, capacity failure is fatal host abort.", g06),
        ("G07", "All tag2 entries with zero through seven remaining bytes: None, unchanged absolute cursor/output, zero payload reads/pushes and no Laser trap.", g07)]
    return [checker.goal(*entry) for entry in statements], {"encoder": enc, "decoder": dec, "framed_encoder": framed}


def require_solver_version():
    version = importlib.metadata.version("z3-solver")
    if version != "4.15.3.0" or z3.get_version_string() != "4.15.3":
        raise RuntimeError("requires z3-solver 4.15.3.0 / library 4.15.3")
    return version


def loop_bounds(statements):
    result = []
    for statement in statements:
        if statement["kind"] == "for":
            result.append({key: statement[key] for key in ("type", "start", "end", "inclusive", "span")})
            result.extend(loop_bounds(statement["body"]))
        elif statement["kind"] == "if":
            result.extend(loop_bounds(statement["then"]))
            result.extend(loop_bounds(statement["else"]))
    return result


def run(ir, seed=17, timeout_ms=10000):
    version = require_solver_version()
    start, cpu = time.perf_counter(), time.process_time()
    checker = Checker(seed, timeout_ms)
    report = {"schema": "laser-codec-complete-proof-report-v1", "source": ir["source"], "ir_sha256": ir["ir_sha256"],
              "solver": {"name": "Z3", "library": z3.get_version_string(), "package": version},
              "python": platform.python_version(), "seed": seed, "timeout_ms": timeout_ms,
              "trust": "solver-trusted unsat; no independently checked certificate; parser/typechecker/bridge, Python semantics and host correspondence are trusted",
              "assumptions": ["64-bit host usize; actual Pilot i128 numeric storage and checked target-kind arithmetic",
                  "decode entry immediately after successful tag2 read/advance: 1<=cursor<=size_max and cursor<=length<=usize_max",
                  "immutable input view; uniquely reserved mutable output place; no mutation/alias invalidation during selected branch",
                  "host resources may fatally abort at any evaluator transition; no assertion about observable postabort state",
                  "Continue/None/Laser Trap observations are conditional on host execution reaching that outcome; host failures are not catchable Laser allocation errors"],
              "scope": "selected Value.Int/tag2 branches, including state/outcomes; no theorem for outer variable-length traversal or other enum/tag branches",
              "bound_dependencies": {"source_loop_bounds": {branch: loop_bounds(ir[branch]["body"]) for branch in ("encode", "decode")},
                                     "host_usize_bits": 64, "numeric_storage_bits": WIDTH, "size_max": str(SIZE_MAX),
                                     "arithmetic_check_width": 256, "expansion_resource_limit": 256,
                                     "bound_policy": "all actual fixed source iterations; all i64 values/payload bytes and all modeled host lengths; no sampled buffer-length cutoff"},
              "primitive_contracts": {"len": "returns usize length as unchecked positive i128 even above size_max", "index": "absolute usize index; failed access traps before read",
                  "list_push_success": "append exactly one item; preserve old prefix and all disjoint state", "allocation_failure": "fatal host failure; safe overapproximation allows abort at any evaluator transition; no postabort observable postcondition",
                  "capacity_failure": "attempted push at usize_max is fatal host capacity failure", "numeric": "each actual typed intermediate checked, left-before-right and short-circuit preserved; signed i128 bit operations"}}
    try:
        goals, bundles = prove_complete(ir, checker)
        report["goals"] = goals
        report["nonvacuity"] = {"status": "satisfiable" if all(q["status"] == "satisfiable" for q in checker.queries if q.get("query_kind") == "nonvacuity") else "unestablished",
                                 "queries": [q["name"] for q in checker.queries if q.get("query_kind") == "nonvacuity"]}
        report["outcomes"] = {label: [{"status": state.status, "trap": state.trap,
                                       "cursor": state.env["offset"].sexpr() if "offset" in state.env else None,
                                       "pushes": len(state.pushes), "reads": len(state.reads), "span": state.span}
                                      for state in bundle["outcomes"]] for label, bundle in bundles.items()}
        # C-level SMT serialization retains exact expressions and avoids the
        # Python pretty-printer's expensive, truncated rendering of large DAGs.
        report["_semantics"] = {label: {
            "outcomes": [{"status": state.status, "trap": state.trap, "span": state.span,
                          "path_smt": state.path.sexpr(),
                          "environment_smt": {key: {"contents": value.contents.sexpr(), "length": value.length.sexpr(), "kind": value.kind}
                                              if isinstance(value, Buffer) else value.sexpr() for key, value in state.env.items()},
                          "reads": [{key: value.sexpr() if isinstance(value, z3.AstRef) else value for key, value in item.items()} for item in state.reads],
                          "pushes": [{key: value.sexpr() if isinstance(value, z3.AstRef) else value for key, value in item.items()} for item in state.pushes]}
                         for state in bundle["outcomes"]],
            "generated_vcs": [{"kind": item["kind"], "code": item["code"], "span": item["span"],
                               "path_smt": item["path"].sexpr(), "condition_smt": item["condition"].sexpr()}
                              for item in bundle["machine"].checks],
            "fatal_host_resource_outcomes": [{"status": "HostAbort", "transition": item["transition"],
                                               "span": item["state"].span, "path_smt": item["state"].path.sexpr(),
                                               "completed_pushes": len(item["state"].pushes),
                                               "observation": "fatal termination; no postabort observable state contract"}
                                              for item in bundle["machine"].resource_outcomes]} for label, bundle in bundles.items()}
        report["generated_checks"] = {label: [{"kind": item["kind"], "code": item["code"], "span": item["span"]}
                                              for item in bundle["machine"].checks] for label, bundle in bundles.items()}
        report["allocation_model"] = {"policy": "host may abort at any interpreter transition; explicit primitive sites are illustrative, not a complete allocator census",
                                      "primitive_sites": {label: len(bundle["machine"].allocations) for label, bundle in bundles.items()},
                                      "overapproximated_fatal_outcomes": {label: len(bundle["machine"].resource_outcomes) for label, bundle in bundles.items()}}
    except (ValueError, KeyError, TypeError, z3.Z3Exception) as error:
        report.update(status="unsupported", error=str(error), goals=[{"goal": "G0" + str(i), "status": "unsupported"} for i in range(1, 8)])
    report.update(queries=checker.queries, wall_seconds=time.perf_counter() - start, cpu_seconds=time.process_time() - cpu,
                  peak_rss_bytes=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss * (1 if sys.platform == "darwin" else 1024))
    for query in report["queries"]:
        query["bound_dependencies"] = "report.bound_dependencies; exact domain and source term in saved SMT2"
    return report


def main():
    process_start, process_cpu = time.perf_counter(), time.process_time()
    parser = argparse.ArgumentParser()
    parser.add_argument("--ir", required=True)
    parser.add_argument("--output", required=True)
    parser.add_argument("--seed", type=int, default=17)
    parser.add_argument("--timeout-ms", type=int, default=10000)
    args = parser.parse_args()
    if not 1 <= args.timeout_ms <= 30000:
        parser.error("timeout must be 1..30000ms")
    try:
        report = run(load_ir(args.ir), args.seed, args.timeout_ms)
    except (ValueError, KeyError, OSError, RuntimeError) as error:
        report = {"schema": "laser-codec-complete-proof-report-v1", "status": "binding-or-setup-rejected", "error": str(error), "goals": [], "queries": []}
    queries = {q["name"]: q.pop("_smt2") for q in report["queries"] if "_smt2" in q}
    artifact = Path(args.output).with_suffix(".queries.json.gz")
    artifact.write_bytes(gzip.compress(json.dumps(queries, sort_keys=True).encode(), mtime=0))
    report["query_artifact"] = {"path": str(artifact), "bytes": artifact.stat().st_size,
                                "sha256": hashlib.sha256(artifact.read_bytes()).hexdigest()}
    semantics_artifact = Path(args.output).with_suffix(".semantics.json.gz")
    semantics_artifact.write_bytes(gzip.compress(json.dumps(report.pop("_semantics", {}), sort_keys=True).encode(), mtime=0))
    report["semantics_artifact"] = {"path": str(semantics_artifact), "bytes": semantics_artifact.stat().st_size,
                                    "sha256": hashlib.sha256(semantics_artifact.read_bytes()).hexdigest()}
    report["certificate"] = {"status": "not-emitted", "reason": "SMT2 inputs are reproducibility artifacts, not independently checked proofs"}
    report["process_wall_seconds_before_report_write"] = time.perf_counter() - process_start
    report["process_cpu_seconds_before_report_write"] = time.process_time() - process_cpu
    Path(args.output).write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"output": args.output, "status": report.get("status", "checked"), "goals": {g["goal"]: g["status"] for g in report["goals"]}}))
    return 0 if report.get("status") is None else 2


if __name__ == "__main__":
    raise SystemExit(main())


--- FILE experiments/0002.000-verification/complete/run.py SHA256 aaf400cedeaf52fdf620171e9a6301670de9406965deb22aab17c3afe2008e50 ---
#!/usr/bin/env python3
"""Fresh complete-branch proof, independent Pilot checks, and failure controls.

Research evidence only: this runner adds no production verifier or CI gate.
"""
from __future__ import annotations

import argparse
import copy
import hashlib
import importlib.metadata
import json
import os
import platform
import random
import re
import resource
import subprocess
import sys
import time
from pathlib import Path

from semantics import canonical_hash, concrete_batch, load_ir

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXPERIMENT = HERE.parent
SOURCE = ROOT / "examples/key_encoder/codec.lsr"
BRIDGE = EXPERIMENT / "bridge/target/debug/codec-bridge"
ORACLE = HERE / "pilot/target/debug/complete-pilot-oracle"
LASER = ROOT / "target/debug/laser"


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def save(path, value):
    Path(path).write_text(json.dumps(value, indent=2) + "\n")


def inputs():
    paths = [SOURCE, ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / "std/prelude.lsr"]
    for directory in (ROOT / "crates", EXPERIMENT / "bridge", HERE):
        paths.extend(p for p in directory.rglob("*") if p.is_file()
                     and not {"target", "raw", "__pycache__"}.intersection(p.relative_to(directory).parts)
                     and p.suffix in (".rs", ".py", ".lsr", ".toml", ".lock", ".json"))
    return {str(path.relative_to(ROOT)): sha(path) for path in sorted(set(paths))}


class Run:
    def __init__(self, output):
        self.output = output
        self.commands = []

    def command(self, name, command, stdin=None, timeout=300):
        start = time.perf_counter()
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        stdout, stderr = self.output / (name + ".stdout.log"), self.output / (name + ".stderr.log")
        with stdout.open("w") as out, stderr.open("w") as err:
            process = subprocess.Popen([str(arg) for arg in command], cwd=ROOT,
                                       stdin=subprocess.PIPE if stdin is not None else subprocess.DEVNULL,
                                       stdout=out, stderr=err, text=True)
            timed_out = False
            try:
                process.communicate(stdin, timeout=timeout)
            except subprocess.TimeoutExpired:
                timed_out = True
                process.kill()
                process.communicate()
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        result = {"name": name, "command": [str(arg) for arg in command], "pid": process.pid,
                  "exit": process.returncode, "timed_out": timed_out,
                  "wall_seconds": time.perf_counter() - start,
                  "child_cpu_seconds": after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime,
                  "children_cumulative_peak_rss_bytes": after.ru_maxrss * (1 if sys.platform == "darwin" else 1024),
                  "stdout": str(stdout), "stderr": str(stderr)}
        self.commands.append(result)
        save(self.output / "commands.json", self.commands)
        print(json.dumps({"step": name, "exit": result["exit"], "seconds": round(result["wall_seconds"], 3)}), flush=True)
        return result


def read_json(path):
    try:
        return json.loads(Path(path).read_text())
    except (OSError, ValueError):
        return None


def valid_report(report, ir, command):
    if command["exit"] != 0 or command["timed_out"] or not isinstance(report, dict):
        return False
    if report.get("schema") != "laser-codec-complete-proof-report-v1" or report.get("status") is not None:
        return False
    if report.get("source") != ir["source"] or report.get("ir_sha256") != ir["ir_sha256"]:
        return False
    goals = report.get("goals", [])
    if len(goals) != 7 or {g.get("goal") for g in goals} != {"G0" + str(i) for i in range(1, 8)}:
        return False
    queries = report.get("queries", [])
    by_name = {q.get("name"): q for q in queries}
    if len(by_name) != len(queries):
        return False
    for goal in goals:
        names = goal.get("queries", [])
        if not names or any(name not in by_name for name in names):
            return False
        if goal.get("status") == "proved" and any(by_name[name].get("status") != "proved" for name in names):
            return False
    for key in ("query_artifact", "semantics_artifact"):
        artifact = report.get(key, {})
        path = Path(artifact.get("path", ""))
        if not path.is_file() or sha(path) != artifact.get("sha256"):
            return False
    return True


def all_proved(report, ir, command):
    return (valid_report(report, ir, command)
            and all(g["status"] == "proved" for g in report["goals"])
            and report.get("nonvacuity", {}).get("status") == "satisfiable"
            and all(q["status"] == "satisfiable" for q in report["queries"] if q.get("query_kind") == "nonvacuity"))


def cases():
    rng = random.Random(20261023)
    low, high = -(1 << 63), (1 << 63) - 1
    integers = {low, low + 1, -1, 0, 1, high - 1, high}
    for bit in range(0, 64, 4):
        for sign in (-1, 1):
            for delta in (-1, 0, 1):
                value = sign * (1 << bit) + delta
                if low <= value <= high:
                    integers.add(value)
    integers.update(rng.randint(low, high) for _ in range(40))
    result = [{"kind": "encode", "n": str(n), "output": prefix}
              for n in sorted(integers) for prefix in ([], [0, 255, 2, 128])]
    old_values = [{"kind": "Null"}, {"kind": "Bool", "value": True},
                  {"kind": "Int", "value": str(low)}, {"kind": "String", "value": "prefix\u0000\u03bb"}]
    payloads = [[0] * 8, [255] * 8, [128] + [0] * 7, [127] + [255] * 7]
    payloads += [[rng.randrange(256) for _ in range(8)] for _ in range(32)]
    for n in sorted(integers):
        payloads.append(list((n + (1 << 63)).to_bytes(8, "big")))
    for prefix in ([], [9, 8], [0, 1, 1, 3, 97, 0, 0]):
        for payload in payloads:
            for suffix in ([], [255, 0, 17]):
                result.append({"kind": "decode", "input": prefix + [2] + payload + suffix,
                               "offset": str(len(prefix) + 1), "output": old_values})
        for length in range(8):
            result.append({"kind": "decode", "input": prefix + [2] + payloads[2][:length],
                           "offset": str(len(prefix) + 1), "output": old_values})
    return {"seed": 20261023, "cases": result}


def replace_once(source, old, new):
    if old not in source:
        raise ValueError("mutation anchor missing: " + old)
    return source.replace(old, new, 1)


def variants(source):
    yield "original", source, "proved"
    renamed = source
    for old, new in (("offset", "cursor"), ("high", "first_byte"), ("n", "number"), ("i", "step")):
        renamed = re.sub(r"\b" + old + r"\b", new, renamed)
    yield "rename", renamed, "proved"
    yield "reassociate", replace_once(source, "n * 256 + input[offset] as i64", "input[offset] as i64 + n * 256"), "proved"
    yield "redundant_guard", replace_once(source, "let high = (input[offset]", "if false { return None }\n        let high = (input[offset]"), "proved"
    changes = [
        ("guard9", "input.len() - offset < 8", "input.len() - offset < 9"),
        ("guard7", "input.len() - offset < 8", "input.len() - offset < 7"),
        ("absolute_high_index", "let high = (input[offset]", "let high = (input[0]"),
        ("absolute_loop_index", "n * 256 + input[offset]", "n * 256 + input[0]"),
        ("absolute_cursor_branch", "let high = (input[offset]", "let high = (input[if offset == 1 { offset } else { 0 }]"),
        ("wrong_order", "((7 - i) * 8) as i64", "(i * 8) as i64"),
        ("wrong_tag", "out.push(2)", "out.push(3)"),
        ("extra_append", "out.push(2)", "out.push(2)\n        out.push(2)"),
        ("wrong_multiplier", "n * 256 + input[offset]", "n * 255 + input[offset]"),
        ("overflow_sensitive", "n * 256 + input[offset] as i64", "(n + input[offset] as i64) * 256"),
        ("encoder_partial_trap", "((7 - i) * 8) as i64", "if i == 3 { 64 } else { ((7 - i) * 8) as i64 }"),
        ("early_none", "if input.len() - offset < 8", "if offset > 1 { return None }\n        if input.len() - offset < 8"),
        ("erase_prefix", "values.push(Value.Int(n))", "values = List.empty()\n        values.push(Value.Int(n))"),
    ]
    for name, old, new in changes:
        yield name, replace_once(source, old, new), "counterexample"
    yield "unsupported_effect", replace_once(source, "out.push(2)", "assert(true)\n        out.push(2)"), "rejected"


def compare(actual, model):
    keys = ("status", "trap", "offset", "output", "input")
    if not isinstance(actual, dict) or len(actual.get("cases", [])) != len(model["cases"]):
        return [{"error": "oracle result count/schema mismatch"}]
    return [{"case": i, "actual": {k: left.get(k) for k in keys}, "model": {k: right.get(k) for k in keys}}
            for i, (left, right) in enumerate(zip(actual["cases"], model["cases"]))
            if any(left.get(k) != right.get(k) for k in keys)]


def failure_controls(run, ir_path, baseline_report, baseline_command):
    ir = load_ir(ir_path)
    controls = []
    def record(name, passed, **details):
        controls.append({"name": name, "passed": bool(passed), **details})
    for name, alter in (("missing_goal", lambda r: r["goals"].pop()),
                        ("unknown", lambda r: r["goals"][0].update(status="unknown")),
                        ("unproved_query", lambda r: r["queries"][0].update(status="unknown")),
                        ("stale_ir", lambda r: r.update(ir_sha256="0" * 64)),
                        ("vacuous", lambda r: r["nonvacuity"].update(status="unestablished"))):
        changed = copy.deepcopy(baseline_report)
        alter(changed)
        record(name, not all_proved(changed, ir, baseline_command), kind="classifier regression")
    record("failed_launch_with_old_report", not all_proved(baseline_report, ir, {"exit": 1, "timed_out": False}), kind="classifier regression")
    record("malformed_report", not all_proved([], ir, baseline_command), kind="classifier regression")
    stale_source = run.output / "stale-source.lsr"
    stale_source.write_text(Path(ir["source"]["path"]).read_text())
    stale = copy.deepcopy(ir)
    stale["source"]["path"] = str(stale_source)
    stale["ir_sha256"] = canonical_hash({k: v for k, v in stale.items() if k != "ir_sha256"})
    stale_path = run.output / "stale.ir.json"
    save(stale_path, stale)
    stale_source.write_text(stale_source.read_text() + "\n// changed after extraction\n")
    report_path = run.output / "stale.proof.json"
    command = run.command("stale-proof", [sys.executable, HERE / "proofs.py", "--ir", stale_path, "--output", report_path])
    record("actual_changed_source", command["exit"] != 0 and not all_proved(read_json(report_path), stale, command), kind="executed control")
    report_path = run.output / "timeout.proof.json"
    command = run.command("timeout-proof", [sys.executable, HERE / "proofs.py", "--ir", ir_path, "--output", report_path, "--timeout-ms", "1"])
    report = read_json(report_path)
    record("actual_timeout", not all_proved(report, ir, command) and any(q.get("status") == "unknown" for q in (report or {}).get("queries", [])), kind="executed control")
    # -S omits site-packages. Even an old valid report at the output path cannot
    # make the failed current process a successful verification.
    report_path = run.output / "missing-z3.proof.json"
    save(report_path, baseline_report)
    command = run.command("missing-z3", [sys.executable, "-S", HERE / "proofs.py", "--ir", ir_path, "--output", report_path])
    record("actual_missing_solver_with_old_report", command["exit"] != 0 and not all_proved(read_json(report_path), ir, command), kind="executed control")
    save(run.output / "failure-controls.json", controls)
    return controls


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True)
    parser.add_argument("--only", help="comma-separated development subset; never a complete result")
    args = parser.parse_args()
    output = Path(args.output).resolve()
    output.mkdir(parents=True, exist_ok=False)
    run = Run(output)
    started = time.time()
    before = inputs()
    save(output / "inputs-before.json", before)
    builds = []
    for name, manifest in (("bridge", EXPERIMENT / "bridge/Cargo.toml"), ("oracle", HERE / "pilot/Cargo.toml"), ("laser", ROOT / "Cargo.toml")):
        builds.append(run.command(name + "-build", ["cargo", "build", "--manifest-path", manifest]))
    if any(c["exit"] != 0 for c in builds):
        save(output / "summary.json", {"status": "build-failed", "commands": run.commands})
        return 1
    probe = run.command("numeric-primitives", [ORACLE, "--primitive-probes"])
    full_source = run.command("whole-source-pilot", [LASER, "test", ROOT / "examples/key_encoder"])
    request = cases()
    save(output / "cases.json", request)
    results = []
    baseline = None
    selected = set(args.only.split(",")) if args.only else None
    for name, source, expected in variants(SOURCE.read_text()):
        if selected is not None and name not in selected:
            continue
        path = output / (name + ".lsr")
        path.write_text(source)
        extraction = run.command(name + ".extract", [sys.executable, EXPERIMENT / "bridge/extract.py", "--complete", path])
        result = {"name": name, "expected": expected, "source_sha256": sha(path), "passed": False}
        results.append(result)
        if extraction["exit"] != 0:
            result.update(extraction="rejected", passed=expected == "rejected")
            continue
        ir_path = output / (name + ".ir.json")
        ir_path.write_bytes(Path(extraction["stdout"]).read_bytes())
        ir = load_ir(ir_path)
        result["ir_sha256"] = ir["ir_sha256"]
        oracle = run.command(name + ".pilot", [ORACLE, path], json.dumps(request))
        actual = read_json(oracle["stdout"])
        model = concrete_batch(ir, request)
        save(output / (name + ".model.json"), model)
        mismatches = compare(actual, model)
        save(output / (name + ".comparison.json"), {"cases": len(request["cases"]), "mismatches": mismatches,
             "compared": ["status", "trap", "absolute offset", "exact output including prefix", "input frame"],
             "not_compared": ["span (different expression-level locations)", "reads/pushes (not public Pilot traces)"]})
        result["correspondence"] = oracle["exit"] == 0 and not mismatches
        result["mismatches"] = len(mismatches)
        proof_path = output / (name + ".proof.json")
        proof = run.command(name + ".proof", [sys.executable, HERE / "proofs.py", "--ir", ir_path,
                                               "--output", proof_path, "--timeout-ms", "5000"], timeout=180)
        report = read_json(proof_path)
        valid = valid_report(report, ir, proof)
        result["goals"] = {g["goal"]: g["status"] for g in (report or {}).get("goals", [])}
        result["proof_report_valid"] = valid
        expectation = all_proved(report, ir, proof) if expected == "proved" else (
            valid and any(g["status"] == "counterexample" for g in report["goals"]))
        result["passed"] = result["correspondence"] and expectation and expected != "rejected"
        if name == "original":
            baseline = (ir_path, report, proof)
        save(output / "progress.json", results)
    controls = failure_controls(run, *baseline) if baseline else []
    after = inputs()
    save(output / "inputs-after.json", after)
    bindings = {str(path.relative_to(ROOT)): sha(path) for path in (BRIDGE, ORACLE, LASER)}
    status = ("passed" if results and all(r["passed"] for r in results) and controls and all(c["passed"] for c in controls)
              and before == after and all(c["exit"] == 0 for c in (probe, full_source)) and not args.only else "incomplete-or-failed")
    summary = {"schema": "laser-complete-experiment-v1", "status": status,
               "started_unix": started, "wall_seconds": time.time() - started,
               "python": platform.python_version(), "python_binary_sha256": sha(Path(sys.executable).resolve()),
               "z3_package": importlib.metadata.version("z3-solver"), "binaries": bindings,
               "input_manifest_unchanged": before == after, "input_files": len(before),
               "cases_per_variant": len(request["cases"]), "variants": results, "failure_controls": controls,
               "full_source_pilot": full_source, "numeric_primitive_probes": probe,
               "cost_scope": "measured execution wall and child CPU; cumulative child peak RSS is not per-command peak; authoring and review costs reported separately",
               "commands": run.commands}
    save(output / "summary.json", summary)
    print(json.dumps({"status": status, "output": str(output), "cases": len(request["cases"]), "variants": len(results)}))
    return 0 if status == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())


--- FILE experiments/0002.000-verification/complete/pilot/src/main.rs SHA256 6bb772c3ce6d3cac44eddfb6ed9c9c4a7bd236f7dd4e285ab25148d8b5f16b76 ---
//! @ref LLP 0002.000#62-baselines-edits-and-measurements — independent Pilot
//! differential execution retains poststate even when the actual branch traps.

use laser_core::{FileId, Json, diag::Diagnostics};
use laser_pilot::{
    Scheduler, World,
    eval::{Evaluator, program::Program},
    fault::{RuntimeResult, Trap},
    place::Place,
    value::{OPTION, Value},
};
use laser_sema::{DefId, types::IntKind};
use laser_syntax::ast::*;
use std::{
    collections::BTreeMap,
    io::Read,
    sync::{Arc, Mutex},
};

type R<T> = Result<T, String>;

fn object(entries: Vec<(&str, Json)>) -> Json {
    let mut result = Json::object();
    for (key, value) in entries {
        result.set(key, value);
    }
    result
}
fn field<'a>(value: &'a Json, name: &str) -> R<&'a Json> {
    value.get(name).ok_or_else(|| format!("missing {name}"))
}
fn text<'a>(value: &'a Json, name: &str) -> R<&'a str> {
    field(value, name)?
        .as_str()
        .ok_or_else(|| format!("{name} must be a string"))
}
fn require(condition: bool, message: &str) -> R<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}
fn path(path: &Path) -> String {
    path.segments
        .iter()
        .map(|part| part.name.name.as_str())
        .collect::<Vec<_>>()
        .join(".")
}
fn expression(stmt: &Stmt) -> R<&Expr> {
    match &stmt.kind {
        StmtKind::Expr(expr) => Ok(expr),
        _ => Err("expected source expression statement".into()),
    }
}
fn only_expression(block: &Block) -> R<&Expr> {
    require(
        block.stmts.len() == 1,
        "unexpected source envelope statements",
    )?;
    expression(&block.stmts[0])
}
fn block(expr: &Expr) -> R<&Block> {
    match &expr.kind {
        ExprKind::Block(body) => Ok(body),
        _ => Err("expected source branch block".into()),
    }
}
fn pattern_name(pattern: &Pattern) -> R<String> {
    match &pattern.kind {
        PatternKind::Binding { name, sub: None } => Ok(name.name.clone()),
        _ => Err("unsupported source binding pattern".into()),
    }
}
fn let_name(stmt: &Stmt) -> R<String> {
    match &stmt.kind {
        StmtKind::Let { pat, .. } => pattern_name(pat),
        _ => Err("expected source let".into()),
    }
}

#[derive(Clone)]
struct Branches {
    encode: Block,
    decode: Block,
    encode_input: String,
    encode_output: String,
    encode_element: String,
    integer: String,
    decode_input: String,
    decode_output: String,
    offset: String,
    tag: String,
    value_def: DefId,
    variants: BTreeMap<String, usize>,
}

fn source_program(source: &str) -> R<(Arc<Program>, Branches)> {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut diagnostics);
    require(
        diagnostics.items.is_empty(),
        &format!("parse diagnostics: {:?}", diagnostics.items),
    )?;
    let tables = laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    require(
        !diagnostics.has_errors(),
        &format!("sema diagnostics: {:?}", diagnostics.items),
    )?;
    require(
        file.items.len() == 3,
        "oracle supports only the codec source envelope",
    )?;
    let ItemKind::Enum(value_enum) = &file.items[0].kind else {
        return Err("missing source Value enum".into());
    };
    require(value_enum.name.name == "Value", "unexpected source enum")?;
    let variants = value_enum
        .variants
        .iter()
        .enumerate()
        .map(|(i, variant)| (variant.name.name.clone(), i))
        .collect::<BTreeMap<_, _>>();
    require(
        variants.len() == 4
            && ["Null", "Bool", "Int", "String"]
                .iter()
                .all(|name| variants.contains_key(*name)),
        "unexpected Value variants",
    )?;
    let ItemKind::Fn(encoder) = &file.items[1].kind else {
        return Err("missing encoder".into());
    };
    let ItemKind::Fn(decoder) = &file.items[2].kind else {
        return Err("missing decoder".into());
    };
    require(
        encoder.name.name == "encode"
            && encoder.params.len() == 2
            && decoder.name.name == "decode"
            && decoder.params.len() == 1,
        "unexpected codec functions",
    )?;
    let FnBody::Block(encoder_body) = &encoder.body else {
        return Err("missing encoder body".into());
    };
    let ExprKind::For {
        pat: element,
        body: outer,
        ..
    } = &only_expression(encoder_body)?.kind
    else {
        return Err("missing encoder iteration".into());
    };
    let ExprKind::Match {
        arms: encode_arms, ..
    } = &only_expression(outer)?.kind
    else {
        return Err("missing encoder dispatch".into());
    };
    let encode_arms = encode_arms.iter().filter(|arm| matches!(&arm.pat.kind, PatternKind::TupleStruct { path: p, .. } if path(p) == "Value.Int")).collect::<Vec<_>>();
    require(
        encode_arms.len() == 1 && encode_arms[0].guard.is_none(),
        "ambiguous integer encoder selector",
    )?;
    let PatternKind::TupleStruct { fields, .. } = &encode_arms[0].pat.kind else {
        unreachable!()
    };
    require(fields.len() == 1, "unexpected integer encoder payload")?;
    let FnBody::Block(decoder_body) = &decoder.body else {
        return Err("missing decoder body".into());
    };
    require(decoder_body.stmts.len() == 4, "unexpected decoder envelope")?;
    let ExprKind::While { body: dispatch, .. } = &expression(&decoder_body.stmts[2])?.kind else {
        return Err("missing decoder iteration".into());
    };
    require(dispatch.stmts.len() == 3, "unexpected decoder dispatch")?;
    let ExprKind::Match {
        arms: decode_arms, ..
    } = &expression(&dispatch.stmts[2])?.kind
    else {
        return Err("missing decoder match".into());
    };
    let decode_arms = decode_arms
        .iter()
        .filter(|arm| matches!(arm.pat.kind, PatternKind::Lit(Lit::Int(2))))
        .collect::<Vec<_>>();
    require(
        decode_arms.len() == 1 && decode_arms[0].guard.is_none(),
        "ambiguous tag-2 decoder selector",
    )?;
    let program = Arc::new(Program::new(std::slice::from_ref(&file), &tables));
    let branches = Branches {
        encode: block(&encode_arms[0].body)?.clone(),
        decode: block(&decode_arms[0].body)?.clone(),
        encode_input: encoder.params[0].name.name.clone(),
        encode_output: encoder.params[1].name.name.clone(),
        encode_element: pattern_name(element)?,
        integer: pattern_name(&fields[0])?,
        decode_input: decoder.params[0].name.name.clone(),
        decode_output: let_name(&decoder_body.stmts[0])?,
        offset: let_name(&decoder_body.stmts[1])?,
        tag: let_name(&dispatch.stmts[0])?,
        value_def: *program
            .names
            .get("Value")
            .ok_or("missing checked Value definition")?,
        variants,
    };
    Ok((program, branches))
}

fn integer(value: &Json, kind: IntKind) -> R<Value> {
    let raw = value
        .as_str()
        .ok_or("integers must be decimal strings")?
        .parse::<i128>()
        .map_err(|_| "invalid integer")?;
    let (lo, hi) = kind.range();
    require(
        (lo..=hi).contains(&raw),
        "input integer outside actual Pilot kind range",
    )?;
    Ok(Value::Int { kind, value: raw })
}
fn bytes(value: &Json) -> R<Value> {
    let values = value
        .as_array()
        .ok_or("byte buffer must be an array")?
        .iter()
        .map(|value| {
            let byte = value.as_i64().ok_or("byte must be an exact JSON integer")?;
            require((0..=255).contains(&byte), "byte outside u8 range")?;
            Ok(Value::Int {
                kind: IntKind::U8,
                value: byte as i128,
            })
        })
        .collect::<R<Vec<_>>>()?;
    Ok(Value::List(values))
}
fn codec_value(value: &Json, branches: &Branches) -> R<Value> {
    let name = text(value, "kind")?;
    let payload = match name {
        "Null" => vec![],
        "Bool" => vec![Value::Bool(
            field(value, "value")?
                .as_bool()
                .ok_or("Bool payload must be bool")?,
        )],
        "Int" => vec![integer(field(value, "value")?, IntKind::I64)?],
        "String" => vec![Value::string(text(value, "value")?.to_string())],
        _ => return Err("unsupported prior Value variant".into()),
    };
    Ok(Value::Enum {
        def: branches.value_def,
        variant: branches.variants[name],
        payload,
    })
}
fn codec_values(value: &Json, branches: &Branches) -> R<Value> {
    Ok(Value::List(
        value
            .as_array()
            .ok_or("output prefix must be an array")?
            .iter()
            .map(|value| codec_value(value, branches))
            .collect::<R<Vec<_>>>()?,
    ))
}
fn snapshot(value: &Value, branches: &Branches) -> RuntimeResult<Json> {
    Ok(match value {
        Value::Unit => Json::Null,
        Value::Bool(value) => (*value).into(),
        Value::Int {
            kind: IntKind::U8,
            value,
        } => (*value as u32).into(),
        Value::Int { value, .. } => value.to_string().into(),
        Value::Str(value) => value.to_string().into(),
        Value::List(values) => Json::Array(
            values
                .iter()
                .map(|value| snapshot(value, branches))
                .collect::<RuntimeResult<Vec<_>>>()?,
        ),
        Value::Enum {
            def,
            variant,
            payload,
        } if *def == branches.value_def => {
            let name = branches
                .variants
                .iter()
                .find_map(|(name, index)| (*index == *variant).then_some(name))
                .ok_or_else(|| Trap::new("E_ORACLE", "unexpected source Value variant"))?;
            let mut result = object(vec![("kind", name.as_str().into())]);
            if let Some(value) = payload.first() {
                result.set("value", snapshot(value, branches)?);
            }
            result
        }
        _ => return Err(Trap::new("E_ORACLE", "unsupported poststate value")),
    })
}

fn execute(program: Arc<Program>, branches: &Branches, case: &Json) -> R<Json> {
    let kind = text(case, "kind")?;
    let mut environment = BTreeMap::new();
    let (body, output_name, input_name) = match kind {
        "encode" => {
            let n = integer(field(case, "n")?, IntKind::I64)?;
            let element = Value::Enum {
                def: branches.value_def,
                variant: branches.variants["Int"],
                payload: vec![n.clone()],
            };
            environment.insert(branches.integer.clone(), n);
            environment.insert(branches.encode_element.clone(), element.clone());
            environment.insert(branches.encode_input.clone(), Value::List(vec![element]));
            environment.insert(
                branches.encode_output.clone(),
                bytes(field(case, "output")?)?,
            );
            (
                branches.encode.clone(),
                branches.encode_output.clone(),
                None,
            )
        }
        "decode" => {
            environment.insert(branches.decode_input.clone(), bytes(field(case, "input")?)?);
            environment.insert(
                branches.offset.clone(),
                integer(field(case, "offset")?, IntKind::Size)?,
            );
            environment.insert(
                branches.tag.clone(),
                Value::Int {
                    kind: IntKind::U8,
                    value: 2,
                },
            );
            environment.insert(
                branches.decode_output.clone(),
                codec_values(field(case, "output")?, branches)?,
            );
            (
                branches.decode.clone(),
                branches.decode_output.clone(),
                Some(branches.decode_input.clone()),
            )
        }
        _ => return Err("case kind must be encode or decode".into()),
    };
    let mut scheduler = Scheduler::new(World::new("complete-oracle", true));
    program.configure_world(scheduler.world_mut());
    let environment = environment
        .into_iter()
        .map(|(name, value)| (name, scheduler.world_mut().heap.cell(value)))
        .collect::<BTreeMap<String, Place>>();
    let output_place = environment[&output_name].clone();
    let offset_place = (kind == "decode").then(|| environment[&branches.offset].clone());
    let input_place = input_name.map(|name| environment[&name].clone());
    let report = Arc::new(Mutex::new(None));
    let report_slot = report.clone();
    let branch_info = branches.clone();
    let task = scheduler
        .spawn_root(Box::new(move |cx| {
            let result = Evaluator::with_env(program, cx, vec![environment]).run_block(&body);
            let (status, trap, span) = match &result {
                Ok(Value::Unit) => ("Continue", Json::Null, Json::Null),
                Ok(Value::Enum {
                    def: OPTION,
                    variant: 0,
                    payload,
                }) if payload.is_empty() => ("None", Json::Null, Json::Null),
                Ok(_) => {
                    return Err(Trap::new(
                        "E_ORACLE",
                        "selected block returned unsupported value",
                    ));
                }
                Err(error) => (
                    "Trap",
                    error.code.into(),
                    Json::Array(vec![error.span.start.into(), error.span.end.into()]),
                ),
            };
            // Read the arena directly before scheduler cleanup. A Pilot trap marks
            // World invalid, but the exact pre-trap cells remain available here.
            let heap = &cx.world().heap;
            let output = snapshot(&heap.read(&output_place)?, &branch_info)?;
            let offset = offset_place
                .map(|place| {
                    heap.read(&place)
                        .and_then(|value| snapshot(&value, &branch_info))
                })
                .transpose()?
                .unwrap_or(Json::Null);
            let input = input_place
                .map(|place| {
                    heap.read(&place)
                        .and_then(|value| snapshot(&value, &branch_info))
                })
                .transpose()?
                .unwrap_or(Json::Null);
            *report_slot
                .lock()
                .map_err(|_| Trap::new("E_ORACLE", "report mutex poisoned"))? = Some(object(vec![
                ("status", status.into()),
                ("trap", trap),
                ("offset", offset),
                ("output", output),
                ("input", input),
                ("span", span),
            ]));
            result
        }))
        .map_err(|error| error.message)?;
    scheduler
        .run_until_idle()
        .map_err(|error| format!("scheduler: {}: {}", error.code, error.message))?;
    if let Some(Err(error)) = scheduler.result(task) {
        if error.code == "E_ORACLE" {
            return Err(error.message.clone());
        }
    }
    report
        .lock()
        .map_err(|_| "report mutex poisoned")?
        .clone()
        .ok_or_else(|| "Pilot produced no poststate report".into())
}

fn run(path: &str, source: &str, input: &Json) -> R<Json> {
    let (program, branches) = source_program(source)?;
    let cases = field(input, "cases")?
        .as_array()
        .ok_or("cases must be an array")?;
    let reports = cases
        .iter()
        .map(|case| execute(program.clone(), &branches, case))
        .collect::<R<Vec<_>>>()?;
    Ok(object(vec![
        ("schema", "laser-codec-pilot-branch-oracle-v1".into()),
        (
            "source",
            object(vec![("path", path.into()), ("bytes", source.len().into())]),
        ),
        ("cases", Json::Array(reports)),
    ]))
}

fn primitive_probes() -> R<Json> {
    let host_length = Value::size(usize::MAX)
        .as_int()
        .map_err(|error| error.message)?;
    let (_, size_maximum) = IntKind::Size.range();
    let cases = [
        (
            "host_usize_max_len_minus_cursor_1",
            BinOp::Sub,
            host_length,
            1,
        ),
        ("size_max_cursor_add_1", BinOp::Add, size_maximum, 1),
        ("size_max_len_minus_cursor_1", BinOp::Sub, size_maximum, 1),
    ]
    .into_iter()
    .map(|(name, op, left, right)| {
        let result = laser_pilot::numbers::integer(op, IntKind::Size, left, right);
        let (status, trap, value) = match result {
            Ok(Value::Int { value, .. }) => ("Continue", Json::Null, value.to_string().into()),
            Ok(_) => return Err("numeric probe returned a non-integer".into()),
            Err(error) => ("Trap", error.code.into(), Json::Null),
        };
        Ok(object(vec![
            ("name", name.into()),
            ("type", "size".into()),
            ("op", op.symbol().into()),
            ("left", left.to_string().into()),
            ("right", right.to_string().into()),
            ("status", status.into()),
            ("trap", trap),
            ("value", value),
        ]))
    })
    .collect::<R<Vec<_>>>()?;
    Ok(object(vec![
        ("schema", "laser-codec-pilot-primitive-probes-v1".into()),
        ("usize_bits", usize::BITS.into()),
        ("buffer_allocated", false.into()),
        ("host_length_constructor", "Value::size(usize::MAX)".into()),
        ("cases", Json::Array(cases)),
    ]))
}
fn main() {
    let result = (|| {
        let args = std::env::args().skip(1).collect::<Vec<_>>();
        if args.as_slice() == ["--primitive-probes"] {
            return primitive_probes();
        }
        require(
            args.len() == 1,
            "usage: complete-pilot-oracle SOURCE.lsr < cases.json",
        )?;
        let source = std::fs::read_to_string(&args[0]).map_err(|error| error.to_string())?;
        let mut input = String::new();
        std::io::stdin()
            .read_to_string(&mut input)
            .map_err(|error| error.to_string())?;
        run(
            &args[0],
            &source,
            &Json::parse(&input).map_err(|error| error.to_string())?,
        )
    })();
    match result {
        Ok(result) => println!("{}", result.to_string_compact()),
        Err(error) => {
            eprintln!("Pilot oracle failed: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests;


--- FILE experiments/0002.000-verification/complete/reuse/consumer/scan.lsr SHA256 f7b10593589d6dc82c01fe67edd7c0891d3d82461f311900ca58f2314c5b6547 ---
#[profile(systems)]

/// @ref LLP 0002.000#62-baselines-edits-and-measurements — real Snapback scan_range port; integer gte/lt case only
pub fn scan_range_gte_lt(prefix: []u8, low: i64, high: i64) -> Option<(List<u8>, List<u8>)> ! {alloc, trap} {
  let mut lo = prefix.to_list()
  let mut hi = prefix.to_list()
  hi.push(255)
  let mut lower = prefix.to_list()
  encode([Value.Int(low)], lower)
  if lo < lower {
    lo = lower
  }
  let mut upper = prefix.to_list()
  encode([Value.Int(high)], upper)
  if upper < hi {
    hi = upper
  }
  if lo < hi {
    Some((lo, hi))
  } else {
    None
  }
}

pub fn scan_contains(prefix: []u8, low: i64, high: i64, number: i64, suffix: []u8) -> bool ! {alloc, trap} {
  let range = scan_range_gte_lt(prefix, low, high)
  let mut key = prefix.to_list()
  encode([Value.Int(number)], key)
  for byte in suffix {
    key.push(byte)
  }
  match range {
    Some((lo, hi)) => !(key < lo) && key < hi,
    None => false,
  }
}


--- FILE experiments/0002.000-verification/complete/reuse/bridge/src/main.rs SHA256 5bd85a397637972d0b9f0ee6e63c6a754ebac3432d33b799a4d313244b2f875e ---
//! @ref LLP 0002.000#62-baselines-edits-and-measurements — typed AST extraction for the real range consumer
use laser_core::{FileId, Json, diag::Diagnostics};
use laser_sema::{Res, Tables};
use laser_syntax::ast::*;

type R<T> = Result<T, String>;
fn obj(entries: Vec<(&str, Json)>) -> Json {
    let mut out = Json::object();
    for (key, value) in entries {
        out.set(key, value);
    }
    out
}
fn arr(values: Vec<Json>) -> Json {
    Json::Array(values)
}
fn list(tag: &str, mut values: Vec<Json>) -> Json {
    values.insert(0, tag.into());
    arr(values)
}
fn path(p: &Path) -> R<String> {
    if p.segments.iter().any(|s| !s.args.is_empty()) {
        return Err("generic path".into());
    }
    Ok(p.segments
        .iter()
        .map(|s| s.name.name.as_str())
        .collect::<Vec<_>>()
        .join("."))
}
fn ty(t: &Type) -> R<String> {
    Ok(match &t.kind {
        TypeKind::Path(p) => p
            .segments
            .iter()
            .map(|s| {
                if s.args.is_empty() {
                    Ok(s.name.name.clone())
                } else {
                    Ok(format!(
                        "{}<{}>",
                        s.name.name,
                        s.args.iter().map(ty).collect::<R<Vec<_>>>()?.join(",")
                    ))
                }
            })
            .collect::<R<Vec<_>>>()?
            .join("."),
        TypeKind::View {
            mutable: false,
            elem,
        } => format!("[]{}", ty(elem)?),
        TypeKind::Tuple(xs) => format!("({})", xs.iter().map(ty).collect::<R<Vec<_>>>()?.join(",")),
        _ => return Err("unsupported type".into()),
    })
}
fn pat(p: &Pattern) -> R<Json> {
    Ok(match &p.kind {
        PatternKind::Binding { name, sub: None } => list("bind", vec![name.name.as_str().into()]),
        PatternKind::Path(p) => list("variant", vec![path(p)?.into()]),
        PatternKind::Tuple(xs) => list("tuple", xs.iter().map(pat).collect::<R<_>>()?),
        PatternKind::TupleStruct { path: p, fields } => list(
            "variant",
            vec![
                path(p)?.into(),
                arr(fields.iter().map(pat).collect::<R<_>>()?),
            ],
        ),
        _ => return Err("unsupported pattern".into()),
    })
}
struct Extract<'a> {
    tables: &'a Tables,
}
impl Extract<'_> {
    fn expr(&self, e: &Expr) -> R<Json> {
        let t = self.tables.types.get(&e.id).ok_or("untyped expression")?;
        let node = match &e.kind {
            ExprKind::Path(p) => {
                let resolution = self
                    .tables
                    .resolutions
                    .get(&p.id)
                    .or_else(|| self.tables.resolutions.get(&e.id))
                    .ok_or_else(|| format!("unresolved path {}", path(p).unwrap_or_default()))?;
                let Res::Def(id) = resolution else {
                    return Err("non-definition path".into());
                };
                let d = self.tables.def(*id);
                list(
                    "name",
                    vec![
                        path(p)?.into(),
                        format!("{:?}", d.kind).into(),
                        d.name.as_str().into(),
                        d.parent
                            .map(|p| self.tables.def(p).name.as_str())
                            .unwrap_or("")
                            .into(),
                    ],
                )
            }
            ExprKind::Lit(Lit::Int(n)) if *n < 256 => list("int", vec![(*n as u32).into()]),
            ExprKind::Lit(Lit::Bool(b)) => list("bool", vec![(*b).into()]),
            ExprKind::Call { callee, args } => list(
                "call",
                vec![
                    self.expr(callee)?,
                    arr(args.iter().map(|x| self.expr(x)).collect::<R<_>>()?),
                ],
            ),
            ExprKind::MethodCall {
                receiver,
                method,
                turbofish,
                args,
            } if turbofish.is_empty() => {
                let method_res = self.tables.methods.get(&e.id).ok_or("unresolved method")?;
                let d = self.tables.def(method_res.fn_def);
                list(
                    "method",
                    vec![
                        self.expr(receiver)?,
                        method.name.as_str().into(),
                        d.builtin.as_deref().unwrap_or("").into(),
                        arr(args.iter().map(|x| self.expr(x)).collect::<R<_>>()?),
                    ],
                )
            }
            ExprKind::List(xs) => list("list", xs.iter().map(|x| self.expr(x)).collect::<R<_>>()?),
            ExprKind::Tuple(xs) => {
                list("tuple", xs.iter().map(|x| self.expr(x)).collect::<R<_>>()?)
            }
            ExprKind::Unary {
                op: UnOp::Not,
                expr,
            } => list("not", vec![self.expr(expr)?]),
            ExprKind::Binary { op, lhs, rhs }
                if matches!(op, BinOp::Lt | BinOp::Ge | BinOp::And) =>
            {
                list(
                    "binary",
                    vec![op.symbol().into(), self.expr(lhs)?, self.expr(rhs)?],
                )
            }
            ExprKind::If { cond, then, else_ } => list(
                "if",
                vec![
                    self.expr(cond)?,
                    self.block(then)?,
                    else_
                        .as_ref()
                        .map(|x| self.expr(x))
                        .transpose()?
                        .unwrap_or(Json::Null),
                ],
            ),
            ExprKind::Block(b) => list("block", vec![self.block(b)?]),
            ExprKind::Match { scrutinee, arms } => {
                if arms.iter().any(|a| a.guard.is_some()) {
                    return Err("match guard".into());
                }
                list(
                    "match",
                    vec![
                        self.expr(scrutinee)?,
                        arr(arms
                            .iter()
                            .map(|a| Ok(arr(vec![pat(&a.pat)?, self.expr(&a.body)?])))
                            .collect::<R<_>>()?),
                    ],
                )
            }
            ExprKind::For {
                label: None,
                pat: p,
                iter,
                body,
            } => list("for", vec![pat(p)?, self.expr(iter)?, self.block(body)?]),
            ExprKind::Return(Some(x)) => list("return", vec![self.expr(x)?]),
            _ => return Err(format!("unsupported expression at {}", e.span.start)),
        };
        Ok(obj(vec![("type", format!("{t:?}").into()), ("node", node)]))
    }
    fn block(&self, b: &Block) -> R<Json> {
        Ok(arr(b
            .stmts
            .iter()
            .map(|s| {
                Ok(match &s.kind {
                    StmtKind::Let {
                        mutable,
                        pat: p,
                        ty: None,
                        init,
                    } => list("let", vec![(*mutable).into(), pat(p)?, self.expr(init)?]),
                    StmtKind::Assign {
                        target,
                        op: None,
                        value,
                    } => list("assign", vec![self.expr(target)?, self.expr(value)?]),
                    StmtKind::Expr(e) => list("expr", vec![self.expr(e)?]),
                    _ => return Err("unsupported statement".into()),
                })
            })
            .collect::<R<_>>()?))
    }
}
fn extract(codec: &str, source: &str) -> R<Json> {
    let mut diagnostics = Diagnostics::new();
    let (c, next) = laser_syntax::parse_file(FileId(0), codec, 0, &mut diagnostics);
    let (s, _) = laser_syntax::parse_file(FileId(1), source, next, &mut diagnostics);
    if !diagnostics.items.is_empty() {
        return Err(format!("parse: {:?}", diagnostics.items));
    }
    if c.items.len() != 3 || s.items.len() != 2 {
        return Err("exactly codec enum/two functions and two consumer functions required".into());
    }
    let files = vec![c, s];
    let tables = laser_sema::check_package(&files, &mut diagnostics);
    if diagnostics.has_errors() {
        return Err(format!("sema: {:?}", diagnostics.items));
    }
    let ex = Extract { tables: &tables };
    let mut functions = vec![];
    for (item, expected) in files[1]
        .items
        .iter()
        .zip(["scan_range_gte_lt", "scan_contains"])
    {
        let ItemKind::Fn(f) = &item.kind else {
            return Err("function required".into());
        };
        if !item.attrs.is_empty()
            || !item.is_pub
            || f.name.name != expected
            || f.is_async
            || !f.generics.is_empty()
            || f.self_param.is_some()
            || !f.uses.is_empty()
            || !f.requires.is_empty()
            || !f.ensures.is_empty()
        {
            return Err("unsupported function envelope".into());
        }
        let FnBody::Block(body) = &f.body else {
            return Err("body required".into());
        };
        let params = f
            .params
            .iter()
            .map(|p| {
                if p.mode != ParamMode::Default || !p.attrs.is_empty() {
                    return Err("unsupported param envelope".into());
                }
                Ok(arr(vec![p.name.name.as_str().into(), ty(&p.ty)?.into()]))
            })
            .collect::<R<Vec<_>>>()?;
        let effects = f.effects.as_ref().ok_or("explicit effects required")?;
        if !effects.plus.is_empty()
            || effects
                .effects
                .iter()
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>()
                != ["alloc", "trap"]
        {
            return Err("effects changed".into());
        }
        functions.push(obj(vec![
            ("name", expected.into()),
            ("params", arr(params)),
            (
                "return",
                ty(f.ret.as_ref().ok_or("return required")?)?.into(),
            ),
            ("body", ex.block(body)?),
        ]));
    }
    Ok(obj(vec![
        ("schema", "laser-real-reuse-v1".into()),
        ("functions", arr(functions)),
    ]))
}
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let result = (|| {
        if args.len() != 2 {
            return Err("usage: reuse-bridge CODEC SOURCE".into());
        }
        extract(
            &std::fs::read_to_string(&args[0]).map_err(|e| e.to_string())?,
            &std::fs::read_to_string(&args[1]).map_err(|e| e.to_string())?,
        )
    })();
    match result {
        Ok(ir) => println!("{}", ir.to_string_compact()),
        Err(e) => {
            eprintln!("unsupported extraction: {e}");
            std::process::exit(2);
        }
    }
}


--- FILE experiments/0002.000-verification/complete/reuse/prove.py SHA256 af94e0857f87c27ea34fbacf5aadbb44071d469ec002b24547fb2cd1dbd78985 ---
#!/usr/bin/env python3
"""Source-bound real range consumer: direct encoder expansion vs call law reuse."""
from __future__ import annotations
import argparse
import copy
import gzip
import hashlib
import json
import resource
import sys
import time
from dataclasses import dataclass
from pathlib import Path

import z3

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from proofs import Checker, encoder, encoded_bytes, lex_lt, require_solver_version
from semantics import MAX_I64, MIN_I64, USIZE_MAX, WIDTH, conjunction, load_ir


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def structural_lemmas(checker):
    """Exact lex definition, arbitrary prefix/suffix, fixed nine-byte atom."""
    byte = z3.BitVecSort(8)
    prefix = z3.Array('arbitrary_prefix_bytes', z3.IntSort(), byte)
    suffix = z3.Array('arbitrary_suffix_bytes', z3.IntSort(), byte)
    a = [z3.BitVec('atom_a_' + str(i), 8) for i in range(9)]
    b = [z3.BitVec('atom_b_' + str(i), 8) for i in range(9)]
    p, s, i, j = z3.Ints('prefix_length suffix_length first_difference earlier_index')
    def digit(xs, k):
        result = xs[-1]
        for n in reversed(range(8)):
            result = z3.If(k == n, xs[n], result)
        return result
    def key_at(k):
        return z3.If(k < p, prefix[k], z3.If(k < p + 9, digit(a, k-p), suffix[k-p-9]))
    def bound_at(k):
        return z3.If(k < p, prefix[k], digit(b, k-p))
    def full_lt(left_len, right_len, left_at, right_at):
        earlier = z3.ForAll([j], z3.Implies(z3.And(j >= 0, j < i), left_at(j) == right_at(j)))
        mismatch = z3.Exists([i], z3.And(i >= 0, i < left_len, i < right_len, earlier,
                                        z3.ULT(left_at(i), right_at(i))))
        common = z3.ForAll([j], z3.Implies(z3.And(j >= 0, j < left_len), left_at(j) == right_at(j)))
        return z3.Or(mismatch, z3.And(left_len < right_len, common))
    fixed = z3.Or(*[z3.And(*[a[j] == b[j] for j in range(k)], z3.ULT(a[k], b[k])) for k in range(9)])
    theorem = full_lt(p+9+s, p+9, key_at, bound_at) == fixed
    checker.prove('structure.arbitrary-prefix-and-suffix', [p >= 0, s >= 0], theorem)
    def prefix_at(k): return prefix[k]
    def atom_at(k): return z3.If(k < p, prefix[k], digit(a, k-p))
    checker.prove('structure.prefix-shorter-than-atom', [p >= 0], full_lt(p,p+9,prefix_at,atom_at))
    def end_at(k): return z3.If(k < p, prefix[k], z3.BitVecVal(255,8))
    checker.prove('structure.atom-below-prefix-end', [p >= 0,a[0] == z3.BitVecVal(2,8)], full_lt(p+9,p+1,atom_at,end_at))
    # The loop is exact repeated push: after k iterations the old prefix plus
    # the first k suffix bytes, with sufficient mathematical usize capacity.
    k, length = z3.Ints('suffix_iteration appended_length')
    checker.prove('structure.suffix-loop-capacity', [p >= 0,s >= 0,p+9+s <= USIZE_MAX,k >= 0,k < s,length == p+9+k],
                  z3.And(length < USIZE_MAX,length+1 == p+9+(k+1)))
    checker.prove('structure.suffix-loop-termination', [k >= 0,k < s], z3.And(s-(k+1)>=0,s-(k+1)<s-k))
    old = z3.Array('loop_old_bytes',z3.IntSort(),byte)
    current = z3.Array('loop_current_bytes',z3.IntSort(),byte)
    index = z3.Int('loop_arbitrary_index')
    def invariant(contents, count):
        return z3.And(z3.ForAll([index],z3.Implies(z3.And(index>=0,index<p+9),contents[index]==old[index])),
            z3.ForAll([index],z3.Implies(z3.And(index>=0,index<count),contents[p+9+index]==suffix[index])))
    checker.prove('structure.suffix-loop-invariant-entry',[p>=0],invariant(old,0))
    updated=z3.Store(current,p+9+k,suffix[k])
    checker.prove('structure.suffix-loop-invariant-step',[p>=0,k>=0,k<s,invariant(current,k)],invariant(updated,k+1))
    combined=z3.If(index<p+9,old[index],suffix[index-p-9])
    checker.prove('structure.suffix-loop-exact-exit',[p>=0,s>=0,k==s,invariant(current,k),index>=0,index<p+9+s],current[index]==combined)
    return [q['name'] for q in checker.queries]


@dataclass(frozen=True)
class Bytes:
    parts: tuple


@dataclass(frozen=True)
class Integer:
    name: str


@dataclass
class State:
    env: dict
    path: object
    value: object = None
    returned: bool = False

    def fork(self, condition):
        return State(copy.copy(self.env), z3.simplify(z3.And(self.path, condition)))


class Consumer:
    """Fail-closed interpreter of the bridge's typed AST and sequence pieces.

    Sequence comparisons are reduced only by the successful structural lemmas.
    No sample length or concrete prefix/suffix replaces the universal premise.
    """
    def __init__(self, ast, ir, route):
        if ast.get('schema') != 'laser-real-reuse-v1': raise ValueError('bad consumer schema')
        self.functions = {f['name']: f for f in ast['functions']}
        if set(self.functions) != {'scan_range_gte_lt','scan_contains'}: raise ValueError('function set changed')
        expected = {'scan_range_gte_lt': (['[]u8','i64','i64'],'Option<(List<u8>,List<u8>)>'),
                    'scan_contains': (['[]u8','i64','i64','i64','[]u8'],'bool')}
        for name,(params,ret) in expected.items():
            f=self.functions[name]
            if [p[1] for p in f['params']] != params or f['return'] != ret: raise ValueError('caller signature changed')
        self.ir,self.route=ir,route
        self.numbers={n:z3.BitVec('consumer_'+n,WIDTH) for n in ['low','high','number']}
        self.domain=conjunction(z3.And(n>=MIN_I64,n<=MAX_I64) for n in self.numbers.values())
        self.encoded={}
        self.laws=[]
        self.comparisons={}
        self.prefix_length,self.suffix_length=z3.Ints('consumer_prefix_length consumer_suffix_length')
        self.length_domain=z3.And(self.prefix_length>=0,self.suffix_length>=0,
                                   self.prefix_length+9+self.suffix_length<=USIZE_MAX)
    def bytes(self,name):
        if name not in self.encoded:
            self.encoded[name]=encoded_bytes(encoder(self.ir,self.numbers[name],prefix='direct_'+name))
        return self.encoded[name]
    def comparison(self,a,b):
        if self.route=='direct': return lex_lt(self.bytes(a),self.bytes(b))
        pair=(a,b)
        if pair not in self.comparisons:
            result=z3.Bool('call_order_'+a+'_'+b)
            self.comparisons[pair]=result
            self.laws.append(result==(self.numbers[a]<self.numbers[b]))
        return self.comparisons[pair]
    def less(self,left,right):
        if not isinstance(left,Bytes) or not isinstance(right,Bytes): raise ValueError('only byte sequence comparison supported')
        a,b=list(left.parts),list(right.parts)
        while a and b and a[0]==b[0]: a.pop(0);b.pop(0)
        if not a:return z3.BoolVal(bool(b))
        if not b:return z3.BoolVal(False)
        if a[0][0]=='atom' and b[0]==('byte',255):
            if len(a)!=1 or len(b)!=1: raise ValueError('end-bound shape changed')
            # G01 establishes exact tag2 in both routes; the structural lemma then applies.
            return z3.BoolVal(True)
        if a[0][0]=='atom' and b[0][0]=='atom' and len(b)==1 and (len(a)==1 or a[1:]==[('suffix',)]):
            return self.comparison(a[0][1],b[0][1])
        raise ValueError('unsupported sequence comparison '+repr((a,b)))
    def call(self,name,args,state):
        f=self.functions[name]
        if len(args)!=len(f['params']):raise ValueError('caller arity changed')
        entered=State({p[0]:v for p,v in zip(f['params'],args)},state.path)
        return self.block(f['body'],[entered])
    def name(self,e):
        n=e['node']
        if n[0]!='name' or n[2] not in ['Param','Local']:raise ValueError('ordinary local place required')
        return n[1]
    def expression(self,e,state):
        n=e['node'];kind=n[0]
        if kind=='name':
            if n[2] in ['Local','Param']:
                if n[1] not in state.env:raise ValueError('unbound local')
                state.value=state.env[n[1]]
            elif n[1:] == ['None','Variant','None','Option']:state.value=('None',)
            else: state.value=('callable',*n[1:])
        elif kind in ['int','bool']:state.value=n[1]
        elif kind in ['tuple','list']:
            vals=[]
            for child in n[1:]:
                outcomes=self.expression(child,state)
                if len(outcomes)!=1:raise ValueError('branching literal unsupported')
                state=outcomes[0];vals.append(state.value)
            state.value=tuple(vals) if kind=='tuple' else vals
        elif kind=='not':
            state=self.one(n[1],state);state.value=z3.Not(state.value)
        elif kind=='binary':
            state=self.one(n[2],state);left=state.value;state=self.one(n[3],state);right=state.value
            state.value={'<':lambda:self.less(left,right),'>=':lambda:z3.Not(self.less(left,right)),
                         '&&':lambda:z3.And(left,right)}[n[1]]()
        elif kind=='method':
            receiver=self.name(n[1]);state=self.one(n[1],state);value=state.value
            if n[2:4]==['to_list','view.to_list'] and not n[4] and isinstance(value,Bytes):state.value=Bytes(value.parts)
            elif n[2:4]==['push','list.push'] and len(n[4])==1 and isinstance(value,Bytes):
                state=self.one(n[4][0],state)
                if state.value!=255:raise ValueError('only exact end byte255 push supported outside suffix loop')
                state.env[receiver]=Bytes((*value.parts,('byte',255)));state.value=None
            else:raise ValueError('unsupported resolved primitive method')
        elif kind=='call':
            callee=n[1]['node']
            if callee[0]!='name':raise ValueError('direct resolved call required')
            vals=[]
            for arg in n[2]:state=self.one(arg,state);vals.append(state.value)
            if callee[1:]==['Value.Int','Variant','Int','Value'] and len(vals)==1 and isinstance(vals[0],Integer):state.value=('Int',vals[0])
            elif callee[1:]==['Some','Variant','Some','Option'] and len(vals)==1:state.value=('Some',vals[0])
            elif callee[1:]==['encode','Fn','encode','']:
                if len(vals)!=2 or not isinstance(vals[0],list) or len(vals[0])!=1 or vals[0][0][0]!='Int' or not isinstance(vals[1],Bytes):raise ValueError('only one exact integer encode call supported')
                out=self.name(n[2][1]);state.env[out]=Bytes((*vals[1].parts,('atom',vals[0][0][1].name)));state.value=None
            elif callee[2]=='Fn' and callee[1] in self.functions and callee[3]==callee[1] and callee[4]=='':
                nested=self.call(callee[1],vals,state)
                return [State(copy.copy(state.env),s.path,s.value) for s in nested]
            else:raise ValueError('unsupported resolved call '+repr(callee))
        elif kind=='block':return self.block(n[1],[state])
        elif kind=='if':
            state=self.one(n[1],state);condition=state.value;answer=[]
            for cond,body in [(condition,n[2]),(z3.Not(condition),None)]:
                branch=state.fork(cond)
                if z3.is_false(branch.path):continue
                if body is not None:answer.extend(self.block(body,[branch]))
                elif n[3] is None:branch.value=None;answer.append(branch)
                else:answer.extend(self.expression(n[3],branch))
            return answer
        elif kind=='match':
            state=self.one(n[1],state);value=state.value
            if not isinstance(value,tuple) or value[0] not in ['Some','None']:raise ValueError('only Option match supported')
            selected=[]
            for pattern,body in n[2]:
                if pattern[0]!='variant' or pattern[1] not in ['Some','None']:raise ValueError('Option patterns required')
                if pattern[1]!=value[0]:continue
                if value[0]=='Some':
                    if len(pattern)!=3 or len(pattern[2])!=1:raise ValueError('Some tuple pattern required')
                    self.bind(pattern[2][0],value[1],state)
                selected.extend(self.expression(body,state))
            if not selected:raise ValueError('missing Option case')
            return selected
        elif kind=='for':
            state=self.one(n[2],state)
            if state.value!=Bytes((('suffix',),)) or n[1][0]!='bind':raise ValueError('only immutable arbitrary suffix loop supported')
            body=n[3]
            if len(body)!=1 or body[0][0]!='expr':raise ValueError('suffix loop body changed')
            push=body[0][1]['node']
            if push[0]!='method' or push[2:4]!=['push','list.push'] or len(push[4])!=1:raise ValueError('exact single suffix push required')
            pushed=push[4][0]['node']
            if pushed[0]!='name' or pushed[1]!=n[1][1] or pushed[2]!='Local':raise ValueError('loop must append exact current byte')
            receiver=self.name(push[1]);old=state.env[receiver]
            if not isinstance(old,Bytes):raise ValueError('suffix receiver is not bytes')
            state.env[receiver]=Bytes((*old.parts,('suffix',)));state.value=None
        elif kind=='return':
            state=self.one(n[1],state);state.returned=True
        else:raise ValueError('unsupported AST expression '+kind)
        return [state]
    def one(self,e,state):
        result=self.expression(e,state)
        if len(result)!=1:raise ValueError('unsupported nested branching expression')
        return result[0]
    def bind(self,pattern,value,state):
        if pattern[0]=='bind':state.env[pattern[1]]=value
        elif pattern[0]=='tuple' and isinstance(value,tuple) and len(value)==len(pattern)-1:
            for p,v in zip(pattern[1:],value):self.bind(p,v,state)
        else:raise ValueError('unsupported binding')
    def block(self,body,states):
        for stmt in body:
            next_=[]
            for state in states:
                if state.returned:next_.append(state);continue
                if stmt[0]=='let':
                    for out in self.expression(stmt[3],state):self.bind(stmt[2],out.value,out);next_.append(out)
                elif stmt[0]=='assign':
                    name=self.name(stmt[1]);state=self.one(stmt[2],state);state.env[name]=state.value;state.value=None;next_.append(state)
                elif stmt[0]=='expr':next_.extend(self.expression(stmt[1],state))
                else:raise ValueError('unsupported AST statement')
            states=next_
        return states


def run(args):
    require_solver_version()
    ir=load_ir(args.ir);ast=json.loads(Path(args.consumer_ir).read_text())
    unsigned={k:v for k,v in ast.items() if k!='ir_sha256'}
    if ast.get('ir_sha256')!=hashlib.sha256(json.dumps(unsigned,sort_keys=True,separators=(',',':')).encode()).hexdigest():raise ValueError('consumer IR hash mismatch')
    if ast['source']['sha256']!=digest(args.source) or ast['codec_sha256']!=ir['source']['sha256'] or digest(args.codec)!=ir['source']['sha256']:raise ValueError('source/consumer/codec binding mismatch')
    library=json.loads(Path(args.library).read_text())
    if library.get('schema')!='laser-codec-complete-proof-report-v1' or library.get('ir_sha256')!=ir['ir_sha256']:raise ValueError('library report binding mismatch')
    required=['G01','G06']+(['G04'] if args.route=='reuse' else [])
    if library.get('status') is not None or library.get('solver')!={'name':'Z3','library':'4.15.3','package':'4.15.3.0'}:raise ValueError('unsupported library report or solver')
    dependencies=library.get('dependency_hashes')
    if not dependencies or any(digest(path)!=value for path,value in dependencies.items()):raise ValueError('library tool dependency binding mismatch')
    goals={g['goal']:g['status'] for g in library['goals']}
    queries={q['name']:q['status'] for q in library['queries']}
    if any(goals.get(g)!='proved' for g in required):raise ValueError('source-bound library dependency unproved')
    for goal in library['goals']:
        if goal['goal'] in required and (not goal.get('queries') or any(queries.get(q)!='proved' for q in goal['queries'])):raise ValueError('library query dependency missing or unproved')
    artifact=library.get('query_artifact',{})
    if not artifact.get('path') or digest(artifact['path'])!=artifact.get('sha256'):raise ValueError('library query artifact binding mismatch')
    checker=Checker(args.seed,args.timeout_ms)
    structural=structural_lemmas(checker)
    consumer=Consumer(ast,ir,args.route)
    state=State({},z3.BoolVal(True))
    prefix,suffix=Bytes((('prefix',),)),Bytes((('suffix',),))
    low,high,number=[Integer(n) for n in ['low','high','number']]
    interval=consumer.call('scan_range_gte_lt',[prefix,low,high],state)
    contains=consumer.call('scan_contains',[prefix,low,high,number,suffix],state)
    exists=z3.Or(*[s.path for s in interval if isinstance(s.value,tuple) and s.value[0]=='Some'])
    membership=z3.Or(*[z3.And(s.path,s.value) for s in contains])
    n=consumer.numbers
    premises=[consumer.domain,consumer.length_domain,*consumer.laws]
    checker.prove('consumer.interval-exists-iff',premises,exists==(n['low']<n['high']),structural)
    checker.prove('consumer.byte-membership-iff',premises,membership==z3.And(n['number']>=n['low'],n['number']<n['high']),structural)
    report={'schema':'laser-real-reuse-report-v1','route':args.route,'queries':checker.queries,
            'source':ast['source'],'codec_source':ir['source'],'ir_sha256':ir['ir_sha256'],
            'library_report_sha256':digest(args.library),'library_dependencies':required,
            'all_proved':all(q['status']=='proved' for q in checker.queries),
            'statement':'All i64 low/high/x, arbitrary finite byte prefix/suffix with prefix.len+9+suffix.len<=usize64_max: normal returned interval exists iff low<high; encoded key membership iff low<=x<high.',
            'assumptions':['same source codec/IR and exact successful library dependencies','64-bit host usize; successful host allocation/execution; no post-abort observation','immutable prefix/suffix views and unique mutable local lists; typed source calls','typed AST extraction, symbolic source interpreter, primitive list clone/push/iteration and first-difference lex semantics trusted'],
            'comparison_laws':len(consumer.laws),'direct_encoder_bundles':len(consumer.encoded),
            'contains_outcome_paths':len(contains),'interval_outcome_paths':len(interval)}
    return report


def main():
    p=argparse.ArgumentParser()
    for option in ['ir','consumer-ir','source','codec','library','output']:p.add_argument('--'+option,required=True)
    p.add_argument('--route',choices=['direct','reuse'],required=True);p.add_argument('--seed',type=int,default=17);p.add_argument('--timeout-ms',type=int,default=10000)
    args=p.parse_args();start,cpu=time.perf_counter(),time.process_time()
    try:report=run(args)
    except (ValueError,KeyError,TypeError,OSError,RuntimeError,z3.Z3Exception) as error:report={'schema':'laser-real-reuse-report-v1','route':args.route,'all_proved':False,'status':'binding-or-fragment-rejected','error':str(error),'queries':[]}
    queries={q['name']:q.pop('_smt2') for q in report['queries'] if '_smt2' in q}
    artifact=Path(args.output).with_suffix('.queries.json.gz');artifact.write_bytes(gzip.compress(json.dumps(queries,sort_keys=True).encode(),mtime=0))
    report.update(wall_seconds=time.perf_counter()-start,cpu_seconds=time.process_time()-cpu,peak_rss_bytes=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,query_artifact_sha256=digest(artifact))
    Path(args.output).write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps({k:report.get(k) for k in ['route','all_proved','status','error','wall_seconds']}))
    return 0 if report['all_proved'] else 2

if __name__=='__main__':raise SystemExit(main())


--- FILE experiments/0002.000-verification/complete/reuse/run.py SHA256 289bc2f73d546bbe845af575f9e387689169355cc6f7d4628ea6518eb8361e6a ---
#!/usr/bin/env python3
"""Measure the real scan consumer's complete observable maintenance pipeline."""
from __future__ import annotations
import argparse
import hashlib
import json
import platform
import re
import resource
import statistics
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

HERE=Path(__file__).resolve().parent
COMPLETE=HERE.parent
EXPERIMENT=COMPLETE.parent
ROOT=EXPERIMENT.parents[1]


def digest(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def hashes(paths):return {str(p.resolve()):digest(p) for p in sorted(set(paths)) if p.is_file()}
def canonical(value):return hashlib.sha256(json.dumps(value,sort_keys=True,separators=(',',':')).encode()).hexdigest()


class Runner:
    def __init__(self,out):self.out=out;self.runs=[]
    def invoke(self,command,label,timeout=60):
        start,cpu=time.perf_counter(),resource.getrusage(resource.RUSAGE_CHILDREN)
        process=subprocess.Popen([str(x) for x in command],cwd=ROOT,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        try:stdout,stderr=process.communicate(timeout=timeout);code=process.returncode
        except subprocess.TimeoutExpired:process.kill();stdout,stderr=process.communicate();code=124;stderr+='\nTIMEOUT\n'
        after=resource.getrusage(resource.RUSAGE_CHILDREN)
        (self.out/(label+'.stdout')).write_text(stdout);(self.out/(label+'.stderr')).write_text(stderr)
        result={'command':[str(x) for x in command],'pid':process.pid,'label':label,'exit':code,'wall_seconds':time.perf_counter()-start,
                'cpu_seconds':after.ru_utime+after.ru_stime-cpu.ru_utime-cpu.ru_stime,'children_maxrss_highwater':after.ru_maxrss}
        self.runs.append(result)
        print(json.dumps({'command':label,'exit':code,'seconds':result['wall_seconds']}),flush=True)
        return result,stdout
    def require(self,command,label):
        result,stdout=self.invoke(command,label)
        if result['exit']:raise RuntimeError(label+' failed')
        return result,stdout


def generate_tests(rows):
    if len(rows)!=108:raise ValueError('fixture census must be exactly108, no empty/vacuous fixtures')
    seq=lambda xs:'['+', '.join(map(str,xs))+']'
    lines=['#[profile(systems)]','test "real Snapback scan range integer port matches original application source fixtures" {']
    for r in rows:
        args=', '.join([seq(r['prefix']),str(r['low']),str(r['high'])])
        interval='None' if r['interval'] is None else 'Some(('+seq(r['interval'][0])+', '+seq(r['interval'][1])+'))'
        lines.append(f'  assert scan_range_gte_lt({args}) == {interval}')
        lines.append('  assert scan_contains('+args+', '+str(r['number'])+', '+seq(r['suffix'])+') == '+str(r['contains']).lower())
    return '\n'.join([*lines,'}'])+'\n'


def extract_consumer(runner,bridge,package,label):
    result,stdout=runner.invoke([bridge,package/'codec.lsr',package/'scan.lsr'],label)
    if result['exit']:return result,None
    ast=json.loads(stdout)
    ast['source']={'path':str((package/'scan.lsr').resolve()),'sha256':digest(package/'scan.lsr')}
    ast['codec_sha256']=digest(package/'codec.lsr')
    ast['ir_sha256']=canonical(ast)
    path=runner.out/(label+'.ir.json');path.write_text(json.dumps(ast,indent=2)+'\n')
    return result,path


def read_fresh(path,run):
    if run['exit'] or not path.is_file():return {'all_proved':False,'status':'failed-process'}
    try:return json.loads(path.read_text())
    except (OSError,ValueError):return {'all_proved':False,'status':'malformed-report'}


def variant_sources(original):
    lower='''  let mut lower = prefix.to_list()
  encode([Value.Int(low)], lower)
  if lo < lower {
    lo = lower
  }
'''
    upper='''  let mut upper = prefix.to_list()
  encode([Value.Int(high)], upper)
  if upper < hi {
    hi = upper
  }
'''
    if lower+upper not in original:raise ValueError('baseline consumer shape changed')
    rename=original
    for a,b in [('low','lower_limit'),('high','upper_limit'),('lo','start'),('hi','stop'),('key','encoded_key')]:rename=re.sub(r'\b'+a+r'\b',b,rename)
    early=original.replace('''  if lo < hi {
    Some((lo, hi))
  } else {
    None
  }
''','''  if lo >= hi {
    return None
  }
  Some((lo, hi))
''')
    return {'baseline':original,'rename':rename,'reorder-independent-bounds':original.replace(lower+upper,upper+lower),'early-empty-return':early,
            'wrong-upper-value':original.replace('encode([Value.Int(high)], upper)','encode([Value.Int(low)], upper)'),
            'wrong-lower-max':original.replace('if lo < lower','if lower < lo'),
            'unsupported-suffix-effect':original.replace('key.push(byte)','key.push(255)'),
            'unsupported-extra-effect':original.replace('hi.push(255)','hi.push(255)\n  lo.push(0)')}


def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args()
    out=args.output.resolve()
    if out.exists() and any(out.iterdir()):p.error('output must be fresh or empty')
    out.mkdir(parents=True,exist_ok=True);runner=Runner(out)
    started=time.perf_counter();start_utc=datetime.now(timezone.utc).isoformat()
    report={'schema':'laser-real-reuse-cost-v1','start_utc':start_utc,'platform':platform.platform(),'python':sys.version,
            'runs':runner.runs,'trials':[],'controls':{},'unmeasured':['human hours','per-route authoring effort','per-route model calls/tokens','hardware-cold filesystem state'],
            'timing_labels':'fresh-build means a new target directory; fresh-process means Python restarted; warm means same machine and build artifacts, not a persistent solver',
            'cost_scope':'automated wall/CPU/RSS/logs, fresh build, type/Pilot checks, actual-source fixtures, extraction, full library proving, caller proving, controls; engineering/review labor reported separately'}
    input_paths=[*HERE.glob('*.py'),*HERE.glob('*.rs'),*HERE.glob('*.json'),*HERE.glob('*.jsonl'),*HERE.glob('bridge/src/*.rs'),HERE/'bridge/Cargo.toml',HERE/'bridge/Cargo.lock',*HERE.glob('consumer/*'),
                 COMPLETE/'proofs.py',COMPLETE/'semantics.py',EXPERIMENT/'bridge/extract.py',*list((EXPERIMENT/'bridge/src').glob('*.rs')),
                 *list((ROOT/'crates').glob('*/src/**/*.rs')),*list((ROOT/'crates').glob('*/Cargo.toml')),ROOT/'std/prelude.lsr',ROOT/'target/debug/laser',ROOT/'Cargo.toml',ROOT/'Cargo.lock']
    report['inputs_before']=hashes(input_paths)
    try:
        runner.require(['cargo','build','--manifest-path',EXPERIMENT/'bridge/Cargo.toml'],'setup-complete-bridge-warm-build')
        fresh_target=out/'fresh-build/target'
        build,unused=runner.require(['cargo','build','--manifest-path',HERE/'bridge/Cargo.toml','--target-dir',fresh_target],'setup-reuse-bridge-fresh-build')
        bridge=fresh_target/'debug/reuse-bridge'
        runner.require(['cargo','build','--manifest-path',HERE/'bridge/Cargo.toml','--target-dir',fresh_target],'setup-reuse-bridge-warm-build')
        provenance=json.loads((HERE/'provenance.json').read_text())
        if digest(HERE/'upstream_key.rs')!=provenance['source']['snapback4/crates/snapback4-core/src/key.rs'] or digest(HERE/'upstream_scan_range.rs')!=provenance['scan_range_slice']['sha256']:raise ValueError('frozen upstream source hashes changed')
        native=fresh_target/'upstream-fixture'
        runner.require(['rustc','--edition=2024',HERE/'upstream_fixture.rs','-o',native],'setup-original-application-compile')
        fixture_run,fixture_text=runner.require([native],'setup-original-application-fixtures')
        if fixture_text!=(HERE/'fixtures.jsonl').read_text():raise ValueError('original application output differs from committed fixtures')
        rows=[json.loads(line) for line in fixture_text.splitlines()];tests=generate_tests(rows)
        report['fixture_cases']=len(rows);report['fixture_sha256']=digest(HERE/'fixtures.jsonl')
        scan=(HERE/'consumer/scan.lsr').read_text();codec=(ROOT/'examples/key_encoder/codec.lsr').read_text()
        sources=variant_sources(scan);libraries={}
        cases=[('baseline',17),('baseline',29),('baseline',43),('rename',17),('reorder-independent-bounds',17),('early-empty-return',17),('codec-rename',17),('codec-reassociate',17)]
        # Alternate route order; baseline seeds precede edits so the shared setup
        # and exact library reuse are visible, not charged invisibly to reuse.
        for index,(name,seed) in enumerate(cases):
            label=name+'-'+str(seed);package=out/label;package.mkdir()
            source=sources.get(name,scan)
            code=codec
            if name=='codec-rename':code=re.sub(r'\bshift\b','shift_bits',codec)
            if name=='codec-reassociate':code=codec.replace('((7 - i) * 8)','(56 - i * 8)')
            (package/'codec.lsr').write_text(code);(package/'scan.lsr').write_text(source);(package/'tests.lsr').write_text(tests);(package/'package.json').write_bytes((HERE/'consumer/package.json').read_bytes())
            check,_=runner.require([ROOT/'target/debug/laser','check',package],label+'-type-check')
            pilot,_=runner.require([ROOT/'target/debug/laser','test',package],label+'-pilot-fixtures')
            extraction,consumer_ir=extract_consumer(runner,bridge,package,label+'-consumer-extract')
            if consumer_ir is None:raise RuntimeError('consumer extraction failed')
            code_hash=digest(package/'codec.lsr')
            fresh_library=code_hash not in libraries
            if fresh_library:
                extraction_run,ir_text=runner.require([sys.executable,EXPERIMENT/'bridge/extract.py','--complete',package/'codec.lsr'],label+'-library-extract')
                ir_path=out/(label+'-library.ir.json');ir_path.write_text(ir_text)
                library_path=out/(label+'-library.json')
                library_run,_=runner.require([sys.executable,COMPLETE/'proofs.py','--ir',ir_path,'--output',library_path,'--seed',seed,'--timeout-ms','10000'],label+'-library-prove')
                library=read_fresh(library_path,library_run)
                if len(library.get('goals',[]))!=7 or any(g['status']!='proved' for g in library['goals']):raise RuntimeError('complete library is not proved')
                library['dependency_hashes']=hashes([COMPLETE/'proofs.py',COMPLETE/'semantics.py',EXPERIMENT/'bridge/extract.py',
                    *list((EXPERIMENT/'bridge/src').glob('*.rs')),*list((ROOT/'crates').glob('*/src/**/*.rs')),
                    *list((ROOT/'crates').glob('*/Cargo.toml')),EXPERIMENT/'bridge/Cargo.toml',EXPERIMENT/'bridge/Cargo.lock',
                    EXPERIMENT/'bridge/target/debug/codec-bridge',ROOT/'Cargo.toml',ROOT/'Cargo.lock',ROOT/'std/prelude.lsr'])
                library_path.write_text(json.dumps(library,indent=2)+'\n')
                libraries[code_hash]=(ir_path,library_path)
            ir_path,library_path=libraries[code_hash]
            trial={'name':name,'seed':seed,'library_cache_hit':not fresh_library,'shared_caller_maintenance_seconds':check['wall_seconds']+pilot['wall_seconds']+extraction['wall_seconds'],
                   'source_sha256':digest(package/'scan.lsr'),'codec_sha256':code_hash,'routes':{}}
            for route in (['direct','reuse'] if index%2==0 else ['reuse','direct']):
                proof_path=out/(label+'-'+route+'.json')
                invocation,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',consumer_ir,'--source',package/'scan.lsr','--codec',package/'codec.lsr','--library',library_path,'--route',route,'--seed',seed,'--output',proof_path],label+'-'+route)
                result=read_fresh(proof_path,invocation)
                trial['routes'][route]={'process':invocation,'all_proved':result.get('all_proved',False),'proof_wall_seconds':result.get('wall_seconds'),'caller_query_seconds':sum(q['wall_seconds'] for q in result.get('queries',[]) if q['name'].startswith('consumer.')),
                                        'query_bytes':sum(q.get('smt2_bytes',0) for q in result.get('queries',[]))}
            report['trials'].append(trial)
        baseline_package=out/'baseline-17';ir_path,library_path=libraries[digest(baseline_package/'codec.lsr')]
        for name in ['wrong-upper-value','wrong-lower-max','unsupported-suffix-effect','unsupported-extra-effect']:
            package=out/name;package.mkdir()
            for file in ['codec.lsr','tests.lsr','package.json']:(package/file).write_bytes((baseline_package/file).read_bytes())
            (package/'scan.lsr').write_text(sources[name])
            pilot,_=runner.invoke([ROOT/'target/debug/laser','test',package],name+'-pilot')
            extracted,consumer_ir=extract_consumer(runner,bridge,package,name+'-extract')
            control={'pilot_detected':pilot['exit']!=0,'extraction_exit':extracted['exit'],'routes':{}}
            if consumer_ir:
                for route in ['direct','reuse']:
                    output=out/(name+'-'+route+'.json')
                    invocation,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',consumer_ir,'--source',package/'scan.lsr','--codec',package/'codec.lsr','--library',library_path,'--route',route,'--output',output],name+'-'+route)
                    result=json.loads(output.read_text()) if output.is_file() else {}
                    control['routes'][route]={'exit':invocation['exit'],'all_proved':result.get('all_proved',False),'status':result.get('status'),'queries':{q['name']:q['status'] for q in result.get('queries',[])}}
            control['classification']='semantic defect' if name.startswith('wrong-') else 'unsupported edit; fixtures may preserve claimed behavior'
            proof_rejected=extracted['exit']!=0 or bool(control['routes']) and all(not v['all_proved'] for v in control['routes'].values())
            control['detected']=proof_rejected and (control['pilot_detected'] if name.startswith('wrong-') else True)
            report['controls'][name]=control
        # Copying a prior AST onto a changed consumer must fail before proving.
        _,baseline_ir=extract_consumer(runner,bridge,baseline_package,'stale-consumer-original-extract')
        stale_output=out/'stale-consumer.json'
        stale,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',baseline_ir,'--source',out/'wrong-upper-value/scan.lsr','--codec',baseline_package/'codec.lsr','--library',library_path,'--route','reuse','--output',stale_output],'stale-consumer-reject')
        stale_report=json.loads(stale_output.read_text())
        report['controls']['stale-consumer']={'detected':stale['exit']!=0 and not stale_report['all_proved'],'status':stale_report.get('status')}
        # Evidence validation controls do not alter the actual frozen tools.
        baseline_library=json.loads(library_path.read_text())
        faulty={}
        stale_tool=json.loads(json.dumps(baseline_library));first=next(iter(stale_tool['dependency_hashes']));stale_tool['dependency_hashes'][first]='0'*64;faulty['stale-library-tool-manifest']=stale_tool
        missing=json.loads(json.dumps(baseline_library));missing['queries']=[q for q in missing['queries'] if q['name']!='G04.order-iff'];faulty['missing-library-order-query']=missing
        artifact=json.loads(json.dumps(baseline_library));artifact['query_artifact']['sha256']='0'*64;faulty['stale-library-query-artifact']=artifact
        for name,broken in faulty.items():
            broken_path=out/(name+'-input.json');broken_path.write_text(json.dumps(broken,indent=2)+'\n');result_path=out/(name+'.json')
            command,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',baseline_ir,'--source',baseline_package/'scan.lsr','--codec',baseline_package/'codec.lsr','--library',broken_path,'--route','reuse','--output',result_path],name)
            result=json.loads(result_path.read_text()) if result_path.is_file() else {}
            report['controls'][name]={'detected':command['exit']!=0 and not result.get('all_proved',False),'status':result.get('status'),'error':result.get('error')}
        renamed=out/'codec-rename-17';renamed_ir,renamed_library=libraries[digest(renamed/'codec.lsr')]
        _,renamed_consumer=extract_consumer(runner,bridge,renamed,'stale-library-new-source-extract');stale_library_output=out/'stale-library-source.json'
        command,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',renamed_ir,'--consumer-ir',renamed_consumer,'--source',renamed/'scan.lsr','--codec',renamed/'codec.lsr','--library',library_path,'--route','reuse','--output',stale_library_output],'stale-library-source-reject')
        result=json.loads(stale_library_output.read_text()) if stale_library_output.is_file() else {}
        report['controls']['stale-library-source']={'detected':command['exit']!=0 and not result.get('all_proved',False),'status':result.get('status'),'error':result.get('error')}
        report['success']=all(t['routes'][r]['all_proved'] for t in report['trials'] for r in ['direct','reuse']) and all(c['detected'] for c in report['controls'].values())
    except (RuntimeError,ValueError,KeyError,OSError) as error:report.update(success=False,error=str(error))
    report['inputs_after']=hashes(input_paths)
    report['input_drift']={path:{'before':value,'after':report['inputs_after'].get(path)} for path,value in report['inputs_before'].items() if report['inputs_after'].get(path)!=value}
    if report['input_drift']:report['success']=False
    report['total_wall_seconds']=time.perf_counter()-started;report['finish_utc']=datetime.now(timezone.utc).isoformat()
    report['automated_command_count']=len(runner.runs)
    baseline=[t for t in report['trials'] if t['name']=='baseline']
    report['baseline_summary']={route:{'median_fresh_process_seconds':statistics.median(t['routes'][route]['process']['wall_seconds'] for t in baseline),
                                      'median_caller_query_seconds':statistics.median(t['routes'][route]['caller_query_seconds'] for t in baseline)} for route in ['direct','reuse']} if baseline else {}
    (out/'summary.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps({'success':report['success'],'summary':str(out/'summary.json'),'seconds':report['total_wall_seconds'],'error':report.get('error')}))
    return 0 if report['success'] else 2

if __name__=='__main__':raise SystemExit(main())


--- FILE crates/laser-pilot/src/numbers.rs SHA256 771fa5a30447a050e9250b383df9f63a54bbfdc740f913f3fdcdbeb5dc3d4668 ---
use crate::{
    fault::{RuntimeResult, Trap},
    value::Value,
};
use laser_sema::types::IntKind;
use laser_syntax::ast::BinOp;

pub fn checked(kind: IntKind, value: i128) -> RuntimeResult<Value> {
    let (lo, hi) = kind.range();
    if (lo..=hi).contains(&value) {
        Ok(Value::Int { kind, value })
    } else {
        Err(overflow(kind))
    }
}

fn overflow(kind: IntKind) -> Trap {
    Trap::new(
        "E_OVERFLOW",
        format!("result outside {} range", kind.name()),
    )
}

// @ref LLP 0001.002#6-numeric-semantics — checks are identical in every build mode
pub fn integer(op: BinOp, kind: IntKind, a: i128, b: i128) -> RuntimeResult<Value> {
    let raw = match op {
        BinOp::Add => a.checked_add(b),
        BinOp::Sub => a.checked_sub(b),
        BinOp::Mul => a.checked_mul(b),
        BinOp::Div | BinOp::Rem if b == 0 => {
            return Err(Trap::new(
                "E_DIVIDE_BY_ZERO",
                "division or remainder by zero",
            ));
        }
        BinOp::Div => a.checked_div(b),
        BinOp::Rem => a.checked_rem(b),
        BinOp::BitAnd => Some(a & b),
        BinOp::BitOr => Some(a | b),
        BinOp::BitXor => Some(a ^ b),
        BinOp::Shl | BinOp::Shr => {
            let bits = match kind {
                IntKind::I8 | IntKind::U8 => 8,
                IntKind::I16 | IntKind::U16 => 16,
                IntKind::I32 | IntKind::U32 => 32,
                IntKind::I64 | IntKind::U64 => 64,
                IntKind::I53 => 54,
                IntKind::Size => 53,
            };
            if b < 0 || b >= bits {
                return Err(overflow(kind));
            }
            if op == BinOp::Shl {
                a.checked_mul(1i128 << b)
            } else {
                Some(a >> b)
            }
        }
        _ => return Err(Trap::type_error("integer arithmetic operator")),
    };
    checked(kind, raw.ok_or_else(|| overflow(kind))?)
}

pub fn intrinsic(name: &str, args: &[Value]) -> RuntimeResult<Value> {
    let Some(Value::Int { kind, value: a }) = args.first() else {
        return Err(Trap::type_error("integer receiver"));
    };
    let (kind, a) = (*kind, *a);
    if name == "try_from" {
        let value = match args.get(1).unwrap_or(&args[0]) {
            Value::Float(n) if n.is_finite() => {
                // All supported integer ranges fit strictly inside i128, so this
                // conversion cannot saturate into an otherwise valid destination.
                n.trunc() as i128
            }
            Value::Float(_) => return Ok(Value::none()),
            value => value.as_int()?,
        };
        return Ok(checked(kind, value)
            .map(Value::some)
            .unwrap_or_else(|_| Value::none()));
    }
    // @ref LLP 0001.002#6-numeric-semantics — bit counts use the value's 64-bit two's-complement form, including i53
    if matches!(name, "popcount" | "ctz" | "clz") {
        let bits = a as u64;
        let value = match name {
            "popcount" => bits.count_ones(),
            "ctz" => bits.trailing_zeros(),
            _ => bits.leading_zeros(),
        };
        return Ok(Value::Int {
            kind: IntKind::U32,
            value: value as i128,
        });
    }
    let b = args.get(1).map(Value::as_int).transpose()?.unwrap_or(0);
    let (lo, hi) = kind.range();
    let op = name.rsplit('_').next().unwrap_or(name);
    let arithmetic = match op {
        "add" => a.checked_add(b),
        "sub" => a.checked_sub(b),
        "mul" => a.checked_mul(b),
        "div" => a.checked_div(b),
        _ => None,
    };
    if name.starts_with("checked_") {
        return Ok(arithmetic
            .and_then(|v| checked(kind, v).ok())
            .map(Value::some)
            .unwrap_or_else(Value::none));
    }
    if name.starts_with("saturating_") {
        return checked(
            kind,
            arithmetic
                .unwrap_or(if a.is_negative() ^ b.is_negative() {
                    i128::MIN
                } else {
                    i128::MAX
                })
                .clamp(lo, hi),
        );
    }
    if name.starts_with("wrapping_") {
        // i53's symmetric range has 2^54-1 members; wrap modulo that range.
        let width = hi - lo + 1;
        let value = match op {
            "add" => ((a - lo).rem_euclid(width) + b.rem_euclid(width)).rem_euclid(width) + lo,
            "sub" => ((a - lo).rem_euclid(width) - b.rem_euclid(width)).rem_euclid(width) + lo,
            "mul" => {
                let x = a.rem_euclid(width) as u128;
                let y = b.rem_euclid(width) as u128;
                (((x * y) % width as u128) as i128 - lo).rem_euclid(width) + lo
            }
            _ => return Err(Trap::unsupported(name)),
        };
        return checked(kind, value);
    }
    match name {
        "abs" => checked(kind, a.abs()),
        "min" => checked(kind, a.min(b)),
        "max" => checked(kind, a.max(b)),
        "to_string" => Ok(Value::string(a.to_string())),
        "div_floor" | "rem_euclid" if b == 0 => {
            Err(Trap::new("E_DIVIDE_BY_ZERO", "division by zero"))
        }
        "div_floor" => checked(kind, a / b - i128::from(a % b != 0 && (a < 0) != (b < 0))),
        "rem_euclid" => checked(kind, a.rem_euclid(b)),
        _ => Err(Trap::unsupported(format!("integer intrinsic {name}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_integer_bound_is_checked() {
        for kind in [
            IntKind::I8,
            IntKind::I16,
            IntKind::I32,
            IntKind::I64,
            IntKind::U8,
            IntKind::U16,
            IntKind::U32,
            IntKind::U64,
            IntKind::I53,
            IntKind::Size,
        ] {
            let (lo, hi) = kind.range();
            assert!(checked(kind, lo).is_ok());
            assert!(checked(kind, hi).is_ok());
            assert_eq!(
                integer(BinOp::Add, kind, hi, 1).unwrap_err().code,
                "E_OVERFLOW"
            );
            assert_eq!(
                integer(BinOp::Sub, kind, lo, 1).unwrap_err().code,
                "E_OVERFLOW"
            );
            assert_eq!(
                integer(BinOp::Div, kind, 1, 0).unwrap_err().code,
                "E_DIVIDE_BY_ZERO"
            );
            assert_eq!(
                integer(BinOp::Rem, kind, 1, 0).unwrap_err().code,
                "E_DIVIDE_BY_ZERO"
            );
            assert_eq!(
                integer(BinOp::Shl, kind, 1, -1).unwrap_err().code,
                "E_OVERFLOW"
            );
        }
        assert_eq!(IntKind::I53.range(), (-9007199254740991, 9007199254740991));
        assert_eq!(
            intrinsic(
                "wrapping_add",
                &[
                    Value::Int {
                        kind: IntKind::U8,
                        value: 255
                    },
                    Value::int(1)
                ]
            )
            .unwrap()
            .as_int()
            .unwrap(),
            0
        );
    }
}

