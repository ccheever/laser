import SClean.PureForms
import SClean.Demand

/-!
[inferred] The actual pure-instruction demand rule has a precise active and
inactive alternative. Active results require all declared inputs; inactive
results require only carries. LR is excluded by the separately checked form.
-- @ref LLP 0002.003#34-producers — derive live-only interpretation premises from typed demand checks.
-/
namespace SClean.PureRows
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem effects (instruction : Instr) (values : Nat → Term) (action : Scalar.Action) (summary : SPromote.Static.Effects)
    (compiled : Scalar.compile instruction values = some action) (checked : SPromote.Static.effects instruction = some summary)
    (row : Demand.Row) :
    Demand.effects row instruction = some
      ⟨if (summary.definitions.filter (· != 30)).isEmpty || (summary.definitions.filter (· != 30)).any row.out.contains
        then summary.uses.filter (· != 30) else [],summary.definitions.filter (· != 30)⟩ := by
  cases instruction <;> simp only [Scalar.compile] at compiled
  all_goals first | contradiction | (unfold Demand.effects; rw [checked]; rfl)

theorem filter_link (locations : List Nat) (absent : 30 ∉ locations) : locations.filter (· != 30) = locations := by
  apply List.filter_eq_self.mpr
  intro q member
  have different : q ≠ 30 := by intro same; subst q; exact absent member
  simpa only [bne_iff_ne] using different

theorem interpret (row : Demand.Row) (instruction : Instr) (values next : Nat → Term)
    (environment : Environment) (frame : Addr) (state : Arm64.State) (summary effect : SPromote.Static.Effects)
    (compiled : Symbolic.executeScalar instruction values = some next)
    (raw : SPromote.Static.effects instruction = some summary) (form : PureForms.check instruction = true)
    (effectEq : Demand.effects row instruction = some effect)
    (uses : ∀ q ∈ effect.uses, q ∈ row.live) (carry : ∀ q ∈ row.out, q ∈ effect.definitions ∨ q ∈ row.live)
    (holds : Represents (fun q => q ∈ row.live ∨ q = 33) values environment frame state) :
    Represents (· ∈ row.out) next environment frame (Arm64.exec instruction state) := by
  have original := compiled
  unfold Symbolic.executeScalar at original
  cases actual : Scalar.compile instruction values with
  | none => simp only [actual] at original; contradiction
  | some action =>
    have noLink := PureForms.no_link instruction values action summary actual raw form
    have typed := effects instruction values action summary actual raw row
    rw [filter_link _ noLink.1,filter_link _ noLink.2] at typed
    have same := Option.some.inj (typed.symm.trans effectEq)
    have definitions := congrArg SPromote.Static.Effects.definitions same
    change summary.definitions = effect.definitions at definitions
    cases active : summary.definitions.isEmpty || summary.definitions.any row.out.contains with
    | true =>
      have used := congrArg SPromote.Static.Effects.uses same
      change (if summary.definitions.isEmpty || summary.definitions.any row.out.contains then summary.uses else []) = effect.uses at used
      rw [active] at used
      apply PureDemand.pure (fun q => q ∈ row.live ∨ q = 33) (· ∈ row.out) instruction summary values next environment frame state holds raw
        (fun q member => Or.inl (uses q (by rw [←used]; exact member))) (Or.inr rfl) ?_ compiled
      intro a aEq q member untouched
      rcases carry q member with defined | carried
      · exact False.elim (untouched (WriteDefinitions.complete instruction values a summary aEq raw q (by rw [definitions]; exact defined)))
      · exact Or.inl carried
    | false =>
      have dead : ∀ q ∈ row.out, q ∉ summary.definitions := by
        intro q demanded defined
        have any : summary.definitions.any row.out.contains = true :=
          List.any_eq_true.mpr ⟨q,defined,List.contains_iff_mem.mpr demanded⟩
        rw [any,Bool.or_true] at active
        contradiction
      apply Unwritten.inactive (fun q => q ∈ row.live ∨ q = 33) (· ∈ row.out) instruction values next environment frame state holds ?_ ?_ compiled
      · intro q member
        exact Or.inl ((carry q member).resolve_left (by rw [←definitions]; exact dead q member))
      · intro a aEq q member written
        by_cases notStack : q = 33
        · subst q
          exact PureForms.no_stack instruction values a aEq form written
        · exact dead q member (WriteDefinitions.definitions instruction values a summary aEq raw q notStack written)

#print axioms interpret
end SClean.PureRows
