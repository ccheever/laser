import SPromote.PointerStep
import SPromote.PublicScope
import SPromote.HomeScope

/-!
[inferred] Checked x16 origins supply the borrowed-access footprint. Every
other indirect access retains its explicit public provenance obligation.
-- @ref LLP 0002.003#118-s4-the-route — discharge borrowed access scope from pointer facts rather than assuming it.
-/
namespace SPromote.PointerClass
open Validator Showcase.FragmentV1 Lower.FragmentV1 Pointers
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem memory (frame code : Addr) (facts : Facts) (source : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (holds : Holds frame facts source.machine)
    (borrowed : borrowedCheck facts (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) = true)
    (publicBytes : PublicScope.Primitive frame code (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source) :
    AccessClass.Primitive frame code Context.proposal.taken
      (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source := by
  by_cases frameBase : rn.val = 6
  · have equal : rn = (6 : Fin 31) := Fin.ext frameBase
    subst rn
    trivial
  · rw [PrimitiveMemory.definition frame code Context.proposal.taken source load size rt rn offset frameBase]
    by_cases pointerBase : rn.val = 16
    · have equal : rn = (16 : Fin 31) := Fin.ext pointerBase
      subst rn
      change (decide (size = .x) && decide (offset = 0) &&
        (Abstract.lookup 16 facts.known).any Context.proposal.taken.contains) = true at borrowed
      simp only [Bool.and_eq_true,decide_eq_true_eq] at borrowed
      rcases borrowed with ⟨⟨rfl,rfl⟩,knownPointer⟩
      cases found : Abstract.lookup 16 facts.known with
      | none => simp only [found,Option.any_none,Bool.false_eq_true] at knownPointer
      | some origin =>
        have member : origin ∈ Context.proposal.taken := by
          simpa only [found,Option.any_some,List.contains_iff_mem] using knownPointer
        have address : source.machine.x 16 = frame+BitVec.ofNat 64 origin := holds 16 origin found
        intro event eventMember
        rw [MemoryResources.accesses] at eventMember
        have same := List.mem_singleton.mp eventMember
        subst event
        exact Or.inr ⟨rfl,origin,member,(BitVec.add_zero _).trans address⟩
    · change (if (Recipe.reg rn).toNat = 6 ∨ (Recipe.reg rn).toNat = 16 then True else _) at publicBytes
      simp only [Recipe.reg_toNat,frameBase,pointerBase,or_self,↓reduceIte] at publicBytes
      intro event member
      exact Or.inl (publicBytes event member)

theorem primitive (frame code : Addr) (facts : Facts) (constants : Abstract.Facts)
    (source : FragmentV1Machine.State) (instruction : Arm64.Instr) (rule : Rule)
    (checked : rule.check constants instruction = true) (holds : Holds frame facts source.machine)
    (borrowed : borrowedCheck facts instruction = true) (publicBytes : PublicScope.Primitive frame code instruction source) :
    AccessClass.Primitive frame code Context.proposal.taken instruction source := by
  cases rule with
  | copy operation =>
    have equal : instruction = operation.instruction := of_decide_eq_true checked
    rw [equal]
    cases operation with
    | store input slot => trivial
    | load destination slot => trivial
    | move destination input => simp [CopyMachine.Copy.instruction,Recipe.move,AccessClass.Primitive,Lower.accesses]
  | generate destination input literal =>
    simp only [Rule.check,Bool.and_eq_true] at checked
    have equal : instruction = Recipe.add destination 6 input := of_decide_eq_true checked.1
    rw [equal]
    simp [Recipe.add,AccessClass.Primitive,Lower.accesses]
  | pure effects =>
    simp only [Rule.check,Bool.and_eq_true] at checked
    have eligible := checked.1
    have empty : ∀ rawState, Lower.accesses instruction rawState = [] := by
      cases instruction <;> simp_all [PureSound.supported,Lower.accesses]
    exact (HomeScope.no_access frame code [instruction] source (by intro next member state; rw [List.mem_singleton.mp member]; exact empty state)).1
  | control =>
    have empty : ∀ rawState, Lower.accesses instruction rawState = [] := by
      cases instruction <;> simp_all [Rule.check,ControlFrame.supported,Lower.accesses]
    exact (HomeScope.no_access frame code [instruction] source (by intro next member state; rw [List.mem_singleton.mp member]; exact empty state)).1
  | adr destination offset =>
    have equal : instruction = .adr false (Recipe.reg destination) offset := of_decide_eq_true checked
    rw [equal]
    simp [AccessClass.Primitive,Lower.accesses]
  | load size destination base offset =>
    simp only [Rule.check,Bool.and_eq_true] at checked
    have equal : instruction = .memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset) :=
      of_decide_eq_true checked.2
    rw [equal] at borrowed publicBytes ⊢
    exact memory frame code facts source true size destination base offset holds borrowed publicBytes
  | store size input base offset =>
    simp only [Rule.check,Bool.and_eq_true] at checked
    have equal : instruction = .memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset) :=
      of_decide_eq_true checked.2
    rw [equal] at borrowed publicBytes ⊢
    exact memory frame code facts source false size input base offset holds borrowed publicBytes

#print axioms memory
#print axioms primitive
end SPromote.PointerClass
