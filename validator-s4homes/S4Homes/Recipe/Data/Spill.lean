import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.MemoryFrame
import S4Homes.Recipe.Data.Syntax
import Validator.Lower.FragmentV1.Simulation.Expressions.SpillRelation

/-!
[observed] Syntax port of `S4Homes/R3/Data/Spill.lean` to the atomic recipe builder.

[observed] S3's temporary byte-frame proof needs only checked allocation.
[inferred] Its preserved permanent slots include suspended register spills.
-- @ref LLP 0002.003#118-s4-the-route — preserve defined-only data across recipeExpression-address spills.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe Simulation.Frames Simulation.Expressions
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem spill_memoryFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Context) (hc : ContextAt atomicWide p image ir ctx) (hd : DataRel p image a ir s)
    (depth : Nat) (hdepth : depth < ctx.frame.temporaries.length) :
    Simulation.Expressions.MemoryFrame p image a s (Word.execute
      (compactMemoryAt false .x 0 6 (ctx.frame.offset+ctx.frame.temporaries[depth]!)) s) := by
  obtain ⟨pc,hs⟩ := hd
  let off := ctx.frame.offset+ctx.frame.temporaries[depth]!
  have hbase : s.machine.x 6 = a.frames := hs.frameBase
  have hnowrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64 := hs.artifactEntry.frameNoWrap
  have hbound : off+8 ≤ p.entry.frameBytes :=
    temporary_bound p image.allocation h.allocation ctx.frame hc.2.2.2.2.2.1 depth hdepth
  have hout (r : Showcase.FragmentV1.Region) (hr : r ∈ entryRegions p a) (hrole : r.role ≠ .frames)
      (addr : Addr) (ha : r.Contains addr) :
      ∀ j, j < 8 → addr ≠ a.frames+BitVec.ofNat 64 off+BitVec.ofNat 64 j := by
    have hdisjoint := privateFrameRegion_disjoint hs.entryContract hr hrole
    intro j hj he
    have hn := congrArg BitVec.toNat he
    rw [BitVec.add_assoc,← BitVec.ofNat_add,Lower.add_toNat a.frames (off+j) (by omega)] at hn
    change a.frames.toNat+p.entry.frameBytes ≤ r.base.toNat ∨ r.base.toNat+r.bytes ≤ a.frames.toNat at hdisjoint
    change r.base.toNat ≤ addr.toNat ∧ addr.toNat < r.base.toNat+r.bytes at ha
    omega
  refine ⟨?_,?_,?_,?_⟩
  · intro layout hl offset ho j hj
    have hsep := temp_permanent_separate p image.allocation h.allocation a hs.artifactEntry.frameNoWrap
      ctx.frame layout hc.2.2.2.2.2.1 hl _ (temporary_member ctx.frame depth hdepth) offset ho
    apply compactStore_frame s 0 6 off _ (by decide) (by decide)
    rw [hbase]
    exact hsep j hj
  · intro j hj i hi
    have hcurrent := h.allocation.2.2.1 ctx.frame hc.2.2.2.2.2.1
    have hlo : 80 ≤ off := by dsimp only [off]; omega
    have hsep := separated_offsets a.frames p.entry.frameBytes (8*j) off hs.artifactEntry.frameNoWrap
      (by omega) hbound (Or.inl (by omega))
    apply compactStore_frame s 0 6 off _ (by decide) (by decide)
    rw [hbase]
    exact hsep i hi
  · intro r hr hrole addr ha
    exact (compactStore_frame s 0 6 off addr (by decide) (by decide) (by rw [hbase]; exact hout r hr hrole addr ha)).1
  · intro r hr hrole addr ha
    exact (compactStore_frame s 0 6 off addr (by decide) (by decide) (by rw [hbase]; exact hout r hr hrole addr ha)).2

theorem spill_dataRel (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (ctx : S4Homes.Context) (hc : ContextAt atomicWide p image ir ctx) (hd : DataRel p image a ir s)
    (depth : Nat) (hdepth : depth < ctx.frame.temporaries.length) :
    DataRel p image a ir (Word.execute
      (compactMemoryAt false .x 0 6 (ctx.frame.offset+ctx.frame.temporaries[depth]!)) s) := by
  have frame := spill_memoryFrame p candidate image h a ir s ctx hc hd depth hdepth
  obtain ⟨pc, related⟩ := hd
  let code := compactMemoryAt false .x 0 6 (ctx.frame.offset+ctx.frame.temporaries[depth]!)
  let t := Word.execute code s
  have reg (r : Fin 31) (scratch : r ≠ 17) : t.machine.x r = s.machine.x r := by
    rw [Word.execute_machine]
    exact compactMemoryAt_store_other _ .x _ _ _ _ (by decide) scratch
  apply dataRel_memoryFrame p candidate image h a ir (withPC s pc) t related ?_ (Word.execute_entry _ _)
    (placed_of_public_agreement p image a ir (withPC s pc) t related frame.publicMemory)
    (fun r hr role addr inside => ⟨frame.publicMemory r hr role addr inside,
      frame.publicInitialized r hr role addr inside⟩) ?_ ?_ (reg 6 (by decide)) ?_ ?_
  · intro active ha layout hl function offset member
    have permanentMember : offset ∈ permanent layout := by
      simp only [liveSlots, permanent, List.mem_append, List.mem_singleton] at member ⊢
      rcases member with (home | descriptor) | link
      · exact Or.inl (Or.inl (Or.inl home))
      · exact Or.inl (Or.inl (Or.inr descriptor))
      · exact Or.inr link
    have bytes := frame.slots layout hl offset permanentMember
    exact ⟨Lower.readLE_congr _ _ _ _ (fun j hj => (bytes j hj).1), fun j hj => (bytes j hj).2⟩
  · intro j hj
    have bytes := frame.host j hj
    exact ⟨Lower.readLE_congr _ _ _ _ (fun i hi => (bytes i hi).1), fun i hi => (bytes i hi).2⟩
  · intro layout hl home hm r hr
    have bounds := (allocated_register_bounds p image.allocation h.allocation layout hl home hm r hr).1
    exact reg r (by intro eq; have := congrArg Fin.val eq; change r.val = 17 at this; omega)
  · rw [Word.execute_machine]
    exact compactStore_sp _ _
  · exact ⟨reg 18 (by decide), reg 29 (by decide), by
      intro r lo hi
      have same : t.machine.v = s.machine.v := by rw [Word.execute_machine]; exact compactStore_v _ _
      exact congrFun same r⟩

#print axioms spill_dataRel
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data

