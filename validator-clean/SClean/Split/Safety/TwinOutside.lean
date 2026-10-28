import SClean.Split.Safety.TwinMemoryStep
import SPromote.PrimitiveMemory

/-!
[inferred] Ordinary source accesses avoid saved links by their actual
classified footprint; direct private accesses use their checked aligned slot.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain protected-byte provenance in the twin execution.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_memory_outside (frame code : Addr) (source : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (nonlink : input.val ≠ 30) (frameBase : source.machine.x 6 = frame)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (form : sourceOriginForm (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) = true)
    (scope : SPromote.AccessClass.Primitive frame code SPromote.Context.proposal.taken
      (.memory load size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source) :
    SPromote.Scope.Outside frame SPromote.Context.links (source.machine.x base+offset) size.bytes := by
  by_cases direct : base = 6
  · subst base
    simp only [sourceOriginForm,Bool.and_eq_true,decide_eq_true_eq] at form
    obtain ⟨_,_,addressForm⟩ := form
    rw [if_pos (show Recipe.reg (6 : Fin 31) = (6 : Arm64.Reg) from rfl)] at addressForm
    simp only [Bool.and_eq_true,decide_eq_true_eq] at addressForm
    obtain ⟨⟨rfl,aligned,bounded⟩,linkForm⟩ := addressForm
    have notLink : offset.toNat ∉ SPromote.Context.links := by
      intro member
      rw [if_pos member] at linkForm
      have equal : Recipe.reg input = 30 := of_decide_eq_true linkForm
      apply nonlink
      simpa only [Recipe.reg_toNat,show (30 : Arm64.Reg).toNat = 30 from rfl] using congrArg BitVec.toNat equal
    let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
    have slotEq : 8*slot.val = offset.toNat := by dsimp [slot]; omega
    have offsetEq : offset = BitVec.ofNat 64 (8*slot.val) := by
      rw [slotEq,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rw [frameBase,offsetEq]
    exact SPromote.Scope.direct_slot frame 3238 SPromote.Context.links nowrap
      (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).1)
      (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).2) slot (slotEq ▸ notLink)
  · have nonframe : base.val ≠ 6 := by intro equal; apply direct; exact Fin.ext equal
    exact SPromote.ProtectedMemory.classified frame code _ nowrap
      (SPromote.PrimitiveMemory.classified frame code SPromote.Context.proposal.taken source
        load size input base offset nonframe scope)

theorem memory_store_outside (frame : Addr) (source : FragmentV1Machine.State)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (outside : SPromote.Scope.Outside frame SPromote.Context.links (source.machine.x base+offset) size.bytes) :
    ∀ address bytes,
      (address,bytes) ∈ Arm64.Conformance.stores (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine →
      SPromote.Scope.Outside frame SPromote.Context.links address bytes := by
  intro address bytes stored
  simp only [Arm64.Conformance.stores,Arm64.address,Recipe.read_reg,List.mem_singleton,Prod.mk.injEq] at stored
  rcases stored with ⟨rfl,rfl⟩
  exact outside

end SClean.Split.Safety
