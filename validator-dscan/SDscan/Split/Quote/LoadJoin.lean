import SDscan.Split.Quote.CommonRecovery
import SDscan.Split.Quote.Join

/-! [inferred] The last scalar byte-load prefix and the vector hit suffix
join with equal live registers once their selected byte and cursor agree.
The two memories may have different immutable instruction bytes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the delimiter and flags on the actual hit join.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem load_join (s t : Arm64.State) (distance : Addr)
    (stack : s.sp = t.sp)
    (pc : s.pc+32 = t.pc+BitVec.ofInt 64 (-2940))
    (cursor : s.x 11 = t.x 11+distance)
    (pointer : sourcePointer s = t.x 1)
    (byte : sourceByte s = (t.mem (t.x 1+(t.x 11+distance))).setWidth 64)
    (shared : ∀ r : Fin 31, r.val ∉ [0,1,4,8,11,22] → s.x r = t.x r)
    (vectors : ∀ r : Fin 32, 6 ≤ r.val → s.v r = t.v r) :
    RegisterAgree 0 (afterOne s) (joined t distance) := by
  apply register_zero
  · exact pc
  · exact stack
  · change quoteFlags (sourceByte s) 34 = quoteFlags _ 34
    rw [byte]
  · intro r notEight
    have cases : r.val = 0 ∨ r.val = 1 ∨ r.val = 4 ∨ r.val = 11 ∨ r.val = 22 ∨
        r.val ∉ [0,1,4,8,11,22] := by simp; omega
    rcases cases with h | h | h | h | h | h
    · have eq : r = 0 := Fin.ext h
      subst r
      simp [afterOne,joined,Arm64.State.writeX,h,cursor]
    · have eq : r = 1 := Fin.ext h
      subst r
      simp [afterOne,joined,Arm64.State.writeX,h,pointer]
    · have eq : r = 4 := Fin.ext h
      subst r
      simp [afterOne,joined,Arm64.State.writeX,h,byte]
    · have eq : r = 11 := Fin.ext h
      subst r
      simp [afterOne,joined,Arm64.State.writeX,h,cursor]
    · have eq : r = 22 := Fin.ext h
      subst r
      simp [afterOne,joined,Arm64.State.writeX,h,byte]
    · have z : r ≠ 0 := by intro eq; have := congrArg Fin.val eq; simp_all
      have one : r.val ≠ 1 := by simp_all
      have four : r.val ≠ 4 := by simp_all
      have eleven : r.val ≠ 11 := by simp_all
      have twentyTwo : r.val ≠ 22 := by simp_all
      simpa [afterOne,joined,Arm64.State.writeX,z,one,four,eleven,twentyTwo] using shared r h
  · exact vectors

#print axioms load_join
end SDscan.Split.Quote
