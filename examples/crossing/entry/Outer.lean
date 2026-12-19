-- @ref LLP 0049.017.011#following-the-outer-call
import Calls
namespace Outer
open ArmBlock ArmBlock.Link Laser.Portable

structure Body where
  symbol : List Nat
  origin : Nat
  offset : Nat
  words : List Nat

-- The frame record is followed by a shared window for nested results,
-- then aligned private X spills. Only the window is lent to a child.
inductive Insn where
  | core (op : Op)
  | frame (op : CallOp)
  | address (d n : Nat)
  | spill (load : Bool) (d n : Nat)
  | read (d n : Nat)
  | call (origin : Nat)
  deriving DecidableEq

def decodeAt (origin pc w : Nat) : Option Insn := do
  guard (w < 4294967296)
  let d := w%32
  let imm := w/1024%4096
  if w/67108864 == 37 then
    let delta := w%67108864
    let here := origin+4*pc
    if delta < 33554432 then return .call (here+4*delta)
    guard (4*(67108864-delta) ≤ here)
    return .call (here-4*(67108864-delta))
  let frame := fun op => CallOp.check [] 0 w false op
  let push := CallOp.push (8*(128-w/32768%128))
  let pop := CallOp.pop (8*(w/32768%128))
  if frame push then return .frame push
  if frame pop then return .frame pop
  if frame .frame then return .frame .frame
  if d < 18 && w/32%32 == 31 then
    if w/4194304 == 0x91000000/4194304 then return .address d imm
    if w/4194304 == 0xf9000000/4194304 then return .spill false d (8*imm)
    if w/4194304 == 0xf9400000/4194304 then return .spill true d (8*imm)
    if w/4194304 == 0xb9400000/4194304 then return .read d (4*imm)
  return .core (← ArmBlock.decode pc w)

def Body.decoded (b : Body) : Option (List Insn) :=
  b.words.zipIdx.mapM fun (w,i) => decodeAt b.origin i w

inductive Stop where
  | invoke (target resume : Nat) (s : Cpu)
  | back (s : Cpu)

structure Bounds where
  origin : Nat
  bottom : Nat
  spills : Nat
  output : Nat

-- Each segment ends at a real BL or RET. A BL sets the architectural
-- link. The subproof must establish return through this register.
def one (b : Bounds) (pc : Nat) (s : Cpu) (i : Insn) :
    Option (Sum Stop (Nat × Cpu)) := do
  match i with
  | .call target =>
    return .inl (.invoke target (pc+1) (s.set 30 (b.origin + 4*(pc+1))))
  | .frame op => return .inr (pc+1,← localStep b.bottom s op)
  | .address d n => return .inr (pc+1,s.set d (X (s.sp+n)))
  | .spill load d n =>
    let f ← s.saved
    guard (16 ≤ b.spills && b.spills ≤ n && n+8 ≤ f.size)
    if load then return .inr (pc+1,s.set d (← f.words n))
    let f' := {f with words := update f.words n (X (s.regs.r d))}
    return .inr (pc+1,{s with saved := some f'})
  | .read d n =>
    let f ← s.saved
    guard (16 ≤ n && n+4 ≤ b.spills && b.spills ≤ f.size)
    return .inr (pc+1,s.set d (W (← s.mem (s.sp+n))))
  | .core .ret => return .inl (.back s)
  | .core (.output64 d a off) =>
    guard (s.regs.result.isNone && off.get s.regs (s.regs.r a) == b.output)
    let x := X (s.regs.r d)
    let mem := (Wide.publish ⟨b.origin,s.mem,b.output⟩ x).read
    return .inr (pc+1,{s with regs := {s.regs with result := some x}, mem})
  -- The leaf interpreter records a narrow result without publishing it.
  -- An outer segment must account for every actual store.
  | .core (.act (.store ..)) => none
  | .core op =>
    let (k,t) ← ArmBlock.next ⟨b.origin,s.mem,b.output⟩ pc s.regs op
    return .inr (k,{s with regs := t})

def drive (b : Bounds) (code : List Insn) : Nat → Nat → Cpu → Option Stop
  | 0, _, _ => none
  | k+1, pc, s => do
    match ← one b pc s (← code[pc]?) with
    | .inl out => some out
    | .inr (j,t) => drive b code k j t

-- A nested call has its own private bank below the suspended caller.
-- It sees the actual arguments and memory, including the return window.
-- Resume with its returned registers and memory. Only the private frame
-- of the parent stays in abeyance.
structure Invocation where
  caller : Caller
  entries : List LinkedEntry
  bottom : Nat
  edits : List Writes

inductive Runs (b : Bounds) (code : List Insn) (area : Area) :
    Nat → Cpu → Cpu → List Invocation → Prop where
  | ret {pc s t k} : drive b code k pc s = some (.back t) → Runs b code area pc s t []
  | call {pc s v i k log bottom entries u t history} {c : Caller} :
    drive b code k pc s = some (.invoke c.origin i v) →
    Recorded c entries bottom area {v with saved := none} u log →
    u.regs.r 30 = b.origin+4*i →
    Runs b code area i {u with saved := v.saved} t history →
    Runs b code area pc s t (⟨c,entries,bottom,log⟩::history)

end Outer
