import Lz4W.Machine.Frame

/-! [inferred] Word indices are the per-step interface; stores preserve fetches.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — execute the frozen image at each reached state.
-/
namespace Lz4W.Machine
open Validator

theorem instruction_bound {j : Nat} {i : Arm64.Instr}
    (h : Image.instructions[j]? = some i) : j < Image.words.length := by
  have := List.getElem?_eq_some_iff.mp h
  have : j < Image.instructions.length := this.1
  simpa [Image.size_words, Image.size_instructions] using this

theorem image_decode {j : Nat} {i : Arm64.Instr}
    (h : Image.instructions[j]? = some i) :
    Arm64.decode (Image.words[j]'(instruction_bound h)) = some i := by
  have hd := congrArg (fun xs => xs[j]?) Image.decodes
  simpa [List.getElem?_map, List.getElem?_eq_getElem (instruction_bound h), h] using hd

theorem fetch_at {base : Addr} {s : Arm64.State} (hp : Placed base s.mem)
    (j : Nat) (hj : j < Image.words.length) (hpc : s.pc = ptr base (4*j)) :
    s.mem.readLE s.pc 4 = Image.words[j] := by
  rw [hpc]
  exact hp ⟨j,hj⟩

theorem decode_at {base : Addr} {s : Arm64.State} (hp : Placed base s.mem)
    (j : Nat) (i : Arm64.Instr) (hi : Image.instructions[j]? = some i)
    (hpc : s.pc = ptr base (4*j)) : Arm64.decode (s.mem.readLE s.pc 4) = some i := by
  rw [fetch_at hp j (instruction_bound hi) hpc]
  exact image_decode hi

/-- [inferred] Instantiate `hi` by `decide` for a concrete word, then rewrite by this lemma. -/
theorem step_at {base : Addr} {s : Arm64.State} (hp : Placed base s.mem)
    (j : Nat) (i : Arm64.Instr) (hi : Image.instructions[j]? = some i)
    (hpc : s.pc = ptr base (4*j)) : Arm64.step s = some (Arm64.exec i s) := by
  simp [Arm64.step, decode_at hp j i hi hpc]

theorem image_static_at {j : Nat} {i : Arm64.Instr}
    (hi : Image.instructions[j]? = some i) : StaticABI i := by
  have hm : i ∈ Image.instructions := List.mem_of_getElem? hi
  have := List.all_eq_true.mp image_static i hm
  exact of_decide_eq_true this

theorem safe_at {readable writable : Addr → Prop} {a : Args}
    {base ret : Addr} {entry s : Arm64.State}
    (he : Entry readable writable a base ret entry) (hp : Placed base s.mem)
    (j : Nat) (i : Arm64.Instr) (hi : Image.instructions[j]? = some i)
    (hpc : s.pc = ptr base (4*j)) (ha : AccessSafe a i s) : SafeStep a base ret s := by
  refine ⟨?_, ⟨j,instruction_bound hi⟩, hpc, i, decode_at hp j i hi hpc,
    hi, (image_static_at hi).1, ha⟩
  intro hret
  apply he.returnOutside
  rw [← hret, hpc]
  have hj := instruction_bound hi
  rw [Image.size_words] at hj
  exact contains_ptr base 1000 _ he.imageNoWrap (by omega)

theorem fetch_of_frame {readable writable : Addr → Prop} {a : Args}
    {base ret : Addr} {entry s : Arm64.State}
    (he : Entry readable writable a base ret entry) (hf : MemoryFrame a entry s)
    (j : Nat) (i : Arm64.Instr) (hi : Image.instructions[j]? = some i)
    (hpc : s.pc = ptr base (4*j)) :
    s.mem.readLE s.pc 4 = Image.words[j]'(instruction_bound hi) ∧
    Arm64.decode (s.mem.readLE s.pc 4) = some i ∧
    Arm64.step s = some (Arm64.exec i s) := by
  have hp := placed_of_frame he.imageNoWrap he.outputImageDisjoint he.placed hf
  exact ⟨fetch_at hp j _ hpc, decode_at hp j i hi hpc, step_at hp j i hi hpc⟩

theorem fetch_of_run {readable writable : Addr → Prop} {a : Args}
    {base ret : Addr} {entry s : Arm64.State} {k count : Nat}
    (he : Entry readable writable a base ret entry) (hs : RunStoresIn a entry count)
    (hk : k ≤ count) (hr : Arm64.run k entry = some s)
    (j : Nat) (i : Arm64.Instr) (hi : Image.instructions[j]? = some i)
    (hpc : s.pc = ptr base (4*j)) :
    s.mem.readLE s.pc 4 = Image.words[j]'(instruction_bound hi) ∧
    Arm64.decode (s.mem.readLE s.pc 4) = some i ∧
    Arm64.step s = some (Arm64.exec i s) := by
  apply fetch_of_frame he (run_frame hr ?_) j i hi hpc
  intro q hq t ht instr hd
  exact hs q (by omega) t ht instr hd

end Lz4W.Machine
