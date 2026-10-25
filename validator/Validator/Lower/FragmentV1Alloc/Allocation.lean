import Validator.Lower.FragmentV1.Interface

/-!
[inferred] The planner is untrusted. The executable decision procedure checks
exactly the allocation predicate frozen by lane A, independently of planning.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked static homes and nonsharing allocation.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

private def optionAll {α : Type} (value : Option α) (P : α → Prop) : Prop :=
  match value with | none => True | some a => P a

private instance {α : Type} (value : Option α) (P : α → Prop) [DecidablePred P] :
    Decidable (optionAll value P) :=
  match value with
  | none => isTrue trivial
  | some a => inferInstanceAs (Decidable (P a))

private theorem option_forall_iff {α : Type} (value : Option α) (P : α → Prop) :
    (∀ a, value = some a → P a) ↔ optionAll value P := by
  unfold optionAll
  cases value <;> simp

private def paramCoverage (frame : FunctionFrame) : Param → Prop
  | .inout names => ∀ name ∈ names,
    ∃ home ∈ frame.homes, home.name = name ∧ home.indirect = true ∧ home.register = none
  | _ => True

private instance (frame : FunctionFrame) (param : Param) : Decidable (paramCoverage frame param) :=
  match param with
  | .value _ | .buffer _ => isTrue trivial
  | .inout names => inferInstanceAs (Decidable (∀ name ∈ names,
      ∃ home ∈ frame.homes, home.name = name ∧ home.indirect = true ∧ home.register = none))

private theorem inout_coverage_iff (fn : Function) (frame : FunctionFrame) :
    (∀ names, Param.inout names ∈ fn.params → ∀ name ∈ names,
      ∃ home ∈ frame.homes, home.name = name ∧ home.indirect = true ∧ home.register = none) ↔
    (∀ param ∈ fn.params, paramCoverage frame param) := by
  constructor
  · intro h param hp
    cases param with
    | inout names => exact h names hp
    | _ => trivial
  · intro h names hp
    exact h (.inout names) hp

def FrameCheck (p : Program) (frame : FunctionFrame) : Prop :=
  frame.offset ≥ 80 ∧ frame.offset % 16 = 0 ∧
    frame.bytes % 16 = 0 ∧ frame.offset + frame.bytes ≤ p.entry.frameBytes ∧
    frame.temporaries.length = 64 ∧
    (∀ offset ∈ frame.slots, offset % 8 = 0 ∧ offset + 8 ≤ frame.bytes) ∧
    frame.slots.Pairwise (fun a b => a+8 ≤ b ∨ b+8 ≤ a) ∧
    (∀ fn ∈ p.functions, fn.name = frame.function →
      frame.homes.map (·.name) = fn.locals.map (·.name) ∧
      frame.descriptors.map (·.name) = fn.params.filterMap (fun param => match param with
        | .buffer spec => some spec.name | _ => none) ∧
      (∀ home ∈ frame.homes, home.indirect = inoutFormal fn home.name ∧
        (∃ decl ∈ fn.locals, home.name = decl.name ∧ home.ty = decl.ty) ∧
        (home.name ∈ addressTaken fn.body → home.register = none)) ∧
      frame.results.length = fn.results.length ∧
      (∀ param ∈ fn.params, paramCoverage frame param)) ∧
    (∀ home ∈ frame.homes, optionAll home.register fun r =>
      (9 ≤ r.val ∧ r.val ≤ 15 ∨ 19 ≤ r.val ∧ r.val ≤ 28) ∧ home.indirect = false) ∧
    frame.homes.Pairwise (fun a b => optionAll a.register fun r => b.register ≠ some r)

/-- A finite presentation avoids equality transports in executable deciders.
The correspondence proof is used only inside `isTrue`/`isFalse` proof fields. -/
def AllocationCheck (p : Program) (candidate : AllocationCandidate) : Prop :=
  candidate.frames.map (·.function) = p.functions.map (·.name) ∧
  candidate.hostSaveOffsets = (List.range 10).map (8*·) ∧
  (∀ frame ∈ candidate.frames, FrameCheck p frame) ∧
  candidate.frames.Pairwise (fun a b => a.offset+a.bytes ≤ b.offset ∨ b.offset+b.bytes ≤ a.offset)

