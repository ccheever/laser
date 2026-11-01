import Layout.Dscan.SliceT.Static
import SDscan.Split.Line.WordGet

/-! [inferred] The environment follows executed instructions exactly. Its only
non-entry value lasts from the threshold ADR through the dead-x1 join.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — preserve actual histories without coercing tags at joins.
-/
namespace Layout.Dscan.SliceT
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

abbrev MState := FragmentV1Machine.State

def history (initial : MState) : Nat → AddressUse.Env
  | 0 => entryEnv
  | k+1 =>
    match FragmentV1Machine.run k initial with
    | none => history initial k
    | some s => match decode (s.machine.mem.readLE s.machine.pc 4) with
      | none => history initial k
      | some i => siteAfter (history initial k) i

theorem history_after (initial s : MState) (k : Nat) (i : Instr)
    (reached : FragmentV1Machine.run k initial = some s)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i) :
    history initial (k+1) = siteAfter (history initial k) i := by
  simp only [history,reached,decoded]

def HistoryAt (base : Addr) (env : AddressUse.Env) (s : MState) : Prop :=
  env = entryEnv ∨ env = poolEnv ∧
    (s.machine.pc = base+9352 ∨ s.machine.pc = base+9356 ∨ s.machine.pc = base+9360)

theorem decode_at {c : Candidate} {e : Entry c} (p : Pairing e) (run : OldExecution p)
    (k : Nat) (within : k ≤ run.fuel) (s : MState)
    (reached : FragmentV1Machine.run k p.initial = some s)
    (word : Nat) (bound : word < 4423)
    (pc : s.machine.pc = p.a.imageBase+BitVec.ofNat 64 (4*word)) :
    decode (s.machine.mem.readLE s.machine.pc 4) =
      decode (SDscan.WordTransport.wordAt 4 word) := by
  have placed := SafetyFrames.placed_prefix_of_entry lexerS3 oldImage.toArtifact p.a p.memory
    p.initial s p.contract p.artifact run.fuel k within run.dataSafe reached
  have words : word < oldImage.words.length := by
    change word < (SDscan.imageAt 4).words.length
    rw [SDscan.word_count]
    omega
  rw [pc,placed word words]
  have getter := SDscan.Split.Line.word_getter 4 word (by omega)
  change oldImage.words[word]! = SDscan.WordTransport.wordAt 4 word at getter
  rw [getElem!_pos oldImage.words word words] at getter
  exact congrArg decode getter

theorem current_word {c : Candidate} {e : Entry c} (p : Pairing e)
    (run : OldExecution p) (checkedCandidate : check c = true)
    (k : Nat) (before : k < run.fuel) (s : MState)
    (reached : FragmentV1Machine.run k p.initial = some s) (i : Instr)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i) :
    ∃ word, word < 4423 ∧ s.machine.pc = p.a.imageBase+BitVec.ofNat 64 (4*word) ∧
      decode (SDscan.WordTransport.wordAt 4 word) = some i := by
  obtain ⟨offset,small,aligned,pc⟩ := run.code_offset checkedCandidate k before s reached
  have oldCode : c.map.oldCodeWords = 4423 := by
    simp only [check,Bool.and_eq_true,beq_iff_eq] at checkedCandidate
    exact checkedCandidate.1.1.1
  rw [oldCode] at small
  have equal : offset = 4*(offset/4) := by omega
  have coord : s.machine.pc = p.a.imageBase+BitVec.ofNat 64 (4*(offset/4)) := by
    simpa only [←equal] using pc
  refine ⟨offset/4,by omega,coord,?_⟩
  rw [←decode_at p run k (by omega) s reached (offset/4) (by omega) coord]
  exact decoded

theorem pool_load :
    siteCheck poolEnv (.memory true .b 10 1 (.reg 9 .uxtx 0)) = true ∧
    siteAfter poolEnv (.memory true .b 10 1 (.reg 9 .uxtx 0)) = poolEnv := by
  constructor
  · decide +kernel
  · apply sameEnv_sound; decide +kernel

theorem pool_jump : siteCheck poolEnv (.branch false 4) = true ∧
    siteAfter poolEnv (.branch false 4) = poolEnv := by
  constructor
  · decide +kernel
  · apply sameEnv_sound; decide +kernel

theorem pool_reset : siteCheck poolEnv (.moveWide .x64 .movz 1 48 0) = true ∧
    siteAfter poolEnv (.moveWide .x64 .movz 1 48 0) = entryEnv := by
  constructor
  · decide +kernel
  · apply sameEnv_sound; decide +kernel

theorem advance_history {c : Candidate} {e : Entry c} (p : Pairing e)
    (run : OldExecution p) (checkedCandidate : check c = true)
    (k : Nat) (before : k < run.fuel) (s : MState)
    (reached : FragmentV1Machine.run k p.initial = some s) (i : Instr)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i)
    (env : AddressUse.Env) (held : HistoryAt p.a.imageBase env s) :
    siteCheck env i = true ∧ HistoryAt p.a.imageBase (siteAfter env i) (Word.exec i s) := by
  rcases held with rfl | ⟨rfl,pc | pc | pc⟩
  · obtain ⟨word,bound,pc,wordDecoded⟩ := current_word p run checkedCandidate k before s reached i decoded
    obtain ⟨accepted,after⟩ := base_checked word bound i wordDecoded
    refine ⟨accepted,?_⟩
    rw [after]
    by_cases atAdr : word = 2337
    · subst word
      simp only [ite_true]
      have same : i = .adr false 1 14760 := Option.some.inj (wordDecoded.symm.trans adr_pin)
      subst i
      right
      refine ⟨rfl,Or.inl ?_⟩
      change s.machine.pc+4 = p.a.imageBase+9352
      rw [pc]
      simp only [BitVec.add_assoc]
      rfl
    · simp only [atAdr,ite_false]
      exact Or.inl rfl
  · have actual : i = .memory true .b 10 1 (.reg 9 .uxtx 0) := by
      have pin := decode_at p run k (by omega) s reached 2338 (by omega) pc
      rw [load_pin] at pin
      exact Option.some.inj (decoded.symm.trans pin)
    subst i
    refine ⟨pool_load.1,Or.inr ⟨pool_load.2,Or.inr (Or.inl ?_)⟩⟩
    change s.machine.pc+4 = p.a.imageBase+9356
    rw [pc,BitVec.add_assoc]
    rfl
  · have actual : i = .branch false 4 := by
      have pin := decode_at p run k (by omega) s reached 2339 (by omega) pc
      rw [jump_pin] at pin
      exact Option.some.inj (decoded.symm.trans pin)
    subst i
    refine ⟨pool_jump.1,Or.inr ⟨pool_jump.2,Or.inr (Or.inr ?_)⟩⟩
    change s.machine.pc+4 = p.a.imageBase+9360
    rw [pc,BitVec.add_assoc]
    rfl
  · have actual : i = .moveWide .x64 .movz 1 48 0 := by
      have pin := decode_at p run k (by omega) s reached 2340 (by omega) pc
      rw [reset_pin] at pin
      exact Option.some.inj (decoded.symm.trans pin)
    subst i
    exact ⟨pool_reset.1,Or.inl pool_reset.2⟩

#print axioms advance_history
end Layout.Dscan.SliceT
