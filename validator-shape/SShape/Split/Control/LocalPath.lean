import SShape.Split.Control.Follow
import SShape.Split.Control.MacroPaths
import Validator.Lower.FragmentV1.LinearPaths

/-! [inferred] Small quoted regions are connected back to the actual images
by their checked pins. No calculation over a quoted region is used until its
instruction list and actual global PCs have both been identified.
-- @ref LLP 0002.003#34-producers — connect local CFG replay and linear replacements to actual locations.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem array_lookup (code : Array Instr) (start count : Nat) (instruction : Nat → Instr)
    (pin : code.toList = (List.range count).map (fun j => instruction (start+j))) (offset : Nat) (bound : offset < count) :
    codeAt code offset = instruction (start+offset) := by
  have found := congrArg (fun xs : List Instr => xs[offset]?) pin
  simp only [Array.getElem?_toList,List.getElem?_map,List.getElem?_range,bound,↓reduceIte,Option.map_some] at found
  simpa only [codeAt,Option.getD_some] using congrArg (fun x : Option Instr => x.getD (.branch false 0)) found

 theorem follows_of_local (code : Array Instr) (start : Nat) (instruction : Nat → Instr) (base : Addr)
    (indices : List Nat) (state : FragmentV1Machine.State)
    (equal : ∀ offset ∈ indices, codeAt code offset = instruction (start+offset))
    (followed : machineFollows (codeAt code) (base+BitVec.ofNat 64 (4*start)) indices state.machine) :
    follows instruction base (indices.map (start+·)) state := by
  induction indices generalizing state with
  | nil => trivial
  | cons offset rest ih =>
    have current := equal offset (List.mem_cons_self ..)
    refine ⟨?_,?_⟩
    · rw [followed.1]
      bv_omega
    · have after : machineFollows (codeAt code) (base+BitVec.ofNat 64 (4*start)) rest
          (Word.exec (instruction (start+offset)) state).machine := by
        change machineFollows _ _ _ (Arm64.exec (instruction (start+offset)) state.machine)
        rw [←current]
        exact followed.2
      exact ih (Word.exec (instruction (start+offset)) state)
        (fun j member => equal j (List.mem_cons_of_mem offset member)) after

 theorem linear_target_located (code : Array Instr) (start count : Nat)
    (pin : code.toList = (List.range count).map (fun j => Certificate.target (start+j)))
    (limit : start+count ≤ 4359) (linear : Recipe.linear code.toList = true)
    (target : FragmentV1Machine.State)
    (pc : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*start)) :
    Word.Located shapedImage code.toList target := by
  apply Word.located_of_linear_slice shapedImage code.toList target start linear ?_ pc
  have length : code.toList.length = count := by rw [pin,List.length_map,List.length_range]
  intro offset bound
  have inside : offset < count := by omega
  have actual := Lookup.target (start+offset) (by omega)
  rw [actual,pin]
  simp [inside]

 theorem local_source_code (code : Array Instr) (start count : Nat)
    (pin : code.toList = (List.range count).map (fun j => Certificate.source (start+j)))
    (indices : List Nat) (bounds : ∀ offset ∈ indices, offset < count) :
    indices.map (codeAt code) = (indices.map (start+·)).map Certificate.source := by
  rw [List.map_map]
  apply List.map_congr_left
  intro offset member
  exact array_lookup code start count Certificate.source pin offset (bounds offset member)

end SShape.Split.Control