set_option synthInstance.maxSize 4096 in
instance (p : Program) (frame : FunctionFrame) : Decidable (FrameCheck p frame) := by
  unfold FrameCheck
  infer_instance

set_option synthInstance.maxSize 4096 in
instance (p : Program) (candidate : AllocationCandidate) : Decidable (AllocationCheck p candidate) := by
  unfold AllocationCheck FrameCheck
  infer_instance

theorem allocationCheck_iff (p : Program) (candidate : AllocationCandidate) :
    AllocationCheck p candidate ↔ AllocationValid p candidate := by
  unfold AllocationCheck FrameCheck AllocationValid
  simp only [inout_coverage_iff, option_forall_iff]
  rfl

instance allocationValidDecidable (p : Program) (candidate : AllocationCandidate) :
    Decidable (AllocationValid p candidate) :=
  decidable_of_iff (AllocationCheck p candidate) (allocationCheck_iff p candidate)

def check (p : Program) (candidate : AllocationCandidate) : Except CompileError Unit :=
  if AllocationValid p candidate then .ok ()
  else .error (.allocation "invalid frame, home, descriptor or register assignment")

theorem check_sound (p : Program) (candidate : AllocationCandidate)
    (h : check p candidate = .ok ()) : AllocationValid p candidate := by
  unfold check at h
  split at h
  · assumption
  · contradiction

def align16 (n : Nat) : Nat := (n + 15) / 16 * 16

def registers : List (Fin 31) :=
  [9, 10, 11, 12, 13, 14, 15, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28]

/-- A root forced home also forces every scalarized field of that root home. -/
def forcedHomes (fn : Function) : List Name :=
  let taken := addressTaken fn.body
  let roots := fn.locals.filterMap fun decl =>
    if taken.contains decl.name || inoutFormal fn decl.name then some decl.root else none
  fn.locals.filterMap fun decl =>
    if taken.contains decl.name || inoutFormal fn decl.name || roots.contains decl.root
    then some decl.name else none

def planFrame (fn : Function) (offset : Nat) : FunctionFrame := Id.run do
  let forced := forcedHomes fn
  let eligible := fn.locals.filter fun decl => !forced.contains decl.name
  let preferred := eligible.filter (fun decl => !decl.name.startsWith "$") ++
    eligible.filter (fun decl => decl.name.startsWith "$")
  let assigned := (preferred.map (·.name)).zip registers
  let homes := fn.locals.zipIdx |>.map fun (decl, i) =>
    Home.mk decl.name decl.ty (8*i) (inoutFormal fn decl.name)
      ((assigned.find? (·.1 == decl.name)).map (·.2))
  let bufferNames := fn.params.filterMap fun param => match param with
    | .buffer spec => some spec.name | _ => none
  let descriptors := bufferNames.zipIdx |>.map fun (name, i) =>
    DescriptorHome.mk name (8*homes.length + 16*i) (8*homes.length + 16*i + 8)
  let afterDescriptors := 8*homes.length + 16*descriptors.length
  let results := (List.range fn.results.length).map (afterDescriptors + 8*·)
  let afterResults := afterDescriptors + 8*results.length
  let temporaries := (List.range 64).map (afterResults + 8*·)
  let savedLink := afterResults + 512
  return ⟨fn.name, offset, align16 (savedLink+8), homes, descriptors, results, temporaries, savedLink⟩

def planFrames (offset : Nat) : List Function → List FunctionFrame
  | [] => []
  | fn :: rest =>
    let frame := planFrame fn offset
    frame :: planFrames (offset + frame.bytes) rest

def plan (p : Program) : AllocationCandidate :=
  ⟨planFrames 80 p.functions, (List.range 10).map (8*·)⟩

def frameBytes (candidate : AllocationCandidate) : Nat :=
  candidate.frames.foldl (fun n f => max n (f.offset + f.bytes)) 80

deriving instance DecidableEq for Home
deriving instance DecidableEq for DescriptorHome
deriving instance DecidableEq for FunctionFrame
deriving instance DecidableEq for AllocationCandidate

#print axioms check_sound
end Validator.Lower.FragmentV1Alloc
