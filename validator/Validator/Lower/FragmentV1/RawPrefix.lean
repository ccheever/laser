import Validator.Lower.FragmentV1.RawIngress
import Validator.Lower.FragmentV1.SlotSafety
import Validator.Lower.FragmentV1.PrefixCompletion
import Validator.Lower.FragmentV1.LinearPaths

/-!
[inferred] Raw capture derives encoded execution, data safety, fetch validity,
constant SP and immutable memory from public entry facts and a static recipe
prefix. No initialized private frame byte or body StateRel is required.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — close the encoded raw-entry capture prefix.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false

theorem rawSave_length (arguments : Fin 7 → Nat) (link : Nat) :
    (rawSave arguments link).length = 18 := by
  simp [rawSave, saveSlots, rawSaveSlots, captureSlots, hostSlots]

theorem rawSave_linear (arguments : Fin 7 → Nat) (link : Nat) :
    linear (rawSave arguments link) = true := by
  simp [rawSave, saveSlots, linear, List.all_map, sequential]

theorem rawSave_bound (p : Program) (arguments : Fin 7 → Nat) (link : Nat)
    (hh : 80 ≤ p.entry.frameBytes) (ha : ∀ j, arguments j+8 ≤ p.entry.frameBytes)
    (hl : link+8 ≤ p.entry.frameBytes) :
    ∀ slot ∈ rawSaveSlots arguments link, slot.2+8 ≤ p.entry.frameBytes := by
  intro slot hm
  simp only [rawSaveSlots, List.mem_append, List.mem_singleton] at hm
  rcases hm with (hm | rfl) | hm
  · obtain ⟨j,_,rfl⟩ := List.mem_map.mp hm
    exact ha j
  · exact hl
  · obtain ⟨j,_,rfl⟩ := List.mem_map.mp hm
    have hj := j.isLt
    dsimp only
    omega

theorem raw_capture_prefix (p : Program) (image : Image) (a : EntryInput) (raw : Arm64.State)
    (arguments : Fin 7 → Nat) (link : Nat) (rest : List Arm64.Instr)
    (hcontract : InputContract p a raw.mem)
    (hentry : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (hartifact : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hp : ImagePlacement p image) (he : image.entryOffset = 0)
    (hcode : image.intentions = rawSave arguments link ++ rest)
    (hbound : ∀ slot ∈ rawSaveSlots arguments link, slot.2+8 ≤ p.entry.frameBytes)
    (hdisjoint : SlotsDisjoint (raw.x 6) (rawSaveSlots arguments link)) :
    let final := Word.execute (rawSave arguments link) (lift p a raw)
    Word.Prefix image a 18 (lift p a raw) final ∧
    (∀ slot ∈ rawSaveSlots arguments link,
      final.machine.mem.readLE (raw.x 6+BitVec.ofNat 64 slot.2) 8 = raw.x slot.1 ∧
      SlotInitialized final (raw.x 6+BitVec.ofNat 64 slot.2)) ∧
    (∀ r : Fin 31, final.machine.x r = raw.x r) := by
  have hb : raw.x 6 = a.frames := hentry.2.2.2.2.2.2.2.2
  have hs : Word.Safe (rawSave arguments link) (lift p a raw) :=
    saveSlots_safe p a _ (lift p a raw) hb (by simp [frameRegion, privateFrameRegion, lift, entryRegions])
      hartifact.frameNoWrap hbound
  have hl : Word.Located image (rawSave arguments link) (lift p a raw) := by
    apply Word.located_of_linear_prefix image _ rest _ (rawSave_linear arguments link) hcode
    simpa [he, lift] using hartifact.pc
  have hc : Word.CompatibleRegions (lift p a raw) := hcontract.2.2.2.2.2.2.2.1
  have hprefix := Word.prefix_of_path p image a (rawSave arguments link) (lift p a raw)
    hp hartifact.placed rfl rfl hc hartifact.aligned
    (by rw [← hartifact.extent]; exact hartifact.noWrap) hartifact.extent hl hs
  refine ⟨by simpa only [rawSave_length] using hprefix,
    rawSave_captures p a raw arguments link hdisjoint, ?_⟩
  intro r
  rw [Word.execute_machine]
  exact saveSlots_x _ raw r

#print axioms raw_capture_prefix
end Recipe
end Validator.Lower.FragmentV1
