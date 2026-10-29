import SClean.Split.Memory.Source.SourceOrigins
import SPromote.PrivateForm

/-!
[observed] Adapted source-only helper from the concurrent sc-clean-safety
lane (local worktree, 2026-10-28). [inferred] Independently checked here for
the memory proof; no other lane row or row proof is imported.

[inferred] Saved-link loads consume actual source initialization. Indirect
stores use the classified source footprint to protect every link word.
-- @ref LLP 0002.003#34-producers — propagate source origins through the actual instruction semantics.
-/
namespace SClean.Split.Memory.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_origins_ordinary (frame base host : Addr) (source : FragmentV1Machine.State)
    (instruction : Arm64.Instr) (origins : SourceOrigins frame base host source)
    (frameKept : RegisterPath.keeps 6 instruction = true)
    (linkKept : RegisterPath.keeps 30 instruction = true)
    (noStores : SafetyShape.writes instruction = false) :
    SourceOrigins frame base host (Word.exec instruction source) :=
  ⟨(RegisterPath.one instruction 6 source.machine frameKept).trans origins.frameBase,
    by change SourceReturn base host ((Arm64.exec instruction source.machine).x 30)
       rw [RegisterPath.one instruction 30 source.machine linkKept]; exact origins.link,
    link_words_no_stores frame base host source instruction origins.words
      (SafetyShape.no_stores instruction noStores source.machine)⟩

