/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/LinearUpgrade.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.PublicSegments
import Validator.Lower.FragmentV1.LinearPaths

/-!
[inferred] A located linear recipe is forced instruction by instruction in
any located path reaching its exact execution result. Its safety can therefore
be recovered from an existing segment, then combined with independent scope.
-- @ref LLP 0002.003#34-producers — strengthen fixed recipe results without duplicating their value proofs.
-/
namespace SClean.Split.Values.Source.LinearUpgrade
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem instruction_unique (image : Image) (source : FragmentV1Machine.State) (left right : Arm64.Instr)
    (small : 4*image.intentions.length < 2^64)
    (first : ∃ index, index < image.intentions.length ∧ image.intentions[index]? = some left ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*index))
    (second : ∃ index, index < image.intentions.length ∧ image.intentions[index]? = some right ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*index)) : left = right := by
  obtain ⟨i,ib,im,ip⟩ := first
  obtain ⟨j,jb,jm,jp⟩ := second
  have addresses := ip.symm.trans jp
  have offsets : BitVec.ofNat 64 (4*i) = BitVec.ofNat 64 (4*j) := by
    exact (BitVec.add_right_inj _).mp addresses
  have numeric := congrArg BitVec.toNat offsets
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show 4*i < 2^64 by omega),
    Nat.mod_eq_of_lt (show 4*j < 2^64 by omega)] at numeric
  have same : i = j := by omega
  subst j
  exact Option.some.inj (im.symm.trans jm)

theorem safe (image : Image) (code path : List Arm64.Instr) (source : FragmentV1Machine.State)
    (smallImage : 4*image.intentions.length < 2^64) (smallCode : 4*code.length < 2^64)
    (linear : Recipe.linear code = true) (located : Word.Located image code source)
    (pathLocated : Word.Located image path source) (pathSafe : Word.Safe path source)
    (equal : Word.execute path source = Word.execute code source) : Word.Safe code source := by
  induction code generalizing path source with
  | nil => trivial
  | cons instruction rest ih =>
    have sequential : Recipe.sequential instruction = true ∧ Recipe.linear rest = true := by
      simpa only [Recipe.linear_cons,Bool.and_eq_true] using linear
    cases path with
    | nil =>
      have pc := congrArg (fun state : FragmentV1Machine.State => state.machine.pc) equal
      have advanced : (Word.execute (instruction::rest) source).machine.pc =
          source.machine.pc+BitVec.ofNat 64 (4*(instruction::rest).length) := by
        rw [Word.execute_machine,Recipe.linear_pc _ _ linear]
      rw [advanced] at pc
      change source.machine.pc = source.machine.pc+BitVec.ofNat 64 (4*(instruction::rest).length) at pc
      have zero : (0 : Addr) = BitVec.ofNat 64 (4*(instruction::rest).length) := by
        exact (BitVec.add_right_inj source.machine.pc).mp ((BitVec.add_zero _).trans pc)
      have numeric := congrArg BitVec.toNat zero
      change 0 = (4*(instruction::rest).length)%(2^64) at numeric
      rw [Nat.mod_eq_of_lt smallCode] at numeric
      simp only [List.length_cons] at numeric
      omega
    | cons head tail =>
      have same := instruction_unique image source instruction head smallImage located.1 pathLocated.1
      subst head
      exact ⟨pathSafe.1,ih tail (Word.exec instruction source) (by simp only [List.length_cons] at smallCode; omega)
        sequential.2 located.2 pathLocated.2 pathSafe.2 equal⟩

theorem segment {image : Image} {source : FragmentV1Machine.State} (code : List Arm64.Instr)
    (old : Word.Segment image source (Word.execute code source))
    (smallImage : 4*image.intentions.length < 2^64) (smallCode : 4*code.length < 2^64)
    (linear : Recipe.linear code = true) (located : Word.Located image code source)
    (frame codeBase : Addr) (scope : PublicScope.Path frame codeBase code source) :
    PublicSegments.Segment image frame codeBase source (Word.execute code source) := by
  obtain ⟨path,equal,pathLocated,pathSafe⟩ := old
  exact ⟨code,rfl,located,safe image code path source smallImage smallCode linear located pathLocated pathSafe equal.symm,scope⟩

#print axioms safe
#print axioms segment
end SClean.Split.Values.Source.LinearUpgrade
