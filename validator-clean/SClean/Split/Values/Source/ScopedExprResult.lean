/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedExprResult.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.PublicSegments
import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Slices

/-!
[observed] Adapted from `Simulation/Expressions/Results.lean`; S3 remains unchanged.
[inferred] Strengthen shared expression result packaging with public scope.
The full old value, home, evaluation-slot and earlier-slot results are retained.
-- @ref LLP 0002.003#34-producers — preserve the expression evaluation footprint.
-/
namespace SClean.Split.Values.Source.ScopedExpr
open SPromote
open Validator
open Showcase.FragmentV1 Lower.FragmentV1
open S4Homes S4Homes.R3 S4Homes.R3.ExpressionProof
open Validator.Lower.FragmentV1.Encode (Item Label)
set_option Elab.async false
open Showcase.FragmentV1 Recipe

def EvaluationPost (frame codeBase : Addr) (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (ctx : Certificate.Context) (depth finish : Nat) (value : Value) : Prop :=
  PublicSegments.Segment image frame codeBase s t ∧ t.machine.pc = a.imageBase+BitVec.ofNat 64 finish ∧
    t.machine.x 0 = valueBits value ∧ DataRel p image a ir t ∧ EvaluationFrame a ctx depth s t ∧
    ∀ k, k < depth → k < ctx.frame.temporaries.length →
      let addr := a.frames+BitVec.ofNat 64 (ctx.frame.offset+ctx.frame.temporaries[k]!)
      t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 ∧
      ∀ j, j < 8 → t.initialized (addr+BitVec.ofNat 64 j) = s.initialized (addr+BitVec.ofNat 64 j)

/-- Exactly the conclusion of ExpressionCorrect at one evaluation site. -/
def Result (frame codeBase : Addr) (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Certificate.Context) (depth finish : Nat)
    (value : Value) : Prop :=
  ∃ t, PublicSegments.Segment image frame codeBase s t ∧
    t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
    t.machine.x 0 = valueBits value ∧ DataRel p image a ir t ∧
    EvaluationFrame a ctx depth s t ∧
    ∀ k, k < depth → k < ctx.frame.temporaries.length →
      let addr := a.frames + BitVec.ofNat 64 (ctx.frame.offset + ctx.frame.temporaries[k]!)
      t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 ∧
      ∀ j, j < 8 → t.initialized (addr + BitVec.ofNat 64 j) = s.initialized (addr + BitVec.ofNat 64 j)

theorem result_readOnly (frame codeBase : Addr) (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Certificate.Context) (depth finish : Nat)
    (value : Value) (code : List Arm64.Instr) (ha : AllocationValid p image.allocation)
    (h : DataRel p image a ir s) (scope : PublicScope.Path frame codeBase code s) (hl : Word.Located image code s) (hs : Word.Safe code s)
    (hpc : (Word.execute code s).machine.pc = a.imageBase + BitVec.ofNat 64 finish)
    (hvalue : (Word.execute code s).machine.x 0 = valueBits value)
    (hm : (Word.execute code s).machine.mem = s.machine.mem)
    (hi : (Word.execute code s).initialized = s.initialized)
    (hsp : (Word.execute code s).machine.sp = s.machine.sp)
    (hv : (Word.execute code s).machine.v = s.machine.v)
    (hr : ∀ r : Fin 31, r ≠ 0 → r ≠ 1 → r ≠ 16 → r ≠ 17 →
      (Word.execute code s).machine.x r = s.machine.x r) :
    Result frame codeBase p image a ir s ctx depth finish value := by
  refine ⟨Word.execute code s, ⟨code, rfl, hl, hs, scope⟩, hpc, hvalue,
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

theorem Result.lower (frame codeBase : Addr) (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Certificate.Context) (depth childDepth finish : Nat) (value : Value)
    (hd : depth ≤ childDepth) (h : Result frame codeBase p image a ir s ctx childDepth finish value) :
    Result frame codeBase p image a ir s ctx depth finish value := by
  obtain ⟨t,hpath,hpc,hvalue,hdata,hframe,hold⟩ := h
  refine ⟨t,hpath,hpc,hvalue,hdata,?_,?_⟩
  · intro addr ho
    exact hframe addr (fun k hk hkl j hj => ho k (by omega) hkl j hj)
  · intro k hk hkl
    exact hold k (by omega) hkl

theorem Result.prepend (frame codeBase : Addr) (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (ctx : Certificate.Context) (depth finish : Nat) (value : Value)
    (hpath : PublicSegments.Segment image frame codeBase s t) (hframe : EvaluationFrame a ctx depth s t)
    (hold : ∀ k, k < depth → k < ctx.frame.temporaries.length →
      let addr := a.frames + BitVec.ofNat 64 (ctx.frame.offset+ctx.frame.temporaries[k]!)
      t.machine.mem.readLE addr 8 = s.machine.mem.readLE addr 8 ∧
      ∀ j, j < 8 → t.initialized (addr+BitVec.ofNat 64 j) = s.initialized (addr+BitVec.ofNat 64 j))
    (h : Result frame codeBase p image a ir t ctx depth finish value) : Result frame codeBase p image a ir s ctx depth finish value := by
  obtain ⟨u,hpathu,hpc,hvalue,hdata,hframeu,holdu⟩ := h
  refine ⟨u,PublicSegments.trans hpath hpathu,hpc,hvalue,hdata,?_,?_⟩
  · intro addr ho
    obtain ⟨hmt,hit⟩ := hframe addr ho
    obtain ⟨hmu,hiu⟩ := hframeu addr ho
    exact ⟨hmu.trans hmt,hiu.trans hit⟩
  · intro k hk hkl
    obtain ⟨hmt,hit⟩ := hold k hk hkl
    obtain ⟨hmu,hiu⟩ := holdu k hk hkl
    exact ⟨hmu.trans hmt,fun j hj => (hiu j hj).trans (hit j hj)⟩

theorem EvaluationPost.trans (frame codeBase : Addr) (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t u : FragmentV1Machine.State) (ctx : Certificate.Context) (depth middle finish : Nat) (left value : Value)
    (h : EvaluationPost frame codeBase p image a ir s t ctx depth middle left)
    (g : EvaluationPost frame codeBase p image a ir t u ctx depth finish value) :
    EvaluationPost frame codeBase p image a ir s u ctx depth finish value := by
  obtain ⟨hp,hpc,hv,hd,hf,ho⟩ := h
  obtain ⟨gp,gpc,gv,gd,gf,go⟩ := g
  refine ⟨PublicSegments.trans hp gp,gpc,gv,gd,?_,?_⟩
  · intro addr hout
    exact ⟨(gf addr hout).1.trans (hf addr hout).1,(gf addr hout).2.trans (hf addr hout).2⟩
  · intro k hk hkl
    exact ⟨(go k hk hkl).1.trans (ho k hk hkl).1,
      fun j hj => ((go k hk hkl).2 j hj).trans ((ho k hk hkl).2 j hj)⟩

#print axioms result_readOnly
end SClean.Split.Values.Source.ScopedExpr
