import SDscan.Split.InlineIdent.Replay.FreshHomes
import SDscan.Split.InlineIdent.Replay.MemoryDefinitions
import SDscan.Split.InlineIdent.Replay.StoreMemory

/-! [inferred] Demanded homes are either carried or freshly initialized by the actual full-word store.
-- @ref LLP 0002.003#34-producers — read and write bitsets must preserve initialized ghosts at every demanded byte.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_home_definition (number : Nat) (facts : ReplayFacts number) (instruction : Instr)
    (uses definitions : List Nat) (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = instruction)
    (raw : SShape.Split.Values.hardwareEffects instruction = some (uses,definitions))
    (key : Nat) (absent : key ∉ definitions) :
    (replayRow number).definitions.testBit key = (replayMemoryExtra instruction).2.testBit key := by
  have computed := replay_hardware_effects _ instruction uses definitions helper inlineSite actual raw
  have definitionEq : (replayRow number).definitions = keyBits definitions ||| (replayMemoryExtra instruction).2 :=
    congrArg Prod.snd (Option.some.inj (facts.effects.symm.trans computed))
  have noGP : (keyBits definitions).testBit key = false := by
    rw [keyBits_bit]
    apply Bool.eq_false_iff.mpr
    intro yes
    exact absent (List.contains_iff_mem.mp yes)
  rw [definitionEq,Nat.testBit_or,noGP,Bool.false_or]

theorem replay_memory_home_flow (number next : Nat) (facts : ReplayFacts number)
    (edge : next ∈ (replayRow number).next) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = .memory load size (Recipe.reg rt) (Recipe.reg rn) mode)
    (uses definitions : List Nat)
    (raw : SShape.Split.Values.hardwareEffects (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) = some (uses,definitions))
    (offset : Nat) (member : offset ∈ replayData.homes) (needed : ReplayHomeLive (replayRow next).live offset) :
    ReplayHomeLive (replayRow number).live offset ∨
      ∃ input off, .memory load size (Recipe.reg rt) (Recipe.reg rn) mode = (Instr.memory false .x input (6#5) (.offset off)) ∧
        off.toNat ∈ replayData.homes ∧ off.toNat = offset := by
  by_cases carried : ReplayHomeLive (replayRow number).live offset
  · exact Or.inl carried
  · let key := 64+replayData.homes.findIdx (· == offset)
    have absent : key ∉ definitions := by
      intro written
      have location := (replay_memory_definitions load size rt rn mode uses definitions raw key written).2
      have := rt.isLt
      dsimp only [key] at location
      omega
    have defined : (replayRow number).definitions.testBit key = true := by
      cases value : (replayRow number).definitions.testBit key with
      | true => rfl
      | false => exact False.elim (carried (facts.carry next edge key needed value))
    rw [replay_home_definition number facts _ uses definitions helper inlineSite actual raw key absent] at defined
    exact Or.inr (replay_extra_store_home _ offset member defined)

theorem replay_load_home_carry (number next : Nat) (facts : ReplayFacts number)
    (edge : next ∈ (replayRow number).next) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = .memory true size (Recipe.reg rt) (Recipe.reg rn) mode)
    (uses definitions : List Nat)
    (raw : SShape.Split.Values.hardwareEffects (.memory true size (Recipe.reg rt) (Recipe.reg rn) mode) = some (uses,definitions)) :
    ∀ offset ∈ replayData.homes, ReplayHomeLive (replayRow next).live offset → ReplayHomeLive (replayRow number).live offset := by
  intro offset member needed
  rcases replay_memory_home_flow number next facts edge true size rt rn mode helper inlineSite actual uses definitions raw offset member needed with carried | ⟨input,off,impossible,_⟩
  · exact carried
  · have contradictory := (Instr.memory.inj impossible).1
    contradiction

theorem replay_store_home_coverage (number next : Nat) (facts : ReplayFacts number)
    (edge : next ∈ (replayRow number).next) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = .memory false size (Recipe.reg rt) (Recipe.reg rn) mode)
    (uses definitions : List Nat)
    (raw : SShape.Split.Values.hardwareEffects (.memory false size (Recipe.reg rt) (Recipe.reg rn) mode) = some (uses,definitions))
    (a : EntryInput) (source : FragmentV1Machine.State) (base : source.machine.x 6 = a.frames) :
    ∀ offset ∈ replayData.homes, ReplayHomeLive (replayRow next).live offset →
      ReplayHomeLive (replayRow number).live offset ∨ (size = .x ∧
        (Arm64.address source.machine (Recipe.reg rn) mode).1 = a.frames+BitVec.ofNat 64 offset) := by
  intro offset member needed
  rcases replay_memory_home_flow number next facts edge false size rt rn mode helper inlineSite actual uses definitions raw offset member needed with carried | ⟨input,off,store,_candidate,home⟩
  · exact Or.inl carried
  · obtain ⟨_load,width,_payload,register,address⟩ := Instr.memory.inj store
    refine Or.inr ⟨width,?_⟩
    rw [register,address]
    change source.machine.x 6+off = a.frames+BitVec.ofNat 64 offset
    rw [base,←home]
    simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq]

#print axioms replay_load_home_carry
#print axioms replay_store_home_coverage
end SDscan.Split.InlineIdent
