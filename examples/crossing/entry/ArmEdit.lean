-- @ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
import Frame
import Nested
import Effects
open Laser.Portable

namespace ArmBlock.Edit

-- Ordered little-endian u32 projection of an ordinary-memory STP.
-- No concurrency, atomicity, alignment faults or device memory here.
def pair (p : Nat) (v u : Vec) : Writes :=
  [(p,W v.a),(p+4,W v.b),(p+8,W v.c),(p+12,W v.d),
   (p+16,W u.a),(p+20,W u.b),(p+24,W u.c),(p+28,W u.d)]

-- @ref LLP 0049.019.005#reuse-facts-through-memory-edits
-- The decoder only admits ordinary W registers for this form.
def pairW (p x y : Nat) : Writes := [(p,W x),(p+4,W y)]

def replay (e : Env) (w : Writes) := {e with read := applyWrites e.read w}

-- No plain step can silently consume a paired store. The final return
-- slot is separate from edits. Once written it excludes further accesses.
inductive Runs (ws : Words) : Env → Nat → State → Writes → Nat → State → Prop where
  | same : Runs ws e pc s [] pc s
  | plain : fetch ws pc = some op → next e pc s op = some (to,t) →
      Runs ws e to t w last u → Runs ws e pc s w last u
  | store {e pc s d b a off p w last u} :
      fetch ws pc = some (.pairStore d b a off) →
      s.result = none → off.get s (s.r a) = p → p%4 = 0 → p+32 ≤ 18446744073709551616 →
      Runs ws (replay e (pair p (s.v d) (s.v b))) (pc+1) s w last u →
      Runs ws e pc s (pair p (s.v d) (s.v b) ++ w) last u
  | storeW {e pc s d b a off p w last u} :
      fetch ws pc = some (.pairStoreW d b a off) →
      s.result = none → off.get s (s.r a) = p → p%4 = 0 → p+8 ≤ 18446744073709551616 →
      Runs ws (replay e (pairW p (s.r d) (s.r b))) (pc+1) s w last u →
      Runs ws e pc s (pairW p (s.r d) (s.r b) ++ w) last u
  -- @ref LLP 0050.001.008#one-contract-across-store-schedules
  -- A plain W store publishes only at e.output. Otherwise it must
  -- appear in the edit log. SlotFor checks *all* result bytes.
  | storeAt {e pc s d a off p w last u} :
      fetch ws pc = some (.act (.store d a off)) →
      s.result = none → off.get s (s.r a) = p → p ≠ e.output →
      p%4 = 0 → p+4 ≤ 18446744073709551616 →
      Runs ws (replay e [(p,s.low d)]) (pc+1) s w last u →
      Runs ws e pc s ((p,s.low d)::w) last u
  | storePost {e pc s d a off w last u} :
      fetch ws pc = some (.storePost d a off) →
      s.result = none → s.r a%4 = 0 → s.r a+4 ≤ 18446744073709551616 →
      Runs ws (replay e [(s.r a,s.low d)]) (pc+1) (s.set a (off.get s (s.r a))) w last u →
      Runs ws e pc s ((s.r a,s.low d)::w) last u

theorem pureRun {ws e pc s k t} (r : ArmBlock.Runs ws e pc s k t) :
    Runs ws e pc s [] k t := by
  induction r with
  | same => exact .same
  | step f h _ ih => exact .plain f h ih

-- @ref LLP 0049.017.010.004#replacing-a-called-procedure
theorem Runs.readOnly {ws e pc s w k t} (r : Runs ws e pc s w k t) (empty : w = []) :
    ArmBlock.Runs ws e pc s k t := by
  induction r with
  | same => exact .same
  | plain f h _ ih => exact .step f h (ih empty)
  | store | storeW | storeAt | storePost => contradiction

theorem preserved {f : Frame} {ws e pc s w last u} (check : f.check ws = true)
    (run : Runs ws e pc s w last u) : f.kept s u := by
  induction run with
  | same => exact ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩
  | plain f n _ ih => exact (Frame.step check f n).chain ih
  | store _ _ _ _ _ _ ih | storeW _ _ _ _ _ _ ih => exact ih
  | storeAt _ _ _ _ _ _ _ ih => exact ih
  | storePost h _ _ _ _ ih =>
    have ok := Frame.permission check h
    exact (scalarSet ok _).chain ih

theorem replay_append (e : Env) (w x : Writes) :
    replay e (w++x) = replay (replay e w) x := by
  induction w generalizing e with
  | nil => rfl
  | cons h t ih =>
    rcases h with ⟨p,v⟩
    exact ih (replay e [(p,v)])

