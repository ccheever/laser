import Validator.Lower.FragmentV1.Interface
import Validator.Lower.Placement

/-!
[inferred] Encoded execution and ghost composition, independent of B's compiler.
The path is a proof witness; every instruction still comes from actual memory.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compose actual encoded runs and their safety prefixes.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Word
open FragmentV1Machine

def exec (i : Arm64.Instr) (s : FragmentV1Machine.State) : FragmentV1Machine.State :=
  ⟨Arm64.exec i s.machine,
    fun addr => s.initialized addr || written i s.machine addr, s.entry⟩

def execute : List Arm64.Instr → FragmentV1Machine.State → FragmentV1Machine.State
  | [], s => s
  | i :: is, s => execute is (exec i s)

def Decodes : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [], _ => True
  | i :: is, s => Arm64.decode (s.machine.mem.readLE s.machine.pc 4) = some i ∧
    Decodes is (exec i s)

def Safe : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [], _ => True
  | i :: is, s => (∀ e ∈ Lower.accesses i s.machine, AccessAllowed s e) ∧ Safe is (exec i s)

def InCode (image : Artifact) : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [], _ => True
  | i :: is, s => CodePC image.words image.codeBitmap s.entry.input.imageBase s.machine.pc ∧
    InCode image is (exec i s)

@[simp] theorem exec_entry (i : Arm64.Instr) (s : FragmentV1Machine.State) :
    (exec i s).entry = s.entry := rfl

@[simp] theorem execute_entry (is : List Arm64.Instr) (s : FragmentV1Machine.State) :
    (execute is s).entry = s.entry := by
  induction is generalizing s with
  | nil => rfl
  | cons i is ih => exact ih (exec i s)

@[simp] theorem execute_machine (is : List Arm64.Instr) (s : FragmentV1Machine.State) :
    (execute is s).machine = Lower.execList is s.machine := by
  induction is generalizing s with
  | nil => rfl
  | cons i is ih => exact ih (exec i s)

theorem execute_append (xs ys : List Arm64.Instr) (s : FragmentV1Machine.State) :
    execute (xs ++ ys) s = execute ys (execute xs s) := by
  induction xs generalizing s with
  | nil => rfl
  | cons i xs ih => exact ih (exec i s)

theorem decodes_append (xs ys : List Arm64.Instr) (s : FragmentV1Machine.State) :
    Decodes (xs ++ ys) s ↔ Decodes xs s ∧ Decodes ys (execute xs s) := by
  induction xs generalizing s with
  | nil => simp [Decodes, execute]
  | cons i xs ih => simp [Decodes, execute, ih, and_assoc]

theorem safe_append (xs ys : List Arm64.Instr) (s : FragmentV1Machine.State) :
    Safe (xs ++ ys) s ↔ Safe xs s ∧ Safe ys (execute xs s) := by
  induction xs generalizing s with
  | nil => simp [Safe, execute]
  | cons i xs ih => simp [Safe, execute, ih, and_assoc]

theorem inCode_append (image : Artifact) (xs ys : List Arm64.Instr)
    (s : FragmentV1Machine.State) :
    InCode image (xs ++ ys) s ↔ InCode image xs s ∧ InCode image ys (execute xs s) := by
  induction xs generalizing s with
  | nil => simp [InCode, execute]
  | cons i xs ih => simp [InCode, execute, ih, and_assoc]

theorem step_eq (s : FragmentV1Machine.State) (i : Arm64.Instr)
    (h : Arm64.decode (s.machine.mem.readLE s.machine.pc 4) = some i) :
    step s = some (exec i s) := by
  simp [FragmentV1Machine.step, Arm64.step, h, exec]

theorem run_of_decodes (is : List Arm64.Instr) (s : FragmentV1Machine.State)
    (h : Decodes is s) : FragmentV1Machine.run is.length s = some (execute is s) := by
  induction is generalizing s with
  | nil => rfl
  | cons i is ih =>
    simpa [FragmentV1Machine.run, step_eq s i h.1, execute] using ih (exec i s) h.2

