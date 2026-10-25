import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.StatementKeys

/-!
[inferred] Distinct structural call leaves have distinct caller/path keys.
-- @ref LLP 0002.003#34-producers — identify a suspended call by syntax rather than by local spelling or continuation head.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate

theorem statementKeys_below (caller : Name) (stmt : Stmt) (path : List Nat)
    (key : Name × List Nat) (member : key ∈ statementKeys caller path stmt) :
    key.1 = caller ∧ ∃ suffix, key.2 = path ++ suffix := by
  induction stmt generalizing path with
  | seq first second firstIH secondIH =>
    rcases List.mem_append.mp member with first | second
    · obtain ⟨name, suffix, hs⟩ := firstIH _ first
      exact ⟨name, 0 :: suffix, by simpa only [List.append_assoc, List.singleton_append] using hs⟩
    · obtain ⟨name, suffix, hs⟩ := secondIH _ second
      exact ⟨name, 1 :: suffix, by simpa only [List.append_assoc, List.singleton_append] using hs⟩
  | ite prep condition yes no prepIH yesIH noIH =>
    rcases List.mem_append.mp member with before | after
    · rcases List.mem_append.mp before with hp | hy
      · obtain ⟨name, suffix, hs⟩ := prepIH _ hp
        exact ⟨name, 0 :: suffix, by simpa only [List.append_assoc, List.singleton_append] using hs⟩
      · obtain ⟨name, suffix, hs⟩ := yesIH _ hy
        exact ⟨name, 2 :: suffix, by simpa only [List.append_assoc, List.singleton_append] using hs⟩
    · obtain ⟨name, suffix, hs⟩ := noIH _ after
      exact ⟨name, 3 :: suffix, by simpa only [List.append_assoc, List.singleton_append] using hs⟩
  | «while» prep condition annotation body prepIH bodyIH =>
    rcases List.mem_append.mp member with before | after
    · obtain ⟨name, suffix, hs⟩ := prepIH _ before
      exact ⟨name, 1 :: suffix, by simpa only [List.append_assoc, List.singleton_append] using hs⟩
    · obtain ⟨name, suffix, hs⟩ := bodyIH _ after
      exact ⟨name, 3 :: suffix, by simpa only [List.append_assoc, List.singleton_append] using hs⟩
  | call destinations name args location =>
    have same : key = (caller, path) := List.mem_singleton.mp member
    exact ⟨congrArg Prod.fst same, [], (congrArg Prod.snd same).trans (List.append_nil _).symm⟩
  | skip | assign | guard | fact | invariant | checkAccess | loadLane | storeLane |
      load | store | ret | breakLoop | continueLoop => cases member

theorem child_keys_ne (caller : Name) (path : List Nat) (i j : Nat) (different : i ≠ j)
    (left right : Stmt) (a b : Name × List Nat)
    (ha : a ∈ statementKeys caller (path++[i]) left)
    (hb : b ∈ statementKeys caller (path++[j]) right) : a ≠ b := by
  intro same
  obtain ⟨_, xs, hx⟩ := statementKeys_below caller left _ a ha
  obtain ⟨_, ys, hy⟩ := statementKeys_below caller right _ b hb
  have tails : i :: xs = j :: ys := by
    apply List.append_cancel_left (as := path)
    simpa only [List.append_assoc, List.singleton_append] using
      hx.symm.trans ((congrArg Prod.snd same).trans hy)
  exact different (List.cons.inj tails).1

theorem statementKeys_nodup (caller : Name) (stmt : Stmt) (path : List Nat) :
    (statementKeys caller path stmt).Nodup := by
  induction stmt generalizing path with
  | seq first second firstIH secondIH =>
    exact List.nodup_append.mpr ⟨firstIH _, secondIH _, (fun a ha b hb => child_keys_ne caller path 0 1 (by decide) first second a b ha hb)⟩
  | ite prep condition yes no prepIH yesIH noIH =>
    apply List.nodup_append.mpr
    refine ⟨List.nodup_append.mpr ⟨prepIH _, yesIH _, (fun a ha b hb => child_keys_ne caller path 0 2 (by decide) prep yes a b ha hb)⟩,
      noIH _, ?_⟩
    intro a ha b hb
    rcases List.mem_append.mp ha with hp | hy
    · exact child_keys_ne caller path 0 3 (by decide) prep no a b hp hb
    · exact child_keys_ne caller path 2 3 (by decide) yes no a b hy hb
  | «while» prep condition annotation body prepIH bodyIH =>
    exact List.nodup_append.mpr ⟨prepIH _, bodyIH _, (fun a ha b hb => child_keys_ne caller path 1 3 (by decide) prep body a b ha hb)⟩
  | call => simp [statementKeys]
  | skip | assign | guard | fact | invariant | checkAccess | loadLane | storeLane |
      load | store | ret | breakLoop | continueLoop => exact List.nodup_nil

end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
