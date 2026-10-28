import SPromote.ScalarFrame
import SPromote.ContextSound

/-!
[inferred] Demand pruning is sound for actual unchanged scalar instructions:
when any output is demanded, the certificate must retain all semantic inputs.
The source shape check separately excludes LR as ordinary scalar data.
-- @ref LLP 0002.003#118-s4-the-route — consume context certificates with shared scalar execution lemmas.
-/
namespace SPromote.ContextPure
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement Static
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem plan_physical (context location : Nat) (bound : location < 100000) :
    Context.plan context location = location := by simp [Context.plan,bound]

theorem without_link (names : List Nat) (absent : 30 ∉ names) :
    names.filter (· != 30) = names := by
  apply List.filter_eq_self.mpr
  intro location member
  simp only [bne_iff_ne]
  intro equal
  exact absent (equal ▸ member)

theorem pure_demand (row : Context.Row) (instruction : Arm64.Instr)
    (eligible : PureSound.supported instruction = true) :
    Context.demandEffects row instruction = do
      let summary ← effects instruction
      let outputs := summary.definitions.filter (· != 30)
      let needed := if outputs.isEmpty || outputs.any (Context.liveOut row) then
        summary.uses.filter (· != 30) else []
      return ⟨needed,outputs⟩ := by
  cases instruction <;> simp only [PureSound.supported] at eligible <;> first | contradiction | rfl

theorem effects_of_check (row : Context.Row) (instruction : Arm64.Instr) (summary : Effects)
    (eligible : PureSound.supported instruction = true) (shape : effects instruction = some summary)
    (checked : Context.demandEffects row instruction = some ⟨row.uses,row.definitions⟩)
    (noLinkRead : 30 ∉ summary.uses) (noLinkWrite : 30 ∉ summary.definitions) :
    row.definitions = summary.definitions ∧
      ((∃ q ∈ row.out, q ∈ summary.definitions) → row.uses = summary.uses) := by
  rw [pure_demand row instruction eligible,shape] at checked
  change some (Effects.mk (if (summary.definitions.filter (· != 30)).isEmpty ||
    (summary.definitions.filter (· != 30)).any (Context.liveOut row) then
      summary.uses.filter (· != 30) else []) (summary.definitions.filter (· != 30))) =
    some (Effects.mk row.uses row.definitions) at checked
  rw [without_link summary.definitions noLinkWrite,without_link summary.uses noLinkRead] at checked
  have equal := Option.some.inj checked
  have definitions := congrArg Effects.definitions equal
  refine ⟨definitions.symm,?_⟩
  rintro ⟨q,member,writes⟩
  have needed : (summary.definitions.any (Context.liveOut row)) = true := by
    apply List.any_eq_true.mpr
    exact ⟨q,writes,by simpa only [Context.liveOut,List.contains_iff_mem] using member⟩
  have uses := congrArg Effects.uses equal
  simpa only [needed,Bool.or_true,↓reduceIte] using uses.symm

theorem equal_inputs (base : Addr) (words context : Nat) (names live : List Nat)
    (source target : Arm64.State)
    (related : Related (Context.plan context) live (WordView.view words base source) (WordView.view words base target))
    (included : ∀ q ∈ names, q ∈ live) : PureSound.EqualInputs names source target := by
  refine ⟨?_,?_⟩
  · intro register member
    have same := related register.val (included register.val member)
    simpa only [plan_physical context register.val (by have := register.isLt; omega),WordView.register] using same
  · intro member
    have same := related 32 (included 32 member)
    rw [plan_physical context 32 (by decide),WordView.flags,WordView.flags] at same
    exact WordView.flagsWord_injective _ _ same

theorem execute (row : Context.Row) (base : Addr) (words : Nat)
    (instruction : Arm64.Instr) (summary : Effects)
    (eligible : PureSound.supported instruction = true) (shape : effects instruction = some summary)
    (effectsChecked : Context.demandEffects row instruction = some ⟨row.uses,row.definitions⟩)
    (placementChecked : Context.placementCheck row = true)
    (noLinkRead : 30 ∉ summary.uses) (noLinkWrite : 30 ∉ summary.definitions)
    (source target : Arm64.State)
    (related : Related (Context.plan row.context) row.live (WordView.view words base source) (WordView.view words base target))
    (stack : source.sp = target.sp) :
    Related (Context.plan row.context) row.out
      (WordView.view words base (Arm64.exec instruction source))
      (WordView.view words base (Arm64.exec instruction target)) := by
  have valid := ContextSound.placement_valid row placementChecked
  obtain ⟨definitions,uses⟩ := effects_of_check row instruction summary eligible shape effectsChecked noLinkRead noLinkWrite
  apply ScalarFrame.pure_related words base (Context.plan row.context) row.live row.out
    instruction summary shape eligible source target related
  · intro d member
    rcases ScalarFrame.write_name instruction summary shape eligible d member with physical | rfl
    · exact plan_physical row.context d (by omega)
    · exact plan_physical row.context 32 (by decide)
  · simpa only [definitions] using valid.carriedLive
  · simpa only [definitions] using valid.writesSafe
  · intro demand
    apply equal_inputs base words row.context summary.uses row.live source target related
    simpa only [uses demand] using valid.inputsLive
  · exact stack

#print axioms execute
end SPromote.ContextPure
