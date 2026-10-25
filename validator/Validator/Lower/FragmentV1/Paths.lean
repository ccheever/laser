import Validator.Lower.FragmentV1.Completion

/-!
[inferred] Derive fetch/decode and code-PC validity from intention membership,
actual control PCs, placement, and safe stores. Clients compose structural
paths; they do not assume a decode theorem for an entire executed block.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — every fetched word comes from the immutable placed image.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Word

/-- Offsets may jump in either direction. Paths list the actually visited
instructions, with no assumption about IR evaluation or machine refinement. -/
def Located (image : Image) : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [], _ => True
  | i :: is, s => (∃ j, j < image.intentions.length ∧ image.intentions[j]? = some i ∧
      s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*j)) ∧
    Located image is (exec i s)

theorem located_append (image : Image) (xs ys : List Arm64.Instr)
    (s : FragmentV1Machine.State) :
    Located image (xs++ys) s ↔ Located image xs s ∧ Located image ys (execute xs s) := by
  induction xs generalizing s with
  | nil => simp [Located, execute]
  | cons i xs ih => simp [Located, execute, ih, and_assoc]

theorem codePC_index (p : Program) (image : Image) (a : EntryInput)
    (hp : ImagePlacement p image) (ha : a.imageBase.toNat % 4 = 0)
    (hn : a.imageBase.toNat + 4*image.words.length ≤ 2^64)
    (j : Nat) (hj : j < image.intentions.length) :
    CodePC image.words image.codeBitmap a.imageBase (a.imageBase+BitVec.ofNat 64 (4*j)) := by
  have hcw : image.codeWords = image.intentions.length := hp.2.1
  have hlen : image.codeWords ≤ image.words.length := hp.2.2.1
  have hw : j < image.words.length := by omega
  have hval := Lower.add_toNat a.imageBase (4*j) (by omega)
  have hidx : (a.imageBase.toNat+4*j-a.imageBase.toNat)/4 = j := by omega
  refine ⟨?_, ?_, ?_⟩
  · rw [hval, Nat.add_mod, ha]
    simp
  · rw [InsideImage, hval]
    omega
  · rw [hval, hidx, hp.2.2.2.2.2.1 j hw]
    simp only [Option.some.injEq, decide_eq_true_eq]
    omega

theorem placed_exec (p : Program) (image : Image) (s : FragmentV1Machine.State)
    (i : Arm64.Instr) (hp : FragmentV1Machine.Placed image.words s.entry.input.imageBase s.machine.mem)
    (hc : CompatibleRegions s)
    (he : s.entry.regions = entryRegions p s.entry.input)
    (hn : s.entry.input.imageBase.toNat + 4*image.words.length ≤ 2^64)
    (hx : s.entry.input.imageBytes = 4*image.words.length)
    (hs : ∀ e ∈ Lower.accesses i s.machine, AccessAllowed s e) :
    FragmentV1Machine.Placed image.words s.entry.input.imageBase (exec i s).machine.mem := by
  apply placed_of_memory_frame _ _ _ _ hp
  intro j hj k hk
  apply exec_immutable i s hc hs
    ⟨"$image", .constant, s.entry.input.imageBase, s.entry.input.imageBytes, 4, false⟩
  · rw [he]
    simp [entryRegions]
  · rfl
  · change s.entry.input.imageBase.toNat ≤
        (s.entry.input.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k).toNat ∧
      (s.entry.input.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k).toNat <
        s.entry.input.imageBase.toNat+s.entry.input.imageBytes
    rw [BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat _ (4*j+k) (by omega), hx]
    omega

