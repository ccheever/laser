-- @ref LLP 0049.019.007#revised-experiment
import Delivery
namespace ArmBlock.Link
open Laser.Portable

-- Private storage is a disjoint bank. Its record occupies bytes
-- 0..15. Only explicitly initialized W spills can be read after it.
-- Dropping the bank releases its contents without promising erasure.
structure Saved where
  size : Nat
  fp : Nat
  lr : Nat
  words : Memory

structure Cpu where
  regs : State
  mem : Memory
  sp : Nat
  saved : Option Saved

def Cpu.set (s : Cpu) (d x : Nat) := {s with regs := s.regs.set d x}

-- bottom is the start of the available private allocation. The
-- caller must separately establish that data and text exclude it.
def localStep (bottom : Nat) (s : Cpu) : CallOp → Option Cpu
  | .push n => do
    guard (s.saved.isNone && bottom+n ≤ s.sp && s.sp%16 == 0)
    return {s with sp := s.sp-n, saved := some ⟨n,s.regs.r 29,s.regs.r 30,fun _ => none⟩}
  | .frame => some (s.set 29 s.sp)
  | .pop n => do
    let f ← s.saved
    guard (n == f.size)
    return {(s.set 29 f.fp).set 30 f.lr with sp := s.sp+n, saved := none}
  | .spill readBack d a n => do
    let f ← s.saved
    guard (16 ≤ n && n+8 ≤ f.size)
    if readBack then
      return (s.set d (← f.words n)).set a (← f.words (n+4))
    let dst := update (update f.words n (W (s.regs.r d))) (n+4) (W (s.regs.r a))
    return {s with saved := some {f with words := dst}}
  | .move d a => some (s.set d (X (s.regs.r a)))
  | .shift d a n => some (s.set d (X (s.regs.r a) / 2^n))
  | .offset d a n => some (s.set d (X (s.regs.r a+n)))
  | .load d a n => do
    let p := X (s.regs.r a+n)
    guard (p%4 == 0)
    return s.set d (W (← s.mem p))
  | .branch .. => none

def segment (bottom : Nat) (s : Cpu) : List CallOp → Option Cpu
  | [] => some s
  | a::tail => (localStep bottom s a).bind fun t => segment bottom t tail

-- Data authority is in whole aligned u32 cells. Each leaf reads
-- through a restriction of the current memory. Its writes and public
-- result must also be authorized. The marker is per invocation only.
abbrev Area := Nat → Prop

def Access (area : Area) (e : Env) (s : Cpu) :=
  s.regs.result = none ∧ ∀ p x, e.read p = some x → area p ∧ s.mem p = some x

def Cpu.back (s : Cpu) (u : State) (mem : Memory) :=
  {s with regs := {u with result := none}, mem}

-- Only the ordered edits before result publication are in each
-- entry. Publication and private frame traffic are separate effects.
-- @ref LLP 0049.017.011#checking-the-consumer-once
inductive Leaf (area : Area) (a : LinkedEntry) : Cpu → Cpu → Writes → Prop where
  | wide {s e w x pc t d b off k u} :
    e.origin = a.origin → Access area e s →
    (∀ p v, (p,v) ∈ w → area p) → area e.output → area (e.output+4) →
    -- @ref LLP 0050.001.008#one-contract-across-store-schedules
    Edit.SlotFor 8 e w → Edit.Runs a.words e 0 s.regs w pc t → t.result = none →
    fetch a.words pc = some (.output64 d b off) →
    off.get t (t.r b) = e.output → X (t.r d) = x →
    Edit.Runs a.words (Wide.publish (Edit.replay e w) x) (pc+1)
      {t with result := some x} [] k u →
    fetch a.words k = some .ret → u.result = some x →
    Leaf area a s (s.back u (applyWrites (applyWrites s.mem w) (Edit.pairW e.output x (x/4294967296)))) w
  | narrow {s e x k u} :
    e.origin = a.origin → Access area e s → area e.output →
    Runs a.words e 0 s.regs k u → fetch a.words k = some .ret → u.result = some x →
    Leaf area a s (s.back u (update s.mem e.output x)) []

