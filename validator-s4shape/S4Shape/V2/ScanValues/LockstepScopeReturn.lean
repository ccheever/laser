import S4Shape.V2.ScanValues.LockstepScope
import S4Shape.V2.ScanValues.Replay

-- @ref LLP 0002.003#118-s4-the-route — cancellation identifies every actual same-frame return without selecting a convenient segment.
namespace S4Shape.V2.ScanValues.Lockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation.Frames
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

private theorem cancel (prefix_ : Steps p k c middle) (path : Steps p n c t)
    (bound : k ≤ n) : Steps p (n-k) middle t := by
  induction prefix_ generalizing n with
  | refl => simpa using path
  | cons first rest ih =>
    cases path with
    | refl => omega
    | cons next tail =>
      have same := Transition.next.inj (first.symm.trans next)
      cases same
      simpa using ih tail (by omega)

/-- Once a pending return is executed, its private cell disappears from every
live frame. Fresh allocation and forwarding cannot recreate that binding. -/
theorem no_return_reentry (path : Steps p n c t)
    (pending : c.todo = .stmt (.ret es) :: rest)
    (marker : Binding) (member : marker ∈ c.frame.bindings)
    (old : marker.cell < c.state.nextCell)
    (suspended : ∀ caller ∈ c.callers, FrameOmits marker.cell caller.frame)
    (frame : t.frame = c.frame) : n = 0 := by
  cases path with
  | refl => rfl
  | @cons c next n t first tail =>
    have transfer : Lower.FragmentV1.Simulation.FrameTransfer c := by
      simp only [Lower.FragmentV1.Simulation.FrameTransfer,pending]
    cases sourceTransfer p c _ transfer first with
    | call destinations name args site rest' todo prepared => simp [pending] at todo
    | implicit todo void returned => simp [pending] at todo
    | returned expressions values rest' todo evaluated returned =>
      obtain ⟨caller,older,stack,arity,typed,assigned,active,continuation,callers⟩ :=
        returnValues_next _ _ values returned
      have counter := (returnValues_preserves _ _ values returned).2.2.2
      have absent : CellAbsent marker.cell next := by
        refine ⟨?_,?_,?_⟩
        · rw [counter]
          exact old
        · rw [active]
          exact suspended caller (by rw [stack]; simp)
        · intro ancestor mem
          rw [callers] at mem
          exact suspended ancestor (by rw [stack]; simp [mem])
      have atEnd := absent.steps tail
      have missing := atEnd.active marker (by rw [frame]; exact member)
      exact False.elim (missing rfl)

/-- Generic same-frame endpoint uniqueness under one private binding. This
uses the actual two finite paths, without an assumption about their budgets. -/
theorem return_unique_of_marker (marker : Binding) (member : marker ∈ c.frame.bindings)
    (old : marker.cell < c.state.nextCell)
    (suspended : ∀ caller ∈ c.callers, FrameOmits marker.cell caller.frame) :
    ReturnUnique p body c := by
  intro values other t u n m left right frameF frameV
  have forward (n m : Nat) (t u : Config)
      (left : Segment p body c .returned values t n)
      (right : Segment p body c .returned other u m)
      (frameF : t.frame = c.frame) (frameV : u.frame = c.frame)
      (bound : n ≤ m) : t = u := by
    have suffix_ := cancel left.path right.path bound
    cases left with
    | returned path pending scope evaluated =>
      have zero := no_return_reentry suffix_ pending marker (by rw [frameF]; exact member)
        (Nat.lt_of_lt_of_le old (steps_grow (c := {c with todo := .stmt body :: c.todo}) path))
        (by simpa only [scope] using suspended) (frameV.trans frameF.symm)
      rw [zero] at suffix_
      cases suffix_
      rfl
  rcases Nat.le_total n m with bound | bound
  · exact forward n m t u left right frameF frameV bound
  · -- Reverse the two actual executions; result values play no role here.
    have suffix_ := cancel right.path left.path bound
    cases right with
    | returned path pending scope evaluated =>
      have zero := no_return_reentry suffix_ pending marker (by rw [frameV]; exact member)
        (Nat.lt_of_lt_of_le old (steps_grow (c := {c with todo := .stmt body :: c.todo}) path))
        (by simpa only [scope] using suspended) (frameF.trans frameV.symm)
      rw [zero] at suffix_
      cases suffix_
      rfl

/-- Both original entries already separate the private cursor from suspended
callers. These are the existing cell-map/freshness facts, not a new entry fence. -/
theorem scoped_endpoints : Replay.ScopedEndpoints := by
  intro af av c d pre entries same contract pools
  have declF : LaserFragment.fn_934.locals.find? (·.name == "i@1393") =
      some ⟨"i@1393",.int .w64 .unsigned .size,"i@1393"⟩ := rfl
  have declV : shapeScan.locals.find? (·.name == "i@1393") =
      some ⟨"i@1393",.int .w64 .unsigned .size,"i@1393"⟩ := rfl
  obtain ⟨markerF,bindingF,namedF⟩ := Hoare.CoreRules.binding_of_decl entries.frozenReady.live.shape declF
  obtain ⟨markerV,bindingV,namedV⟩ := Hoare.CoreRules.binding_of_decl entries.variantReady.live.shape declV
  have memF := Hoare.CoreRules.binding_member bindingF
  have memV := Hoare.CoreRules.binding_member bindingV
  constructor
  · apply return_unique_of_marker markerF memF (entries.frozenReady.live.bounds markerF memF).1
    intro caller member binding bindingMember equal
    have owns := entries.cells.callers caller member binding bindingMember
    have ownsMarker : entries.cells.owns markerF.cell := equal ▸ owns
    have inout := entries.cells.frozenSeparation markerF memF ownsMarker
    rw [namedF] at inout
    exact (by decide : "i@1393" ∉ inoutNames LaserFragment.fn_934) inout
  · apply return_unique_of_marker markerV memV (entries.variantReady.live.bounds markerV memV).1
    intro caller member binding bindingMember equal
    have fresh := entries.variantPrivateFresh caller member binding bindingMember markerV memV
      (by rw [namedV]; decide)
    exact fresh equal.symm

#print axioms no_return_reentry
#print axioms return_unique_of_marker
#print axioms scoped_endpoints
end S4Shape.V2.ScanValues.Lockstep
