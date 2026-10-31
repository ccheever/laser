import SDscan.Split.Line.Join

/-! [inferred] Exact scalar paths include their unsigned bound guards.
They describe the source execution being compressed by the vector scan.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain the predecessor's real branches and continuation.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def ScalarFollows (base : Addr) : List Nat → Arm64.State → Prop
  | [],_ => True
  | offset::rest,state => state.pc = base+BitVec.ofNat 64 (4*offset) ∧
    ScalarFollows base rest (exec (scalarInstruction offset) state)

theorem scalar_follows_append (base : Addr) (left right : List Nat) (state : Arm64.State) :
    ScalarFollows base (left++right) state ↔ ScalarFollows base left state ∧
      ScalarFollows base right (calculate (left.map scalarInstruction) state) := by
  induction left generalizing state with
  | nil => simp [ScalarFollows,calculate]
  | cons first rest ih => simp only [List.cons_append,ScalarFollows,List.map_cons,calculate,ih,and_assoc]

theorem scalar_end_follows (base : Addr) (state : Arm64.State) (pc : state.pc = base)
    (outside : state.x 9 ≤ state.x 13) : ScalarFollows base [0,1] state := by
  simp +decide [ScalarFollows,scalarInstruction,sourceCode,pc]

theorem scalar_body_follows (base : Addr) (state : Arm64.State) (pc : state.pc = base)
    (inside : state.x 13 < state.x 9) : ScalarFollows base [0,1,2,3,4,5] state := by
  simp +decide [ScalarFollows,scalarInstruction,sourceCode,pc,Arm64.execAdd,Arm64.State.read,
    Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,
    Arm64.operand,Arm64.shift,Arm64.condition,BitVec.add_assoc]
  simp only [BitVec.lt_def] at inside
  repeat' split
  all_goals bv_omega

theorem scalar_miss_follows (base : Addr) (state : Arm64.State) (pc : state.pc = base)
    (inside : state.x 13 < state.x 9) (absent : scalarByte state ≠ 10) :
    ScalarFollows base [0,1,2,3,4,5,6,7] state := by
  have old := scalar_body_follows base state pc inside
  change ScalarFollows base ([0,1,2,3,4,5]++[6,7]) state
  rw [scalar_follows_append]
  refine ⟨old,?_⟩
  simp only [scalarByte,descriptor] at absent
  simp +decide [ScalarFollows,scalarInstruction,sourceCode,calculate,pc,Arm64.execAdd,Arm64.State.read,
    Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,
    Arm64.operand,Arm64.shift,Arm64.condition,BitVec.add_assoc,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,Arm64.extend,read_one]
  simp only [BitVec.lt_def] at inside
  repeat' split
  all_goals bv_omega

def scalarLoopVisits : Nat → Bool → List Nat
  | 0,atEnd => if atEnd then [0,1] else [0,1,2,3,4,5]
  | steps+1,atEnd => [0,1,2,3,4,5,6,7]++scalarLoopVisits steps atEnd

theorem scalar_loop_visit_code (steps : Nat) (atEnd : Bool) :
    (scalarLoopVisits steps atEnd).map scalarInstruction = scalarLoopCode steps atEnd := by
  induction steps with
  | zero => cases atEnd <;> rfl
  | succ steps ih => simp only [scalarLoopVisits,List.map_append,ih,scalarLoopCode]; rfl

theorem scalar_loop_visits_bound (steps : Nat) (atEnd : Bool) :
    ∀ offset ∈ scalarLoopVisits steps atEnd, offset < 8 := by
  induction steps with
  | zero =>
    cases atEnd <;> intro offset member <;> simp [scalarLoopVisits] at member <;> omega
  | succ steps ih =>
    intro offset member
    rcases List.mem_append.mp member with first | rest
    · simp only [List.mem_cons,List.not_mem_nil,or_false] at first; omega
    · exact ih offset rest

theorem scalar_loop_follows (steps : Nat) (memory : Mem) (source base : Addr) (limit result : Nat)
    (limitBound : limit < 2^64) (resultBound : result ≤ limit)
    (found : ScanSpec.byteAt memory source result = 10)
    (state : Arm64.State) (start : Nat)
    (inside : start ≤ result) (count : result-start = steps)
    (before : ∀ i, start ≤ i → i < result → ScanSpec.byteAt memory source i ≠ 10)
    (bytes : state.mem = memory) (pointer : descriptor state = source)
    (cursor : state.x 13 = BitVec.ofNat 64 start) (bound : state.x 9 = BitVec.ofNat 64 limit)
    (pc : state.pc = base) : ScalarFollows base (scalarLoopVisits steps (decide (result = limit))) state := by
  induction steps generalizing state start with
  | zero =>
    have equal : start = result := by omega
    subst start
    by_cases atEnd : result = limit
    · simp only [scalarLoopVisits,atEnd,decide_true,↓reduceIte]
      apply scalar_end_follows base state pc
      rw [cursor,bound,atEnd]
      exact BitVec.le_refl _
    · simp only [scalarLoopVisits,atEnd,decide_false,↓reduceIte]
      apply scalar_body_follows base state pc
      rw [cursor,bound]
      simp only [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show result < 2^64 by omega),Nat.mod_eq_of_lt limitBound]
      omega
  | succ steps ih =>
    have less : start < result := by omega
    have actualInside : state.x 13 < state.x 9 := by
      rw [cursor,bound]
      simp only [BitVec.lt_def,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show start < 2^64 by omega),Nat.mod_eq_of_lt limitBound]
      omega
    have actualAbsent : scalarByte state ≠ 10 := by rw [scalarByte,pointer,cursor,bytes]; exact before start (Nat.le_refl _) less
    rw [scalarLoopVisits,scalar_follows_append]
    refine ⟨scalar_miss_follows base state pc actualInside actualAbsent,?_⟩
    have advance := scalar_miss state actualInside actualAbsent
    let next := calculate scalarMiss state
    have nextPointer : descriptor next = source := by
      change next.mem.readLE (next.x 6+19616) 8 = source
      rw [advance.2.2.1,advance.2.2.2.2]
      exact pointer
    have nextCursor : next.x 13 = BitVec.ofNat 64 (start+1) := by rw [advance.2.1,cursor,BitVec.ofNat_add]; rfl
    have tail := ih next (start+1) (by omega) (by omega) (fun i lo hi => before i (by omega) hi)
      (advance.2.2.1.trans bytes) nextPointer nextCursor (advance.2.2.2.1.trans bound) (advance.1.trans pc)
    exact tail

#print axioms scalar_loop_follows
end SDscan.Split.Line