theorem source_origins_call (frame base host : Addr) (source : FragmentV1Machine.State)
    (index : Nat) (offset : Addr) (bound : index < 8985)
    (actual : Position.source index = .branch true offset)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*index))
    (origins : SourceOrigins frame base host source) :
    SourceOrigins frame base host (Word.exec (.branch true offset) source) := by
  refine ⟨origins.frameBase,Or.inr ⟨index,bound,⟨offset,actual⟩,?_⟩,
    link_words_no_stores frame base host source _ origins.words rfl⟩
  change source.machine.pc+4 = _
  rw [pc,Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  rfl

theorem source_origins_private_load (frame base host : Addr) (source : FragmentV1Machine.State)
    (slot : Fin 3238) (member : 8*slot.val ∈ SPromote.Context.links)
    (origins : SourceOrigins frame base host source)
    (safe : ∀ event ∈ Lower.accesses (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine,
      FragmentV1Machine.AccessAllowed source event) :
    SourceOrigins frame base host (Word.exec (.memory true .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source) := by
  have allowed := safe ⟨true,source.machine.x 6+BitVec.ofNat 64 (8*slot.val),8⟩ (by
    simp [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes])
  obtain ⟨_,_,_,_,_,_,initialized⟩ := allowed
  change ∀ byte, byte < 8 → source.initialized (source.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true at initialized
  have first : source.initialized (frame+BitVec.ofNat 64 (8*slot.val)) = true := by
    have byte := initialized 0 (by omega)
    simpa [origins.frameBase] using byte
  refine ⟨?_,?_,link_words_no_stores frame base host source _ origins.words rfl⟩
  · dsimp only [Word.exec]
    rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,
      SPromote.MemoryResources.register source.machine true .x 30 6 6 _ (by decide) (by decide)]
    exact origins.frameBase
  · dsimp only [Word.exec]
    rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,
      Recipe.load_offset _ _ _ _ _ (by decide),Recipe.write_reg_same]
    simp only [Arm64.Size.bytes,BitVec.setWidth_eq,origins.frameBase]
    exact origins.words (8*slot.val) member first

theorem source_origins_private_store (frame base host : Addr) (source : FragmentV1Machine.State)
    (slot : Fin 3238) (nowrap : frame.toNat+25904 ≤ 2^64)
    (origins : SourceOrigins frame base host source) :
    SourceOrigins frame base host (Word.exec (.memory false .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source) := by
  refine ⟨?_,?_,link_words_private_store frame base host source slot origins.frameBase nowrap origins.words origins.link⟩
  · dsimp only [Word.exec]
    rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,
      Recipe.store_offset _ _ _ _ _ (by decide)]
    exact origins.frameBase
  · dsimp only [Word.exec]
    rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,
      Recipe.store_offset _ _ _ _ _ (by decide)]
    exact origins.link

theorem source_origins_memory (frame base host : Addr) (source : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (ordinary : rt.val ≠ 30)
    (origins : SourceOrigins frame base host source)
    (frameKept : RegisterPath.keeps 6 (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) = true)
    (outside : load = false → SPromote.Scope.Outside frame SPromote.Context.links
      (source.machine.x rn+offset) size.bytes) :
    SourceOrigins frame base host
      (Word.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source) := by
  refine ⟨(RegisterPath.one _ 6 source.machine frameKept).trans origins.frameBase,?_,?_⟩
  · dsimp only [Word.exec]
    rw [SPromote.MemoryResources.register source.machine load size rt rn 30 offset scalar (by
      intro _ equal; exact ordinary (congrArg Fin.val equal))]
    exact origins.link
  · cases load with
    | true => exact link_words_no_stores frame base host source _ origins.words rfl
    | false =>
      apply link_words_outside frame base host source _ origins.words
      intro address bytes stored
      simp only [Arm64.Conformance.stores,Arm64.address,Recipe.read_reg,List.mem_singleton,Prod.mk.injEq] at stored
      rcases stored with ⟨rfl,rfl⟩
      exact outside rfl

theorem source_origins_offset (frame base host : Addr) (source : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt rn : Arm64.Reg) (offset : Addr)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (origins : SourceOrigins frame base host source)
    (form : sourceOriginForm (.memory load size rt rn (.offset offset)) = true)
    (safe : ∀ event ∈ Lower.accesses (.memory load size rt rn (.offset offset)) source.machine,
      FragmentV1Machine.AccessAllowed source event)
    (scope : SPromote.AccessClass.Primitive frame base SPromote.Context.proposal.taken
      (.memory load size rt rn (.offset offset)) source) :
    SourceOrigins frame base host (Word.exec (.memory load size rt rn (.offset offset)) source) := by
  simp only [sourceOriginForm,Bool.and_eq_true,decide_eq_true_eq] at form
  obtain ⟨frameKept,⟨rtBound,rnBound,scalar⟩,addressForm⟩ := form
  let input : Fin 31 := ⟨rt.toNat,rtBound⟩
  let addressBase : Fin 31 := ⟨rn.toNat,rnBound⟩
  have inputEq : rt = Recipe.reg input := SPromote.PrivateForm.register rt rtBound
  have addressEq : rn = Recipe.reg addressBase := SPromote.PrivateForm.register rn rnBound
  by_cases direct : rn = 6
  · rw [if_pos direct] at addressForm
    simp only [Bool.and_eq_true,decide_eq_true_eq] at addressForm
    obtain ⟨⟨rfl,aligned,bounded⟩,linkForm⟩ := addressForm
    let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
    have slotEq : 8*slot.val = offset.toNat := by dsimp [slot]; omega
    have offsetEq : offset = BitVec.ofNat 64 (8*slot.val) := by
      rw [slotEq,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    by_cases linkSlot : offset.toNat ∈ SPromote.Context.links
    · rw [if_pos linkSlot] at linkForm
      have rtEq : rt = 30 := of_decide_eq_true linkForm
      rw [direct,rtEq,offsetEq] at safe ⊢
      cases load with
      | true => exact source_origins_private_load frame base host source slot (slotEq ▸ linkSlot) origins safe
      | false => exact source_origins_private_store frame base host source slot nowrap origins
    · rw [if_neg linkSlot] at linkForm
      have notLink : rt ≠ 30 := of_decide_eq_true linkForm
      have ordinary : input.val ≠ 30 := by
        intro equal
        apply notLink
        apply BitVec.eq_of_toNat_eq
        exact equal
      rw [inputEq,addressEq] at frameKept
      rw [inputEq,direct]
      apply source_origins_memory frame base host source load .x input 6 offset (by decide) ordinary origins
      · simpa only [←addressEq,direct,show Recipe.reg (6 : Fin 31) = (6 : Arm64.Reg) from rfl] using frameKept
      · intro _
        rw [origins.frameBase,offsetEq]
        apply SPromote.Scope.direct_slot frame 3238 SPromote.Context.links nowrap
          (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).1)
          (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).2) slot
        simpa only [slotEq] using linkSlot
  · rw [if_neg direct] at addressForm
    have notLink : rt ≠ 30 := of_decide_eq_true addressForm
    have ordinary : input.val ≠ 30 := by
      intro equal
      apply notLink
      apply BitVec.eq_of_toNat_eq
      exact equal
    have nonframe : addressBase.val ≠ 6 := by
      intro equal
      apply direct
      apply BitVec.eq_of_toNat_eq
      exact equal
    rw [inputEq,addressEq] at frameKept scope ⊢
    apply source_origins_memory frame base host source load size input addressBase offset scalar ordinary origins frameKept
    intro store
    subst load
    exact SPromote.ProtectedMemory.classified frame base _ nowrap
      (SPromote.PrimitiveMemory.classified frame base SPromote.Context.proposal.taken source
        false size input addressBase offset nonframe scope)

theorem source_origins_step (frame base host : Addr) (source : FragmentV1Machine.State)
    (index : Nat) (bound : index < 8985)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*index))
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (origins : SourceOrigins frame base host source)
    (safe : ∀ event ∈ Lower.accesses (Position.source index) source.machine,
      FragmentV1Machine.AccessAllowed source event)
    (scope : SPromote.AccessClass.Primitive frame base SPromote.Context.proposal.taken
      (Position.source index) source) :
    SourceOrigins frame base host (Word.exec (Position.source index) source) := by
  have form := source_origin_form index bound
  cases actual : Position.source index with
  | branch link offset =>
    rw [actual] at form
    cases link with
    | true => exact source_origins_call frame base host source index offset bound actual pc origins
    | false =>
      simp only [sourceOriginForm,Bool.and_eq_true,Bool.not_eq_true'] at form
      exact source_origins_ordinary frame base host source _ origins form.1 form.2.1 form.2.2
  | memory load size rt rn mode =>
    rw [actual] at form safe scope
    cases mode with
    | offset offset => exact source_origins_offset frame base host source load size rt rn offset nowrap origins form safe scope
    | _ =>
      simp only [sourceOriginForm,Bool.and_eq_true,Bool.not_eq_true'] at form
      exact source_origins_ordinary frame base host source _ origins form.1 form.2.1 form.2.2
  | _ =>
    rw [actual] at form
    simp only [sourceOriginForm,Bool.and_eq_true,Bool.not_eq_true'] at form
    exact source_origins_ordinary frame base host source _ origins form.1 form.2.1 form.2.2

end SClean.Split.Memory.Source