-- The application proof establishes the state before and after each
-- real call. A return is through the final register, never a guessed PC.
inductive Goes (bottom : Nat) (area : Area) (entries : List LinkedEntry) :
    Nat → List CallOp → Cpu → Nat → Cpu → List Writes → Prop where
  | localOps {pc ops s t rest last u log} :
    segment bottom s ops = some t →
    Goes bottom area entries (pc+4*ops.length) rest t last u log →
    Goes bottom area entries pc (ops++rest) s last u log
  | invoke {pc s t rest last u w log} {a : LinkedEntry} :
    a ∈ entries → s.sp%16 = 0 →
    Leaf area a (s.set 30 (pc+4)) t w → t.regs.r 30 = pc+4 → t.regs.r 0 = 0 →
    Goes bottom area entries (pc+4) rest t last u log →
    Goes bottom area entries pc (.branch true a.symbol::rest) s last u (w::log)
  | tail {pc s t w} {a : LinkedEntry} :
    a ∈ entries → s.sp%16 = 0 → Leaf area a s t w →
    Goes bottom area entries pc [.branch false a.symbol] s (t.regs.r 30) t [w]

def apart (p n q k : Nat) := p+n ≤ q ∨ q+k ≤ p
def Separated (c : Caller) (entries : List LinkedEntry) (bottom top : Nat) (area : Area) :=
  bottom ≤ top ∧ top < 18446744073709551616 ∧
  apart bottom (top-bottom) c.origin c.bytes ∧
  (∀ a ∈ entries, apart bottom (top-bottom) a.origin a.bytes) ∧
  ∀ p, area p → p%4 = 0 ∧ p+4 ≤ 18446744073709551616 ∧
    apart p 4 bottom (top-bottom) ∧ apart p 4 c.origin c.bytes ∧
    ∀ a ∈ entries, apart p 4 a.origin a.bytes

-- Preserve x18 through x28 and all of v8 through v15. Check FP
-- and LR separately at the outer return. Their temporary use is local.
def scratch : Frame :=
  ⟨fun j => j < 18 || j == 29 || j == 30,fun j => j < 8 || 16 ≤ j,true⟩

def permitted (a : LinkedEntry) := a.gpr.all scratch.scalar && a.simd.all scratch.vector

theorem stable {a : LinkedEntry} {s t : State} (ok : permitted a = true) (h : a.frame.kept s t) :
    scratch.kept s t := by
  obtain ⟨g,v⟩ := (Bool.and_eq_true _ _).mp ok
  refine ⟨fun j b => h.1 j ?_,fun j b => h.2.1 j ?_,fun bad => by contradiction⟩
  · have ban (mem : j ∈ a.gpr) := List.all_eq_true.mp g j mem
    simp [LinkedEntry.frame,show j ∉ a.gpr by intro mem; simp [b] at ban; exact ban mem]
  · have ban (mem : j ∈ a.simd) := List.all_eq_true.mp v j mem
    simp [LinkedEntry.frame,show j ∉ a.simd by intro mem; simp [b] at ban; exact ban mem]

def ReturnLink (s : State) := s.r 30 % 4 = 0 ∧ s.r 30 < 18446744073709551616

def Recorded (c : Caller) (entries : List LinkedEntry) (bottom : Nat) (area : Area)
    (s t : Cpu) (log : List Writes) :=
  c.checked entries = true ∧ Separated c entries bottom s.sp area ∧
  (∀ p x, s.mem p = some x → area p) ∧ s.saved = none ∧
  Goes bottom area entries c.origin c.ops s (s.regs.r 30) t log ∧
  t.sp = s.sp ∧ t.saved = none ∧ t.regs.r 29 = s.regs.r 29 ∧
  t.regs.r 30 = s.regs.r 30 ∧ t.regs.r 0 = 0 ∧ ReturnLink s.regs ∧ scratch.kept s.regs t.regs

def Run (c : Caller) (entries : List LinkedEntry) (bottom : Nat) (area : Area)
    (s t : Cpu) := ∃ log, Recorded c entries bottom area s t log
end ArmBlock.Link
