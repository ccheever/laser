import Validator.Lower.FragmentV1.Simulation.Frames.Prepare
import Validator.Lower.FragmentV1.Simulation.Frames.Owners

/-!
[inferred] Successful whole-root lookup returns exactly the root's bindings
in frame order. Distinct names connect lookup results to those frame members;
cell uniqueness and common root identity then follow without an alias oracle.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — whole-root borrowing preserves source cell identities.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem key_injective (key : α → β) (xs : List α) (unique : (xs.map key).Nodup)
    (x y : α) (hx : x ∈ xs) (hy : y ∈ xs) (same : key x = key y) : x = y := by
  induction xs with
  | nil => cases hx
  | cons head xs ih =>
    obtain ⟨different, tail⟩ := List.nodup_cons.mp unique
    rcases List.mem_cons.mp hx with rfl | xTail
    · rcases List.mem_cons.mp hy with rfl | yTail
      · rfl
      · exact False.elim (different (List.mem_map.mpr ⟨y, yTail, same.symm⟩))
    · rcases List.mem_cons.mp hy with rfl | yTail
      · exact False.elim (different (List.mem_map.mpr ⟨x, xTail, same⟩))
      · exact ih tail xTail yTail

theorem lists_eq_of_key (key : α → β) (domain xs ys : List α)
    (unique : (domain.map key).Nodup)
    (xm : ∀ x ∈ xs, x ∈ domain) (ym : ∀ y ∈ ys, y ∈ domain)
    (same : xs.map key = ys.map key) : xs = ys := by
  induction xs generalizing ys with
  | nil => cases ys <;> simp_all
  | cons x xs ih =>
    cases ys with
    | nil => simp at same
    | cons y ys =>
      have heads := (List.cons.inj same).1
      have tails := (List.cons.inj same).2
      have eq := key_injective key domain unique x y (xm x (by simp)) (ym y (by simp)) heads
      subst y
      exact congrArg (List.cons x)
        (ih ys (fun z hz => xm z (by simp [hz])) (fun z hz => ym z (by simp [hz])) tails)

theorem mapM_binding_names (frame : Frame) (names : List Name) (bindings : List Binding)
    (h : names.mapM frame.binding = .ok bindings) : bindings.map (·.decl.name) = names := by
  induction names generalizing bindings with
  | nil =>
    have same : bindings = [] := by simpa [pure, Except.pure] using h.symm
    simp [same]
  | cons name names ih =>
    cases first : frame.binding name with
    | error message => simp [List.mapM_cons, first, bind, Except.bind] at h
    | ok binding =>
      cases last : names.mapM frame.binding with
      | error message => simp [List.mapM_cons, first, last, bind, Except.bind] at h
      | ok tail =>
        have same : bindings = binding :: tail := by
          simpa [List.mapM_cons, first, last, bind, Except.bind, pure, Except.pure] using h.symm
        simp only [same, List.map_cons, binding_name frame name binding first, ih tail last]

theorem rootBindings_filter (frame : Frame) (names : List Name) (bindings : List Binding)
    (first : Binding) (unique : (frame.bindings.map (·.decl.name)).Nodup)
    (h : rootBindings frame names = .ok bindings)
    (head : bindings.head?.toExcept "empty inout" = .ok first) :
    bindings = frame.bindings.filter (·.root == first.root) := by
  cases checked : (names.isEmpty || !distinct names) with
  | true => simp [rootBindings, checked, bind, Except.bind] at h
  | false =>
    simp only [rootBindings, checked, Bool.false_eq_true, ite_false, bind, Except.bind] at h
    cases mapped : names.mapM frame.binding with
    | error message => simp [mapped] at h
    | ok sources =>
      simp only [mapped] at h
      cases sourceHead : sources.head?.toExcept "empty inout" with
      | error message => simp [sourceHead] at h
      | ok source =>
        simp only [sourceHead] at h
        split at h
        · rename_i checkedNames
          have result : bindings = sources := by simpa [pure, Except.pure] using h.symm
          subst bindings
          have firstEq : source = first := Except.ok.inj (sourceHead.symm.trans head)
          subst source
          have namesEq : (frame.bindings.filter (·.root == first.root)).map (·.decl.name) = names := by
            simpa using checkedNames
          exact lists_eq_of_key (·.decl.name) frame.bindings sources _ unique
            (fun b hb => by
              obtain ⟨name, _, lookup⟩ := mapM_member frame.binding names sources mapped b hb
              exact binding_member frame name b lookup)
            (fun b hb => (List.mem_filter.mp hb).1)
            ((mapM_binding_names frame names sources mapped).trans namesEq.symm)
        · contradiction

theorem rootBindings_roots (frame : Frame) (names : List Name) (bindings : List Binding)
    (first : Binding) (unique : (frame.bindings.map (·.decl.name)).Nodup)
    (h : rootBindings frame names = .ok bindings)
    (head : bindings.head?.toExcept "empty inout" = .ok first) :
    ∀ binding ∈ bindings, binding.root = first.root := by
  rw [rootBindings_filter frame names bindings first unique h head]
  intro binding member
  simpa using (List.mem_filter.mp member).2

theorem rootBindings_cells_nodup (frame : Frame) (names : List Name) (bindings : List Binding)
    (first : Binding) (unique : (frame.bindings.map (·.decl.name)).Nodup)
    (cells : (frame.bindings.map (·.cell)).Nodup)
    (h : rootBindings frame names = .ok bindings)
    (head : bindings.head?.toExcept "empty inout" = .ok first) :
    (bindings.map (·.cell)).Nodup := by
  rw [rootBindings_filter frame names bindings first unique h head]
  exact (List.filter_sublist.map (fun b : Binding => b.cell)).nodup cells

theorem forwardBindings_declarations (bindings targets sources : List Binding) :
    (forwardBindings bindings targets sources).map (·.decl) = bindings.map (·.decl) := by
  unfold forwardBindings
  rw [List.map_map]
  apply List.map_congr_left
  intro binding _
  dsimp only [Function.comp_def]
  split
  · rfl
  · rename_i pair _
    cases pair
    rfl

theorem argument_declarations (caller : Frame) (before after : Prepared) (param : Param) (arg : CallArg)
    (h : prepareArg caller before param arg = .ok after) :
    after.callee.bindings.map (·.decl) = before.callee.bindings.map (·.decl) := by
  cases argumentTransfer caller before after param arg h with
  | value => rfl
  | inout names actuals targets sources first source target arity head unreserved unshared unsupplied typed =>
    exact forwardBindings_declarations _ targets sources
  | buffer => rfl

#print axioms rootBindings_filter
#print axioms rootBindings_cells_nodup
#print axioms argument_declarations

end Validator.Lower.FragmentV1.Simulation.Frames
