import S4Shape.Callee.PrepCallerBounds
import Validator.Showcase.LexerLeaf.Scanners.AtCall

/-!
[observed] Changing only suspended caller bindings does not affect call
preparation's checks, arguments or allocation. It changes the saved stack tail.
-- @ref LLP 0002.003#118-s4-the-route — retain actual successful preparation in the target caller-bound obstruction.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

def padCallerTail (cell : Nat) (c : Config) : Config :=
  {c with callers := match c.callers with
    | [] => []
    | saved :: older => saved :: older.map (padCaller cell)}

theorem prepareCall_padCallers
    (prepared : prepareCall p caller dst name args = .ok entered) :
    prepareCall p (padCallers cell caller) dst name args = .ok (padCallerTail cell entered) := by
  have transport : prepareCall p (padCallers cell caller) dst name args =
      (prepareCall p caller dst name args).map (padCallerTail cell) := by
    unfold prepareCall
    simp only [padCallers,List.any_map,Function.comp_def,padCaller]
    repeat' (first | rfl | split | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map,padCallerTail])
  rw [transport,prepared]
  rfl

/-- Every successful call allocating this private cell can be kept successful
after adding a target-only suspended binding at exactly that cell. The parent
Sync is retained, but the required nested EntryPair becomes impossible. -/
theorem prepared_caller_bound_obstruction
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (savedMember : saved ∈ d.callers)
    (todo : d.todo = .stmt (.call dst name args site) :: rest)
    (prepared : prepareCall q {d with todo := rest} dst name args = .ok entered)
    (binding : entered.frame.binding privateName = .ok private_)
    (privateNameNotInout : privateName ∉ inoutNames vn)
    (freshCell : private_.cell = d.state.nextCell) :
    ∃ i' : Invocation q caller caller P, ∃ d' entered',
      i'.frozen = i.frozen ∧ i'.av = i.av ∧ Sync writes mutable i' c d' ∧
        step q d' = .next entered' ∧ ¬ Nonempty (PreparedPair q fn vn Q c d') := by
  let cell := private_.cell
  have future : i.variant.state.nextCell ≤ cell := by
    change i.variant.state.nextCell ≤ private_.cell
    rw [freshCell]
    exact paired.variantEffect.2.2.1
  let i' := i.padCallers future
  let d' := padCallers cell d
  let entered' := padCallerTail cell entered
  have prepared' : prepareCall q {d' with todo := rest} dst name args = .ok entered' :=
    prepareCall_padCallers prepared
  have step' := step_call q {d' with todo := rest} entered' dst name args site prepared'
  have todo' : d'.todo = .stmt (.call dst name args site) :: rest := todo
  have restored : {d' with todo := .stmt (.call dst name args site) :: rest} = d' := by rw [← todo']
  rw [restored] at step'
  have parent := sync_padCallers i future paired
  obtain ⟨_,_,_,actual,_,_,_,_,_,callers⟩ :=
    Lower.FragmentV1.Simulation.Frames.prepareCall_preserves q {d with todo := rest} entered dst name args prepared
  have saved' : padCaller cell saved ∈ entered'.callers := by
    simp only [entered',padCallerTail,callers,List.mem_cons,List.mem_map]
    exact Or.inr ⟨saved,savedMember,rfl⟩
  have owned' : futureBinding cell ∈ (padCaller cell saved).frame.bindings := by
    simp [padCaller]
  exact ⟨i',d',entered',rfl,rfl,parent,step',
    no_preparedPair_of_variantCallerCollision step' binding privateNameNotInout saved' owned' rfl⟩

theorem at_preparation_caller_bound_obstruction
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (savedMember : saved ∈ d.callers)
    (todo : d.todo = .stmt (.call [dst] "at" args site) :: rest)
    (prepared : prepareCall q {d with todo := rest} [dst] "at" args =
      .ok {Scanners.atCallee a {d with todo := rest} dst index with todo := [.stmt LaserFragment.fn_944.body]}) :
    ∃ i' : Invocation q caller caller P, ∃ d' entered',
      i'.frozen = i.frozen ∧ i'.av = i.av ∧ Sync writes mutable i' c d' ∧
        step q d' = .next entered' ∧
        ¬ Nonempty (PreparedPair q LaserFragment.fn_944 LaserFragment.fn_944 AtPre c d') := by
  apply prepared_caller_bound_obstruction i paired savedMember todo prepared
    (privateName := "i@698") (by rfl) (by decide)
  rfl

#print axioms prepareCall_padCallers
#print axioms at_preparation_caller_bound_obstruction
end S4Shape.Callee