theorem run_add (m n : Nat) (s : FragmentV1Machine.State) :
    FragmentV1Machine.run (m+n) s =
      (FragmentV1Machine.run m s).bind (FragmentV1Machine.run n) := by
  induction m generalizing s with
  | zero => simp [FragmentV1Machine.run]
  | succ m ih =>
    simp only [Nat.succ_add, FragmentV1Machine.run]
    cases h : FragmentV1Machine.step s <;> simp [ih]

theorem run_trans {m n : Nat} {s t u : FragmentV1Machine.State}
    (h : FragmentV1Machine.run m s = some t)
    (g : FragmentV1Machine.run n t = some u) :
    FragmentV1Machine.run (m+n) s = some u := by rw [run_add, h]; exact g

theorem run_entry {n : Nat} {s t : FragmentV1Machine.State}
    (h : FragmentV1Machine.run n s = some t) : t.entry = s.entry := by
  induction n generalizing s with
  | zero => exact congrArg (·.entry) (Option.some.inj h).symm
  | succ n ih =>
    cases hd : Arm64.decode (s.machine.mem.readLE s.machine.pc 4) with
    | none => simp [FragmentV1Machine.run, FragmentV1Machine.step, Arm64.step, hd] at h
    | some i =>
      have ht : FragmentV1Machine.run n (exec i s) = some t := by
        simpa [FragmentV1Machine.run, step_eq s i hd] using h
      exact (ih ht).trans (exec_entry i s)

theorem execute_initialized (is : List Arm64.Instr) (s : FragmentV1Machine.State)
    (addr : Addr) (h : s.initialized addr = true) :
    (execute is s).initialized addr = true := by
  induction is generalizing s with
  | nil => exact h
  | cons i is ih => exact ih (exec i s) (by simp [exec, h])

theorem run_prefix {is : List Arm64.Instr} {s : FragmentV1Machine.State}
    (hd : Decodes is s) {k : Nat} (hk : k < is.length)
    {t : FragmentV1Machine.State} (ht : FragmentV1Machine.run k s = some t) :
    ∃ i tail, is[k]? = some i ∧
      Arm64.decode (t.machine.mem.readLE t.machine.pc 4) = some i ∧
      Decodes tail (exec i t) ∧
      (Safe is s → (∀ e ∈ Lower.accesses i t.machine, AccessAllowed t e)) := by
  induction is generalizing s k with
  | nil => simp at hk
  | cons i is ih =>
    cases k with
    | zero =>
      have he : s = t := Option.some.inj ht
      subst t
      exact ⟨i, is, rfl, hd.1, hd.2, fun h => h.1⟩
    | succ k =>
      have ht' : FragmentV1Machine.run k (exec i s) = some t := by
        simpa [FragmentV1Machine.run, step_eq s i hd.1] using ht
      obtain ⟨j, tail, hj, hdecode, htail, hsafe⟩ := ih hd.2 (by simpa using hk) ht'
      exact ⟨j, tail, hj, hdecode, htail, fun h => hsafe h.2⟩

theorem dataSafe (is : List Arm64.Instr) (s : FragmentV1Machine.State)
    (ha : s.entry.input = a) (hd : Decodes is s) (hs : Safe is s) :
    DataSafe a is.length s := by
  refine ⟨ha, ?_⟩
  intro k hk t ht i hi e he
  obtain ⟨j, tail, _, hj, _, safe⟩ := run_prefix hd hk ht
  have : j = i := Option.some.inj (hj.symm.trans hi)
  subst i
  exact safe hs e he

