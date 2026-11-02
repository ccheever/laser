import CheckCost.Contract.Bridge
import Init.Data.List.Pairwise
import Init.Data.List.Find

-- @ref LLP 0010.002#2-choices — numeric search is accepted only with a checked name.
namespace CheckCost.Contract
open Validator.Showcase.FragmentV1
set_option maxRecDepth 65536
set_option maxHeartbeats 0

@[simp] theorem error_bind {α β : Type} (e : String) (f : α → EvalM β) :
    ((Except.error e : EvalM α) >>= f) = Except.error e := rfl

def fingerprint (name : Name) : Nat :=
  name.toList.foldl (fun n c => n * 257 + c.toNat + 1) 1

structure KeyBinding where
  value : Binding
  nameKey : Nat
  rootKey : Nat
  name_sound : nameKey = fingerprint value.decl.name
  root_sound : rootKey = fingerprint value.decl.root

theorem find_refine_some {α : Type} (xs : List α) (p q : α → Bool) (b : α)
    (coarse : ∀ x, p x = true → q x = true) (h : xs.find? q = some b)
    (hb : p b = true) : xs.find? p = some b := by
  rcases List.find?_eq_some_iff_append.mp h with ⟨_, as, bs, hx, hn⟩
  apply List.find?_eq_some_iff_append.mpr
  refine ⟨hb, as, bs, hx, ?_⟩
  intro a ha
  have hq : ¬q a := by simpa using hn a ha
  have hp : ¬p a := fun hp => hq (coarse a hp)
  simpa using hp

theorem find_refine_none {α : Type} (xs : List α) (p q : α → Bool)
    (coarse : ∀ x, p x = true → q x = true) (h : xs.find? q = none) :
    xs.find? p = none := by
  apply List.find?_eq_none.mpr
  intro x hx hp
  exact (List.find?_eq_none.mp h x hx) (coarse x hp)

theorem root_some (xs : List KeyBinding) (root : Name) (key : Nat)
    (hk : key = fingerprint root) (b : KeyBinding)
    (h : xs.find? (fun x => x.rootKey == key) = some b)
    (hb : (b.value.decl.root == root) = true) :
    (xs.map KeyBinding.value).find? (fun x => x.decl.root == root) = some b.value := by
  have hc : ∀ x : KeyBinding, (x.value.decl.root == root) = true →
      (x.rootKey == key) = true := by
    intro x hx
    have e : x.value.decl.root = root := by simpa using hx
    exact beq_iff_eq.mpr ((x.root_sound.trans (congrArg fingerprint e)).trans hk.symm)
  have hs := find_refine_some xs (fun x => x.value.decl.root == root) _ b hc h hb
  simpa only [List.find?_map, Function.comp_def, hs, Option.map_some]

theorem root_none (xs : List KeyBinding) (root : Name) (key : Nat)
    (hk : key = fingerprint root) (h : xs.find? (fun x => x.rootKey == key) = none) :
    (xs.map KeyBinding.value).find? (fun x => x.decl.root == root) = none := by
  have hc : ∀ x : KeyBinding, (x.value.decl.root == root) = true →
      (x.rootKey == key) = true := by
    intro x hx
    have e : x.value.decl.root = root := by simpa using hx
    exact beq_iff_eq.mpr ((x.root_sound.trans (congrArg fingerprint e)).trans hk.symm)
  have hs := find_refine_none xs (fun x => x.value.decl.root == root) _ hc h
  simpa only [List.find?_map, Function.comp_def, hs, Option.map_none]

def localCell (input : KeyBinding) : Local × Nat := (input.value.decl, input.value.cell)

def keyedStep (xs : List KeyBinding) (input : KeyBinding) : EvalM (List KeyBinding) := do
  let d := input.value.decl
  let i := input.value.cell
  let root ← match xs.find? (fun x => x.rootKey == input.rootKey) with
    | none => pure i
    | some b => if b.value.decl.root == d.root then pure b.value.root else throw "key collision"
  pure (xs ++ [⟨⟨d, i, root⟩, input.nameKey, input.rootKey, input.name_sound, input.root_sound⟩])

