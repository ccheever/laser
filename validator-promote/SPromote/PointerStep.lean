import SPromote.PointerStore
import SPromote.PrimitiveMemory
import SPromote.PointerRows

/-!
[inferred] Each checked origin rule has actual single-instruction semantics.
The graph then transports those origins through every selected successor.
-- @ref LLP 0002.003#118-s4-the-route — connect the finite pointer certificate to executable source prefixes.
-/
namespace SPromote.PointerStep
open Validator Showcase.FragmentV1 Lower.FragmentV1 Pointers
deriving instance ReflBEq, LawfulBEq for Static.Effects
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem sound (frame code : Addr) (facts : Facts) (constants : Abstract.Facts)
    (source : FragmentV1Machine.State) (instruction : Arm64.Instr) (rule : Rule)
    (checked : rule.check constants instruction = true)
    (base : source.machine.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (names : facts.known.all (fun pair => allowed pair.1) = true)
    (holds : Holds frame facts source.machine) (constantsHold : AbstractSound.Holds constants source.machine)
    (primitive : AccessClass.Primitive frame code Context.proposal.taken instruction source) :
    PointerSound.After frame facts rule source.machine instruction := by
  cases rule with
  | copy operation =>
    have equal : instruction = operation.instruction := of_decide_eq_true checked
    rw [equal]
    exact PointerSound.copy frame facts source.machine operation base nowrap holds
  | generate destination input literal =>
    simp only [Rule.check,Bool.and_eq_true,decide_eq_true_eq] at checked
    rw [checked.1]
    exact PointerSound.generate frame facts constants source.machine destination input literal base
      (beq_iff_eq.mp checked.2) constantsHold holds
  | pure effects =>
    simp only [Rule.check,Bool.and_eq_true] at checked
    exact PointerSound.pure frame facts source.machine effects instruction checked.1 (beq_iff_eq.mp checked.2) holds
  | control => exact PointerSound.control frame facts source.machine instruction checked holds
  | adr destination offset =>
    have equal : instruction = .adr false (Recipe.reg destination) offset := of_decide_eq_true checked
    rw [equal]
    exact PointerSound.adr frame facts source.machine destination offset holds
  | load size destination rn offset =>
    simp only [Rule.check,Bool.and_eq_true,decide_eq_true_eq] at checked
    rw [checked.2]
    exact PointerSound.load frame facts source.machine size destination rn offset checked.1 holds
  | store size input rn offset =>
    simp only [Rule.check,Bool.and_eq_true,decide_eq_true_eq] at checked
    rw [checked.2] at primitive ⊢
    exact PointerStore.store frame code facts source.machine size input rn offset checked.1.1 nowrap names
      (PrimitiveMemory.classified frame code Context.proposal.taken source false size input rn offset checked.1.2 primitive) holds

theorem edge (frame : Addr) (facts : Facts) (row : Context.Row) (rule : Rule)
    (state : Arm64.State) (instruction : Arm64.Instr)
    (checked : edgeCheck facts row rule = true) (afterState : PointerSound.After frame facts rule state instruction)
    (next : Nat × Nat) (member : next ∈ row.successors) :
    (atRow next.1 next.2).reachable = true ∧ Holds frame (atRow next.1 next.2) (Arm64.exec instruction state) := by
  have nextChecked := List.all_eq_true.mp checked next member
  simp only [Bool.and_eq_true] at nextChecked
  refine ⟨nextChecked.1,?_⟩
  intro location tag known
  have pairMember := AbstractSound.lookup_member location tag _ known
  have follows := List.all_eq_true.mp nextChecked.2 (location,tag) pairMember
  exact afterState location tag (beq_iff_eq.mp follows)

theorem selected (facts : Facts) (row : Context.Row) (instruction : Arm64.Instr)
    (checked : rowCheck facts row instruction = true) (reachable : facts.reachable = true) :
    ∃ rule, classify (Abstract.atIndex row.index) instruction = some rule ∧
      rule.check (Abstract.atIndex row.index) instruction = true ∧ edgeCheck facts row rule = true ∧
      borrowedCheck facts instruction = true := by
  simp only [rowCheck,reachable,↓reduceIte,Bool.and_eq_true] at checked
  cases found : classify (Abstract.atIndex row.index) instruction with
  | none => simp only [found,Bool.false_eq_true,and_false] at checked
  | some rule =>
    have rules := checked.2
    simp only [found,Bool.and_eq_true] at rules
    exact ⟨rule,rfl,rules.1.1,rules.1.2,rules.2⟩

theorem initial (frame : Addr) (state : Arm64.State) (base : state.x 6 = frame) :
    (atRow 0 0).reachable = true ∧ Holds frame (atRow 0 0) state := by
  have checked := PointerFacts.initial_checked
  simp only [initialCheck,Bool.and_eq_true] at checked
  refine ⟨checked.1,?_⟩
  intro location tag known
  have member := AbstractSound.lookup_member location tag _ known
  have equal := of_decide_eq_true (List.all_eq_true.mp checked.2 (location,tag) member)
  have values := Prod.mk.inj equal
  rcases values with ⟨rfl,rfl⟩
  change state.x 6 = frame+0
  exact base.trans (BitVec.add_zero frame).symm

#print axioms sound
#print axioms initial
end SPromote.PointerStep