theorem fetchedPCsValid (image : Artifact) (is : List Arm64.Instr)
    (s : FragmentV1Machine.State) (hd : Decodes is s) (hc : InCode image is s) :
    FetchedPCsValid image.words image.codeBitmap is.length s := by
  intro k hk t ht
  induction is generalizing s k with
  | nil => simp at hk
  | cons i is ih =>
    cases k with
    | zero =>
      have he : s.machine = t := Option.some.inj ht
      simpa [← he] using hc.1
    | succ k =>
      have ht' : Arm64.run k (exec i s).machine = some t := by
        simpa [Arm64.run, Arm64.step, hd.1, exec] using ht
      exact ih (exec i s) hd.2 hc.2 k (by simpa using hk) ht'

theorem spConstant (is : List Arm64.Instr) (s : FragmentV1Machine.State)
    (hd : Decodes is s) (hr : ∀ i ∈ is, ReservedInstruction i) :
    SPConstant is.length s := by
  intro k hk t ht
  induction is generalizing s k with
  | nil =>
    have : k = 0 := by simpa using hk
    subst k
    exact congrArg Arm64.State.sp (Option.some.inj ht).symm
  | cons i is ih =>
    cases k with
    | zero => exact congrArg Arm64.State.sp (Option.some.inj ht).symm
    | succ k =>
      have ht' : Arm64.run k (exec i s).machine = some t := by
        simpa [Arm64.run, Arm64.step, hd.1, exec] using ht
      exact (ih (exec i s) hd.2 (fun j hj => hr j (by simp [hj])) k (by simpa using hk) ht').trans
        (hr i (by simp) s.machine).1

/-- The completed-run ABI monitors reserved registers at every prefix. -/
theorem reservedConstant (is : List Arm64.Instr) (s : FragmentV1Machine.State)
    (hd : Decodes is s) (hr : ∀ i ∈ is, ReservedInstruction i) :
    ReservedConstant is.length s := by
  intro k hk t ht
  induction is generalizing s k with
  | nil =>
    have : k = 0 := by simpa using hk
    subst k
    have he := (Option.some.inj ht).symm
    exact ⟨congrArg (fun s => s.x 18) he, congrArg (fun s => s.x 29) he,
      fun r _ _ => congrArg (fun s => s.v r) he⟩
  | cons i is ih =>
    cases k with
    | zero =>
      have he := (Option.some.inj ht).symm
      exact ⟨congrArg (fun s => s.x 18) he, congrArg (fun s => s.x 29) he,
        fun r _ _ => congrArg (fun s => s.v r) he⟩
    | succ k =>
      have ht' : Arm64.run k (exec i s).machine = some t := by
        simpa [Arm64.run, Arm64.step, hd.1, exec] using ht
      have tail := ih (exec i s) hd.2 (fun j hj => hr j (by simp [hj])) k (by simpa using hk) ht'
      have first := hr i (by simp) s.machine
      exact ⟨tail.1.trans first.2.2.1, tail.2.1.trans first.2.2.2.1,
        fun r hl hu => (tail.2.2 r hl hu).trans (first.2.2.2.2 r hl hu)⟩

set_option maxRecDepth 2048 in
/-- Placement plus the image's decoder theorem supplies an actual next step. -/
theorem placed_step (image : Image) (p : Program) (a : EntryInput)
    (s : FragmentV1Machine.State) (hp : ImagePlacement p image)
    (hm : FragmentV1Machine.Placed image.words a.imageBase s.machine.mem)
    (j : Nat) (hj : j < image.intentions.length)
    (hpc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4*j)) :
    step s = some (exec image.intentions[j] s) := by
  apply step_eq
  have hw : j < image.words.length := by have := hp.2.2.1; have := hp.2.1; omega
  rw [hpc, hm j hw]
  simpa [List.getElem!_eq_getElem?_getD, List.getElem?_eq_getElem hw] using
    hp.2.2.2.2.2.2.1 j hj

#print axioms run_of_decodes
#print axioms dataSafe
#print axioms fetchedPCsValid
#print axioms spConstant
end Word
end Validator.Lower.FragmentV1
