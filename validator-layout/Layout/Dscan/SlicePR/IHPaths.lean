import Layout.Dscan.SlicePR.IHScan

/-! [inferred] Adapted locally from the dscan native policy traversal; its read field now retains Domain.

[inferred] Identify an instrumented helper path with the existing replay
witness. Both follow the same physical words and stop beyond the macro range.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — footprints and replay fields describe one list.
-/
namespace Layout.Dscan.SlicePR.IH
open SDscan SDscan.Split SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent.Helper
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem index_eq (base : Addr) (left right : Nat) (leftBound : left < 4359)
    (rightBound : right < 4359)
    (equal : base+BitVec.ofNat 64 (4*left) = base+BitVec.ofNat 64 (4*right)) : left = right := by
  have encoded : (BitVec.ofNat 64 (4*left) : Addr) = BitVec.ofNat 64 (4*right) := by bv_omega
  have numeric := congrArg BitVec.toNat encoded
  simp only [BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt (show 4*left < 2^64 by omega),
    Nat.mod_eq_of_lt (show 4*right < 2^64 by omega)] at numeric
  omega

theorem index_not_exit (base : Addr) (index : Nat) (bound : index < 1875) :
    base+BitVec.ofNat 64 (4*index) ≠ base+7556 := by
  intro equal
  have same := index_eq base index 1889 (by omega) (by decide) equal
  omega

theorem follows_unique (base : Addr) (left right : List Nat) (s : Arm64.State)
    (leftBounds : ∀ index ∈ left, 1832 ≤ index ∧ index < 1875)
    (rightBounds : ∀ index ∈ right, 1832 ≤ index ∧ index < 1875)
    (leftFollows : Follows atTarget base left s)
    (rightFollows : Follows atTarget base right s)
    (leftEnd : (Lower.execList (left.map atTarget) s).pc = base+7556)
    (rightEnd : (Lower.execList (right.map atTarget) s).pc = base+7556) : left = right := by
  induction left generalizing right s with
  | nil =>
    cases right with
    | nil => rfl
    | cons index rest =>
      exact False.elim (index_not_exit base index (rightBounds index (by simp)).2
        (rightFollows.1.symm.trans leftEnd))
  | cons index rest ih =>
    cases right with
    | nil =>
      exact False.elim (index_not_exit base index (leftBounds index (by simp)).2
        (leftFollows.1.symm.trans rightEnd))
    | cons other tail =>
      have same : index = other := index_eq base index other
        (by have := (leftBounds index (by simp)).2; omega)
        (by have := (rightBounds other (by simp)).2; omega)
        (leftFollows.1.symm.trans rightFollows.1)
      subst other
      exact congrArg (List.cons index) (ih tail (Arm64.exec (atTarget index) s)
        (fun i member => leftBounds i (List.mem_cons_of_mem index member))
        (fun i member => rightBounds i (List.mem_cons_of_mem index member))
        leftFollows.2 rightFollows.2 leftEnd rightEnd)

/-- [inferred] The inactive guard also pays its interior policy, without
inventing an upper bound on an arbitrary inactive cursor. -/
theorem inactive_footprints (run : Run 1) (slots : List Nat) (base : Addr)
    (s : FragmentV1Machine.State) (indices : List Nat)
    (bounds : ∀ index ∈ indices, 1832 ≤ index ∧ index < 1875)
    (follows : Follows atTarget base indices s.machine)
    (pc : s.machine.pc = base+7328)
    (final : (Word.execute (indices.map atTarget) s).machine.pc = base+7556)
    (inactive : s.machine.x 10 ≤ s.machine.x 11) :
    PolicyPath (NativeFootprint run.a slots) (indices.map atTarget) s := by
  have doneEnd : (Word.execute doneCode s).machine.pc = base+7556 := by
    rw [done_pc s inactive,pc]
    bv_omega
  have same := follows_unique base indices doneIndices s.machine bounds done_bounds follows
    (done_follows base s pc inactive)
    (by simpa only [Word.execute_machine] using final)
    (by simpa only [Word.execute_machine,doneCode] using doneEnd)
  rw [same]
  exact free_footprint run.a slots doneCode s (by decide +kernel)

end Layout.Dscan.SlicePR.IH
