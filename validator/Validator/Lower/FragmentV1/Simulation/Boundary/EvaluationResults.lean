import Validator.Lower.FragmentV1.Simulation.Boundary.ResultStore

/-!
[inferred] EvaluationFrame protects every result slot: checked allocation
keeps those slots disjoint from all recursive expression temporaries.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — earlier return values survive later expression evaluation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Certificate Recipe
set_option Elab.async false

theorem temporary_owned (layout : FunctionFrame) (j : Nat) (hj : j < layout.temporaries.length) :
    (.temporary j,layout.temporaries[j]!) ∈ ownedSlots layout := by
  have hm : (layout.temporaries[j]!,j) ∈ layout.temporaries.zipIdx := by
    apply List.mk_mem_zipIdx_iff_getElem?.mpr
    simp only [List.getElem!_eq_getElem?_getD,List.getElem?_eq_getElem hj,Option.getD_some]
  simp only [ownedSlots,List.append_assoc,List.mem_append]
  exact Or.inr (Or.inr (Or.inr (Or.inl (List.mem_map.mpr ⟨_,hm,rfl⟩))))

theorem evaluation_result_frame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (ctx : Context)
    (context : ContextAt p image ir ctx) (s t : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (frame : EvaluationFrame a ctx 0 s t)
    (j off : Nat) (hi : ctx.frame.results[j]? = some off) :
    BytesAgree s t (a.frames+BitVec.ofNat 64 (ctx.frame.offset+off)) := by
  obtain ⟨pc,relation⟩ := data
  have laws := h.allocation.2.2.1 ctx.frame context.2.2.2.2.1
  have noWrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64 := relation.artifactEntry.frameNoWrap
  have hwrap : a.frames.toNat+ctx.frame.offset+ctx.frame.bytes ≤ 2^64 := by
    have := laws.2.2.2.1
    omega
  intro n hn
  apply frame
  intro k hk hk' m hm
  exact ownedSlots_separate ctx.frame a.frames hwrap
    (fun off hm => (laws.2.2.2.2.2.1 off hm).2) laws.2.2.2.2.2.2.1
    (.result j,off) (.temporary k,ctx.frame.temporaries[k]!)
    (result_owned ctx.frame j off hi) (temporary_owned ctx.frame k hk') (by simp) n hn m hm

def ResultValue (s : FragmentV1Machine.State) (addr value : Addr) : Prop :=
  SlotInitialized s addr ∧ s.machine.mem.readLE addr 8 = value

theorem resultValue_frame (s t : FragmentV1Machine.State) (addr value : Addr)
    (frame : BytesAgree s t addr) (h : ResultValue s addr value) : ResultValue t addr value :=
  ⟨bytesAgree_initialized s t addr frame h.1,(bytesAgree_read s t addr frame).trans h.2⟩

#print axioms evaluation_result_frame
end Validator.Lower.FragmentV1.Simulation.Boundary