/-- Induction preserves placement after each actual store. Branch targets are
checked by Located and codePC_index, so all visited PCs stay in code. -/
theorem path_fetched (p : Program) (image : Image) (is : List Arm64.Instr)
    (s : FragmentV1Machine.State) (hp : ImagePlacement p image)
    (hm : FragmentV1Machine.Placed image.words s.entry.input.imageBase s.machine.mem)
    (hc : CompatibleRegions s) (he : s.entry.regions = entryRegions p s.entry.input)
    (ha : s.entry.input.imageBase.toNat % 4 = 0)
    (hn : s.entry.input.imageBase.toNat + 4*image.words.length ≤ 2^64)
    (hx : s.entry.input.imageBytes = 4*image.words.length)
    (hl : Located image is s) (hs : Safe is s) :
    Decodes is s ∧ InCode image.toArtifact is s := by
  induction is generalizing s with
  | nil => exact ⟨trivial, trivial⟩
  | cons i is ih =>
    obtain ⟨⟨j, hj, hi, hpc⟩, htail⟩ := hl
    have hw : j < image.words.length := by have := hp.2.1; have := hp.2.2.1; omega
    have hd : Arm64.decode (s.machine.mem.readLE s.machine.pc 4) = some i := by
      rw [hpc, hm j hw]
      have hdecode := hp.2.2.2.2.2.2.1 j hj
      have hi' : image.intentions[j] = i := (List.getElem?_eq_some_iff.mp hi).2
      simpa only [List.getElem!_eq_getElem?_getD, List.getElem?_eq_getElem hw, Option.getD_some, hi']
        using hdecode
    have hnext := ih (exec i s) (placed_exec p image s i hm hc he hn hx hs.1)
      hc he ha hn hx htail hs.2
    exact ⟨⟨hd, hnext.1⟩, ⟨hpc ▸ codePC_index p image s.entry.input hp ha hn j hj, hnext.2⟩⟩

theorem located_member (image : Image) (is : List Arm64.Instr)
    (s : FragmentV1Machine.State) (h : Located image is s) :
    ∀ i ∈ is, i ∈ image.intentions := by
  induction is generalizing s with
  | nil => simp
  | cons i is ih =>
    obtain ⟨⟨j, _, hj, _⟩, ht⟩ := h
    intro k hk
    rcases List.mem_cons.mp hk with rfl | hk
    · exact List.mem_of_getElem? hj
    · exact ih (exec i s) ht k hk

/-- Body completion now consumes a structural path and safety, deriving all
fetch/decode/reserved/immutable conjuncts from the fixed image guarantees. -/
theorem completion_of_located (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (is : List Arm64.Instr) (o : Observation)
    (hp : ImagePlacement p image) (h : StateRel p image a ir s)
    (hl : Located image is s) (hs : Safe is s)
    (he : (execute is s).machine.pc = s.entry.machine.x 30)
    (ho : image.machine.observation a (execute is s) = some o)
    (habi : ABIFrame s.entry.machine (execute is s).machine) :
    MachineCompletion image a s o := by
  have hn : a.imageBase.toNat+4*image.words.length ≤ 2^64 := by
    rw [← h.extent]
    exact h.artifactEntry.noWrap
  have hsnap := h.snapshot.1
  have hregions : s.entry.regions = entryRegions p s.entry.input := by
    rw [hsnap]
    exact h.snapshot.2
  have hd := path_fetched p image is s hp (by simpa only [hsnap] using h.placed)
    (compatibleRegions_of_stateRel p image a ir s h) hregions
    (by simpa only [hsnap] using h.artifactEntry.aligned)
    (by simpa only [hsnap] using hn) (by simpa only [hsnap] using h.extent) hl hs
  apply completion_of_path image a s is o hd.1 hs hd.2
    (fun i hi => hp.2.2.2.2.2.2.2.2.2.2.1 i (located_member image is s hl i hi))
    (compatibleRegions_of_stateRel p image a ir s h) hsnap he
    h.artifactEntry.returnAligned ?_ ho habi
  simpa only [hsnap, FragmentV1Machine.lift] using h.artifactEntry.returnOutside

#print axioms codePC_index
#print axioms placed_exec
#print axioms path_fetched
#print axioms completion_of_located
end Word
end Validator.Lower.FragmentV1
