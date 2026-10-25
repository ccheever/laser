import S4Homes.R4.ReturnJump
import Validator.Lower.FragmentV1.Simulation.Boundary.EgressLocation

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/EgressLocation.lean`; S3 source stays unchanged.
[inferred] Egress reloads fall through the checked slice; the final RET only
needs its own actual location. No fallthrough claim is made for that RET.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — locate the compact egress including its external return.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Certificate Recipe
open Simulation.Boundary
set_option Elab.async false
attribute [local irreducible] Word.execute Lower.execList

theorem codeSlice_located_last (image : Image) (a : EntryInput) (ir : Config) (p : Program)
    (code : List Arm64.Instr) (last : Arm64.Instr) (start : Nat) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (h : CodeSlice image (code++[last]) start)
    (linear : Recipe.linear code = true) (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    Word.Located image (code++[last]) s := by
  obtain ⟨control,relation⟩ := data
  have snap : s.entry.input = a := relation.snapshot.1
  have aligned : 4*(start/4) = start := Nat.mul_div_cancel' (Nat.dvd_of_mod_eq_zero h.1)
  apply (Word.located_append image code [last] s).mpr
  constructor
  · apply Word.located_of_linear_slice image code s (start/4) linear
    · intro j hj
      have hh := codeSlice_get image (code++[last]) start h j (by simp; omega)
      simpa only [List.getElem?_append_left hj] using hh
    · rw [snap,aligned]
      exact pc
  · have hh := codeSlice_get image (code++[last]) start h code.length (by simp)
    have get : image.intentions[start/4+code.length]? = some last := by simpa using hh
    refine ⟨⟨start/4+code.length,(List.getElem?_eq_some_iff.mp get).1,get,?_⟩,trivial⟩
    rw [Word.execute_machine,linear_pc code s.machine linear,pc,Word.execute_entry,snap]
    rw [Nat.mul_add,aligned,BitVec.ofNat_add,BitVec.add_assoc]

theorem egress_located (image : Image) (p : Program) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (results : Fin 3 → Nat) (link start : Nat) (slice : CodeSlice image (egress results link) start)
    (pc : s.machine.pc = a.imageBase+BitVec.ofNat 64 start) :
    Word.Located image (egress results link) s :=
  codeSlice_located_last image a ir p (reload (exitSlots results link)) (.branchReg 30 true) start s data slice
    (reload_linear _) pc

#print axioms egress_located
end Validator.Lower.FragmentV1.S4Homes.R4