theorem keyedStep_sound (xs : List KeyBinding) (input : KeyBinding) (out : List KeyBinding)
    (h : keyedStep xs input = .ok out) :
    bindingStep (xs.map KeyBinding.value) (localCell input) = out.map KeyBinding.value := by
  unfold keyedStep at h
  cases he : xs.find? (fun x => x.rootKey == input.rootKey) with
  | none =>
    simp [he] at h
    subst out
    simp [bindingStep, localCell, root_none xs input.value.decl.root input.rootKey input.root_sound he, List.map_append]
  | some b =>
    cases hr : b.value.decl.root == input.value.decl.root with
    | false => simp [he, hr] at h
    | true =>
      simp [he, hr] at h
      subst out
      simp [bindingStep, localCell, root_some xs input.value.decl.root input.rootKey input.root_sound b he hr, List.map_append]

theorem keyedFold_sound (ds : List KeyBinding) (xs out : List KeyBinding)
    (h : ds.foldlM keyedStep xs = .ok out) :
    (ds.map localCell).foldl bindingStep (xs.map KeyBinding.value) = out.map KeyBinding.value := by
  induction ds generalizing xs out with
  | nil => simpa using congrArg (List.map KeyBinding.value) (Except.ok.inj h)
  | cons input ds ih =>
    cases he : keyedStep xs input with
    | error e => simp [List.foldlM_cons, he] at h
    | ok ys =>
      rw [List.map_cons, List.foldl_cons, keyedStep_sound xs input ys he]
      exact ih ys out (by simpa [List.foldlM_cons, he] using h)

theorem keyedCut (ds tail : List (Local × Nat)) (hints xs out : List KeyBinding)
    (he : ds = hints.map localCell) (h : hints.foldlM keyedStep xs = .ok out) :
    (ds ++ tail).foldl bindingStep (xs.map KeyBinding.value) =
      tail.foldl bindingStep (out.map KeyBinding.value) := by
  rw [he, List.foldl_append, keyedFold_sound hints xs out h]

theorem erase_of_nodup (names : List Name) (h : names.Nodup) : names.eraseDups = names := by
  induction names with
  | nil => rfl
  | cons a names ih =>
    have hn := List.nodup_cons.mp h
    rw [List.eraseDups_cons]
    have hf : names.filter (fun b => !b == a) = names := by
      apply List.filter_eq_self.mpr
      intro b hb
      have ne : b ≠ a := fun e => hn.1 (e ▸ hb)
      simp [ne]
    rw [hf, ih hn.2]

theorem distinct_of_nodup (names : List Name) (h : names.Nodup) : distinct names = true := by
  unfold distinct
  rw [erase_of_nodup names h]
  simp


theorem nodup_append_checks (xs ys : List Nat) (hx : xs.Nodup) (hy : ys.Nodup)
    (hc : (xs.all fun a => ys.all (fun b => a != b)) = true) : (xs ++ ys).Nodup := by
  apply List.nodup_append.mpr
  refine ⟨hx, hy, ?_⟩
  intro a ha b hb he
  have hn := List.all_eq_true.mp (List.all_eq_true.mp hc a ha) b hb
  simpa [he] using hn

theorem key_names_nodup (xs : List KeyBinding) (h : (xs.map (·.nameKey)).Nodup) :
    (xs.map (fun x => x.value.decl.name)).Nodup := by
  apply List.pairwise_map.mpr
  apply (List.pairwise_map.mp h).imp
  intro a b hn he
  exact hn (a.name_sound.trans ((congrArg fingerprint he).trans b.name_sound.symm))

theorem names_distinct_keyed (names : List Name) (xs : List KeyBinding)
    (he : names = xs.map (fun x => x.value.decl.name))
    (hn : (xs.map (·.nameKey)).Nodup) : distinct names = true := by
  rw [he]
  exact distinct_of_nodup _ (key_names_nodup xs hn)

theorem binding_by_key (f : Frame) (xs : List KeyBinding)
    (he : f.bindings = xs.map KeyBinding.value) (b : KeyBinding)
    (hf : xs.find? (fun x => x.nameKey == b.nameKey) = some b) :
    f.binding b.value.decl.name = .ok b.value := by
  have hc : ∀ x : KeyBinding, (x.value.decl.name == b.value.decl.name) = true →
      (x.nameKey == b.nameKey) = true := by
    intro x hx
    have e : x.value.decl.name = b.value.decl.name := by simpa using hx
    exact beq_iff_eq.mpr (x.name_sound.trans ((congrArg fingerprint e).trans b.name_sound.symm))
  have hs := find_refine_some xs (fun x => x.value.decl.name == b.value.decl.name) _ b hc hf (by simp)
  simp only [Frame.binding, he, List.find?_map, Function.comp_def, hs, Option.map_some, Option.toExcept]

end CheckCost.Contract