theorem Runs.thenRun {ws e pc s w to t x last u}
    (a : Runs ws e pc s w to t) (b : Runs ws (replay e w) to t x last u) :
    Runs ws e pc s (w++x) last u := by
  induction a with
  | same => exact b
  | plain f n _ ih => exact .plain f n (ih b)
  | store h r g a l _ ih =>
    rw [List.append_assoc]
    rw [replay_append] at b
    exact .store h r g a l (ih b)
  | storeW h r g a l _ ih =>
    rw [List.append_assoc]
    rw [replay_append] at b
    exact .storeW h r g a l (ih b)
  | storeAt h r g ne a l _ ih =>
    rw [List.cons_append]
    exact .storeAt h r g ne a l (ih b)
  | storePost h r a l _ ih =>
    rw [List.cons_append]
    exact .storePost h r a l (ih b)

theorem replay_result (m : Memory) (w : Writes) (x : Nat) :
    (prependWrites w (.value x)).replay m = applyWrites m w := by
  induction w generalizing m with
  | nil => rfl
  | cons h t ih =>
    rcases h with ⟨p,v⟩
    exact ih (update m p v)

theorem footprint (m : Memory) (p x n q : Nat) (aligned : p%4 = 0) :
    applyWrites m (cells p x n) q =
      if p ≤ q ∧ q < p+4*n ∧ q%4 = 0 then some x else m q := by
  induction n generalizing m p with
  | zero => simp [cells,applyWrites]; omega
  | succ n ih =>
    rw [cells,applyWrites,ih _ _ (by omega),update]
    repeat' first | rfl | omega | split

end ArmBlock.Edit

namespace ArmBlock.Edit
open Laser.Dispatch

-- A word slot must not overlap any edited cell, including stores whose
-- value equals the original contents. Frame equality alone cannot show it.
def SlotFor (bytes : Nat) (e : Env) (w : Writes) : Prop :=
  e.output%bytes = 0 ∧ e.output+bytes ≤ 18446744073709551616 ∧
  ∀ p v, (p,v) ∈ w → p+4 ≤ e.output ∨ e.output+bytes ≤ p

abbrev Slot := SlotFor 4

theorem within {p v q x n} (h : (q,x) ∈ cells p v n) :
    p ≤ q ∧ q+4 ≤ p+4*n := by
  induction n generalizing p with
  | zero => contradiction
  | succ n ih =>
    rw [cells,List.mem_cons] at h
    rcases h with eq | more
    · cases eq; omega
    · have := ih more
      omega

-- The ABI writes its result after the edit. Only a successful return
-- justifies exposing this memory to the caller.
def finalMemory (e : Env) (w : Writes) (t : State) : Option Memory :=
  t.result.map fun x => update (replay e w).read e.output x

section BoundImage
-- A checked edit exposes both the full trace and the resulting memory.
-- output is an ABI slot, outside the K edit. A caller must supply its
-- actual loan and layout and prove that the trace stays inside the loan.
-- @ref LLP 0049.017.010.003#moving-machine-control-flow
-- Keep the portable definition. Existing callers require the original
-- declared frame. A different scratch contract must be passed explicitly.
def Agrees (e : Env) (s : State) (pc budget : Nat) (w : Writes) (x : Nat)
    (image : Words := words) (allowed : Frame := ⟨gpr.contains,simd.contains,nzcv⟩) :=
  Slot e w ∧ primary.wideResult = false ∧ s.result = none ∧ s.r (output params) = e.output ∧
  (∀ extra, run e.read (budget+extra) (initial s.r params 0) program =
      prependWrites w (.value x)) ∧
  Returns e.read (initial s.r params 0) program x (replay e w).read ∧
  ∃ t, Runs image e 0 s w pc t ∧ fetch image pc = some .ret ∧ t.r 0 = 0 ∧
    t.result = some x ∧ finalMemory e w t = some (update (replay e w).read e.output x) ∧
    Frame.kept allowed s t

theorem connect {e s pc budget w x}
    (safe : Slot e w) (narrow : primary.wideResult = false) (empty : s.result = none)
    (slot : s.r (output params) = e.output)
    (frame : Frame.check ⟨gpr.contains,simd.contains,nzcv⟩ words = true)
    (ret : fetch words pc = some .ret)
    (source : ∀ extra, run e.read (budget+extra) (initial s.r params 0) program =
      prependWrites w (.value x))
    (machine : ∃ t, Runs words e 0 s w pc t ∧ t.r 0 = 0 ∧ t.result = some x) :
    Agrees e s pc budget w x := by
  obtain ⟨t,r,a,b⟩ := machine
  refine ⟨safe,narrow,empty,slot,source,?_,t,r,ret,a,b,?_,preserved frame r⟩
  case refine_2 => rw [finalMemory,b]; rfl
  have answer : (prependWrites w (.value x)).answer = some x := by
    suffices ∀ log, (prependWrites log (.value x)).answer = some x from this w
    intro log
    induction log with
    | nil => rfl
    | cons hd tl ih => cases hd; exact ih
  have runAnswer := source 0
  have proof := returns_of_run (congrArg Outcome.answer runAnswer |>.trans answer)
  rw [runAnswer,replay_result] at proof
  exact proof
end BoundImage

end ArmBlock.Edit
