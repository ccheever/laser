import SDscan.Split.Line.Prior.ByteAt.Visits

/-! [inferred] The finite byte-at candidate is a prefix of the actual source
completion. Its return goes to its own incoming LR, even when private result
cells initially contain arbitrary bytes. No global saved-slot premise is used.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — close the actual matched callee return that a coarse CFG loses.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
local instance : Inhabited Instr := ⟨.branch false 0⟩

theorem visits_bounded (inside : Bool) : ∀ i ∈ visits inside, i < 15 := by
  cases inside <;> decide +kernel

theorem follows_fetches (run : Run 3) (indices : List Nat) (state : FragmentV1Machine.State)
    (bound : ∀ i ∈ indices, i < 15)
    (follows : Follows (run.a.imageBase+5068) indices state.machine) :
    Fetches run (indices.map atWord) state := by
  induction indices generalizing state with
  | nil =>
    intro head instruction rest split
    cases head <;> simp at split
  | cons i later ih =>
    intro head instruction rest split
    cases head with
    | nil =>
      have same := (List.cons.inj split).1
      refine ⟨1267+i,by have := bound i (by simp); omega,?_,?_⟩
      · rw [←same]
        exact at_source_pin ⟨i,bound i (by simp)⟩
      · change state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*(1267+i))
        rw [follows.1]
        rw [show 4*(1267+i) = 5068+4*i by omega,BitVec.ofNat_add,BitVec.add_assoc]
        rfl
    | cons actual head =>
      have equal := List.cons.inj split
      have same := equal.1
      subst actual
      exact ih (Word.exec (atWord i) state) (fun j member => bound j (by simp [member])) follows.2
        head instruction rest equal.2

theorem actual_path_prefix (run : Run 3) (trace : SourceTrace run) (remaining : List Arm64.Instr)
    (state : FragmentV1Machine.State) (history : History run trace remaining state)
    (pc : state.machine.pc = run.a.imageBase+5068) :
    ∃ rest, remaining = atPath (atInside state.machine)++rest := by
  have follows := path_follows (run.a.imageBase+5068) state.machine pc
    (by rw [history.facts.base]; exact run.entry.frameNoWrap)
  have fetches := follows_fetches run (visits (atInside state.machine)) state
    (visits_bounded _) follows
  rw [visit_code] at fetches
  exact fetched_prefix run trace _ remaining state history fetches

theorem at_return_pc (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList (atPath (atInside s)) s).pc = s.x 30 := by
  have head := at_head_fields s nowrap
  have six : (Lower.execList atHead s).x 6 = s.x 6 := by
    simpa +decide using head.1 6
  have finish (middle : Arm64.State) (m6 : middle.x 6 = s.x 6)
      (memory : middle.mem = atSaved s) : (Lower.execList atTail middle).pc = s.x 30 := by
    have tail := at_tail_fields middle (by rw [m6]; exact nowrap)
    rw [tail.2.2,m6,memory]
    exact readLE_writeLE s.mem (s.x 6+2808) 8 (s.x 30) (by decide)
  unfold atPath
  rw [Lower.execList_append,Lower.execList_append]
  cases inside : atInside s with
  | false =>
    simp only [inside,Bool.false_eq_true,↓reduceIte]
    have middle := at_zero_fields (Lower.execList atHead s)
    exact finish _ (middle.2.2.1.trans six) (middle.2.1.trans head.2.1)
  | true =>
    simp only [inside,↓reduceIte]
    have middle := at_read_fields (Lower.execList atHead s)
    exact finish _ (middle.2.2.1.trans six) (middle.2.1.trans head.2.1)

theorem actual_matched_return (run : Run 3) (trace : SourceTrace run) (remaining : List Arm64.Instr)
    (state : FragmentV1Machine.State) (history : History run trace remaining state)
    (pc : state.machine.pc = run.a.imageBase+5068) :
    ∃ rest, remaining = atPath (atInside state.machine)++rest ∧
      Word.Safe (atPath (atInside state.machine)) state ∧
      Word.Decodes (atPath (atInside state.machine)) state ∧
      Word.InCode (before 3).toArtifact (atPath (atInside state.machine)) state ∧
      (Word.execute (atPath (atInside state.machine)) state).machine.pc = state.machine.x 30 := by
  obtain ⟨rest,split⟩ := actual_path_prefix run trace remaining state history pc
  have safe := history.safe
  have decoded := history.decoded
  have inCode := history.inCode
  rw [split,Word.safe_append] at safe
  rw [split,Word.decodes_append] at decoded
  rw [split,Word.inCode_append] at inCode
  refine ⟨rest,split,safe.1,decoded.1,inCode.1,?_⟩
  rw [Word.execute_machine]
  exact at_return_pc state.machine (by rw [history.facts.base]; exact run.entry.frameNoWrap)

#print axioms actual_matched_return
end SDscan.Split.Line.Prior.ByteAt
