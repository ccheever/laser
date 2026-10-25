import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Slices

/-!
[observed] Adapted from `Simulation/Expressions/Results.lean`; S3 remains unchanged.
[inferred] Local result packaging retains the complete shared expression
postcondition. Read-only blocks also protect all earlier result/argument slots.
-- @ref LLP 0002.003#34-producers — preserve the expression evaluation footprint.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Encode (Item Label)
set_option Elab.async false
open Showcase.FragmentV1 Recipe

/-- Exactly the conclusion of ExpressionCorrect at one evaluation site. -/
def Result (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Certificate.Context) (depth finish : Nat)
    (value : Value) : Prop :=
  ∃ t, Word.Segment image s t ∧
    t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
    t.machine.x 0 = valueBits value ∧ DataRel p image a ir t ∧
    EvaluationFrame a ctx depth s t ∧
    ∀ k, k < depth → k < ctx.frame.temporaries.length →
      let addr := a.frames + BitVec.ofNat 64 (ctx.frame.offset + ctx.frame.temporaries[k]!)
      t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 ∧
      ∀ j, j < 8 → t.initialized (addr + BitVec.ofNat 64 j) = s.initialized (addr + BitVec.ofNat 64 j)

theorem result_readOnly (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Certificate.Context) (depth finish : Nat)
    (value : Value) (code : List Arm64.Instr) (ha : AllocationValid p image.allocation)
    (h : DataRel p image a ir s) (hl : Word.Located image code s) (hs : Word.Safe code s)
    (hpc : (Word.execute code s).machine.pc = a.imageBase + BitVec.ofNat 64 finish)
    (hvalue : (Word.execute code s).machine.x 0 = valueBits value)
    (hm : (Word.execute code s).machine.mem = s.machine.mem)
    (hi : (Word.execute code s).initialized = s.initialized)
    (hsp : (Word.execute code s).machine.sp = s.machine.sp)
    (hv : (Word.execute code s).machine.v = s.machine.v)
    (hr : ∀ r : Fin 31, r ≠ 0 → r ≠ 1 → r ≠ 16 → r ≠ 17 →
      (Word.execute code s).machine.x r = s.machine.x r) :
    Result p image a ir s ctx depth finish value := by
  refine ⟨Word.execute code s, ⟨code, rfl, hl, hs⟩, hpc, hvalue,
    dataRel_readOnly p image a ir s _ ha h hm hi (Word.execute_entry _ _) hsp hv hr, ?_, ?_⟩
  · intro addr _
    exact ⟨congrFun hm addr, congrFun hi addr⟩
  · intro k _ _
    exact ⟨congrArg (fun m : Mem => m.readLE _ 8) hm, fun j _ => congrFun hi _⟩

theorem execute_initialized_of_noStores (code : List Arm64.Instr) (s : FragmentV1Machine.State)
    (h : ∀ i ∈ code, ∀ state, Arm64.Conformance.stores i state = []) :
    (Word.execute code s).initialized = s.initialized := by
  induction code generalizing s with
  | nil => rfl
  | cons i rest ih =>
    rw [Word.execute, ih (Word.exec i s) (fun j hj => h j (by simp [hj]))]
    funext addr
    simp [Word.exec, FragmentV1Machine.written, h i (by simp)]

theorem Result.lower (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Certificate.Context) (depth childDepth finish : Nat) (value : Value)
    (hd : depth ≤ childDepth) (h : Result p image a ir s ctx childDepth finish value) :
    Result p image a ir s ctx depth finish value := by
  obtain ⟨t,hpath,hpc,hvalue,hdata,hframe,hold⟩ := h
  refine ⟨t,hpath,hpc,hvalue,hdata,?_,?_⟩
  · intro addr ho
    exact hframe addr (fun k hk hkl j hj => ho k (by omega) hkl j hj)
  · intro k hk hkl
    exact hold k (by omega) hkl

theorem Result.prepend (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (ctx : Certificate.Context) (depth finish : Nat) (value : Value)
    (hpath : Word.Segment image s t) (hframe : EvaluationFrame a ctx depth s t)
    (hold : ∀ k, k < depth → k < ctx.frame.temporaries.length →
      let addr := a.frames + BitVec.ofNat 64 (ctx.frame.offset+ctx.frame.temporaries[k]!)
      t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 ∧
      ∀ j, j < 8 → t.initialized (addr+BitVec.ofNat 64 j) = s.initialized (addr+BitVec.ofNat 64 j))
    (h : Result p image a ir t ctx depth finish value) : Result p image a ir s ctx depth finish value := by
  obtain ⟨u,hpathu,hpc,hvalue,hdata,hframeu,holdu⟩ := h
  refine ⟨u,hpath.trans hpathu,hpc,hvalue,hdata,?_,?_⟩
  · intro addr ho
    obtain ⟨hmt,hit⟩ := hframe addr ho
    obtain ⟨hmu,hiu⟩ := hframeu addr ho
    exact ⟨hmu.trans hmt,hiu.trans hit⟩
  · intro k hk hkl
    obtain ⟨hmt,hit⟩ := hold k hk hkl
    obtain ⟨hmu,hiu⟩ := holdu k hk hkl
    exact ⟨hmu.trans hmt,fun j hj => (hiu j hj).trans (hit j hj)⟩

#print axioms result_readOnly
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
