import SDscan.Split.Line.Startup.Edges

-- @ref LLP 0002.003#34-producers — derive the initial line-base zero and rule out the exit edge for nonempty input.
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def Zero (i : Nat) (source : FragmentV1Machine.State) : Prop := 47 ≤ i → lineBase source.machine = 0

theorem line_memory_frame (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (bound : sourceIndex run source < 76) (lower : 47 ≤ sourceIndex run source)
    (held : Holds run.a (row (sourceIndex run source)) source.machine) :
    (Word.exec instruction source).machine.mem.readLE (run.a.frames+19008) 8 = source.machine.mem.readLE (run.a.frames+19008) 8 := by
  have current := history.position
  have form := context_form instruction (source_context _ current.1 instruction current.2.1).2
  have shape := context_data_shape instruction form
  cases shape with
  | free _ checked => rw [show (Word.exec instruction source).machine.mem = source.machine.mem from
      no_stores_memory instruction source.machine (data_free_effects instruction checked source.machine).2]
  | memory load size rt rn mode plain =>
    cases load with
    | true => rw [show (Word.exec (.memory true size rt rn mode) source).machine.mem = source.machine.mem from
        no_stores_memory _ source.machine rfl]
    | false =>
      by_cases frame : rn = 6
      · subst rn
        have classification := source_frame_class _ current.1 _ current.2.1
        cases mode with
        | offset off =>
          have shape := of_decide_eq_true (Bool.and_eq_true_iff.mp classification).1
          have width := shape.1
          subst size
          have noWrite := List.all_eq_true.mp line_frames_checked _ (List.mem_range.mpr bound)
          simp only [frameLineCheck,lower,↓reduceIte,current.2.1] at noWrite
          have different : off.toNat ≠ 19008 := by
            intro same
            have encoded : off = 19008#64 := BitVec.eq_of_toNat_eq same
            exact (of_decide_eq_true noWrite) encoded
          exact direct_other run source history.facts.base rt off shape.2.1 shape.2.2 19008 (by decide) (by decide) different
        | reg rm ext amount | pre off | post off => contradiction
      · have outside := indirect_outside run _ bound source.machine held size rt rn mode current.2.1 frame [19008]
          (by intro offset member; cases List.mem_singleton.mp member; decide)
        have stores : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (.memory false size rt rn mode) source.machine →
            SPromote.Scope.Outside run.a.frames [19008] address bytes := by
          intro address bytes member
          change (address,bytes) ∈ [((Arm64.address source.machine rn mode).1,size.bytes)] at member
          have same := List.mem_singleton.mp member
          have addressEq : address = (Arm64.address source.machine rn mode).1 := congrArg Prod.fst same
          have bytesEq : bytes = size.bytes := congrArg Prod.snd same
          rw [addressEq,bytesEq]
          exact outside
        exact protected_word run.a.frames [19008] _ source stores 19008 (by simp)

theorem zero_step (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (bound : sourceIndex run source < 76) (held : Holds run.a (row (sourceIndex run source)) source.machine)
    (j : Nat) (edge : j ∈ next (sourceIndex run source) instruction) (zero : Zero (sourceIndex run source) source) :
    Zero j (Word.exec instruction source) := by
  intro lower
  have current := history.position
  have cross := List.all_eq_true.mp cross_checked _ (List.mem_range.mpr bound)
  simp only [crossCheck,current.2.1] at cross
  have previous : 46 ≤ sourceIndex run source := by
    have fact := List.all_eq_true.mp cross j edge
    simpa only [lower,decide_true,Bool.not_true,Bool.false_or,decide_eq_true_eq] using fact
  by_cases later : 47 ≤ sourceIndex run source
  · unfold lineBase
    rw [history.next.facts.base,line_memory_frame run trace instruction rest source history bound later held]
    have before := zero later
    unfold lineBase at before
    rw [history.facts.base] at before
    exact before
  · have position : sourceIndex run source = 46 := by omega
    have actual := current.2.1
    rw [position,zero_store_pin] at actual
    have same := Option.some.inj actual
    subst instruction
    rw [position] at held
    have valueZero := held 0 (by decide) 3
    rw [line_zero_mask] at valueZero
    have valueZero : source.machine.x 0 = 0 := valueZero rfl
    unfold lineBase
    rw [history.next.facts.base]
    change (Arm64.exec (.memory false .x 0 6 (.offset 19008)) source.machine).mem.readLE (run.a.frames+19008) 8 = 0
    exact (root_home_store run.a source.machine 0 19008 history.facts.base).trans
      (by simpa +decide [State.readX] using valueZero)

theorem guard_successor (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (position : sourceIndex run source = 70) (positive : 0 < run.a.n)
    (roots : RootHolds run.a (rootRow 70) source.machine) (cursor : CursorPhi 70 source.machine)
    (zero : lineBase source.machine = 0) : sourceIndex run (Word.exec instruction source) = 71 := by
  have length := roots 9 (by decide) 0
  rw [length_at_guard] at length
  have length : source.machine.x 9 = BitVec.ofNat 64 run.a.n := length rfl
  have nBound : run.a.n < 2^64 := by have h : run.a.n ≤ 16777214 := run.contract.1; omega
  have nonzero : ¬source.machine.x 9 ≤ (0#64) := by
    rw [length]
    simp only [BitVec.le_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt nBound]
    omega
  have carry := cursor
  change source.machine.flags.c = decide (source.machine.x 9 ≤ lineBase source.machine) at carry
  rw [zero] at carry
  have carry : source.machine.flags.c = false := carry.trans (decide_eq_false_iff_not.mpr nonzero)
  have actual := history.position.2.1
  rw [position,guard_pin] at actual
  have same := Option.some.inj actual
  subst instruction
  have pc := history.position.2.2
  rw [position] at pc
  apply source_index_pc run _ 71 (by decide)
  change (Arm64.exec (.branchCond 2 3392) source.machine).pc = _
  simp +decide [Lower.exec_branchCond,Arm64.condition,carry,pc,BitVec.add_assoc]

#print axioms zero_step
#print axioms guard_successor
end SDscan.Split.Line.Startup
