import Lz4W.Paths.PSetup

/-! [inferred] Safe finite prefixes selecting and constructing the small
copy strategies. These facts consume arbitrary initialized history.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — 1/2/4 patterns and 3/5/6/7 seed.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 6000000

def dispatchWords (off : Nat) : List Nat :=
  if off = 1 then [157,158] else if off = 2 then [157,158,159,160]
  else [157,158,159,160,161,162]

def builderPC (off : Nat) : Nat :=
  if off = 1 then 188 else if off = 2 then 191 else if off = 4 then 197 else 163

theorem small_dispatch (c : Context) (s : State) (off : Nat)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 157)
    (h8 : s.x 8 = BitVec.ofNat 64 off) (ho : 0 < off ∧ off < 8) :
    let t := execWords (dispatchWords off) s
    Segment c s t (dispatchWords off).length ∧
      (dispatchWords off).length ≤ 6 ∧ t.pc = pc c (builderPC off) ∧ t.mem = s.mem ∧
      (∀ r : Fin 31, t.x r = s.x r) := by
  have offsets : off = 1 ∨ off = 2 ∨ off = 3 ∨ off = 4 ∨ off = 5 ∨ off = 6 ∨ off = 7 := by omega
  have trace : WordTrace c (dispatchWords off) s := by
    rcases offsets with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp +decide [dispatchWords, WordTrace, Machine.WordsSafe, and_assoc, hpc, h8, AccessSafe,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  refine ⟨segment_execWords c _ s hp trace, ?_, ?_, ?_, ?_⟩
  · rcases offsets with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  · rcases offsets with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp +decide [dispatchWords, execWords, Machine.execWords, builderPC, hpc, h8,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  · rcases offsets with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp +decide [dispatchWords, execWords, Machine.execWords]
  · intro r
    rcases offsets with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp +decide [dispatchWords, execWords, Machine.execWords]

def builderWords (off : Nat) : List Nat :=
  if off = 1 then [188,189,190] else if off = 2 then [191,192,193,194,195,196]
  else [197,198,199,200]

theorem builder_kept (off : Nat) (s : State) (ho : off = 1 ∨ off = 2 ∨ off = 4) :
    ∀ r : Fin 31, r.val ≠ 12 → (execWords (builderWords off) s).x r = s.x r := by
  intro r hr
  rcases ho with rfl | rfl | rfl <;>
    simp +decide [builderWords, execWords, Machine.execWords, pword, execMemory, address, writeback,
      execVecDup, execLogical, operand, shift, State.read, State.write, Width.bits,
      State.readX, State.writeX, State.writeV, hr]

theorem pattern_builder (c : Context) (s : State) (history : ByteArray) (off : Nat)
    (ho : off = 1 ∨ off = 2 ∨ off = 4) (hh : off ≤ history.size)
    (hc : history.size ≤ c.args.cap) (h : Prefix c.args.dst history off 0 s.mem)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c (builderPC off))
    (h9 : s.x 9 = ptr c.args.dst (history.size - off)) :
    let t := execWords (builderWords off) s
    Segment c s t (builderWords off).length ∧ (builderWords off).length ≤ 6 ∧
      t.pc = pc c 201 ∧ t.mem = s.mem ∧
      (∀ r : Fin 31, r.val ≠ 12 → t.x r = s.x r) ∧ Pattern history off (t.v 0) := by
  have regs := builder_kept off s ho
  rcases ho with rfl | rfl | rfl
  · have ha : AccessSafe c.args (pword 188) s := by
      apply access_memory_dst c.args s true .b 12 9 (.offset 0) (history.size - 1)
      · simpa [address, State.readX] using h9
      · exact c.contract.dstNoWrap
      · change history.size - 1 + 1 ≤ _
        omega
    have trace : WordTrace c (builderWords 1) s := by
      refine ⟨⟨by decide, hpc, ha⟩, ?_⟩
      simp +decide [builderWords, WordTrace, Machine.WordsSafe, and_assoc, pword, AccessSafe, accesses, hpc, builderPC,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    obtain ⟨vector, mem, endPC⟩ := pattern1_builder s
    refine ⟨segment_execWords c _ s hp trace, by decide, ?_, mem, regs, ?_⟩
    · simpa [builderWords, hpc, builderPC, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add] using endPC
    · intro written hw j hj
      change Showcase.lane (execWords [188,189,190] s |>.v 0) j = _
      rw [vector, h9]
      exact pattern1_model c.args.dst history s.mem hh h written j hj
  · have ha : AccessSafe c.args (pword 191) s := by
      apply access_memory_dst c.args s true .h 12 9 (.offset 0) (history.size - 2)
      · simpa [address, State.readX] using h9
      · exact c.contract.dstNoWrap
      · change history.size - 2 + 2 ≤ _
        omega
    have trace : WordTrace c (builderWords 2) s := by
      refine ⟨⟨by decide, hpc, ha⟩, ?_⟩
      simp +decide [builderWords, WordTrace, Machine.WordsSafe, and_assoc, pword, AccessSafe, accesses, hpc, builderPC,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    obtain ⟨vector, mem, endPC⟩ := pattern2_builder s
    refine ⟨segment_execWords c _ s hp trace, by decide, ?_, mem, regs, ?_⟩
    · simpa [builderWords, hpc, builderPC, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add] using endPC
    · intro written hw j hj
      change Showcase.lane (execWords [191,192,193,194,195,196] s |>.v 0) j = _
      rw [vector, h9]
      exact pattern2_model c.args.dst history s.mem hh h written j hw hj
  · have ha : AccessSafe c.args (pword 197) s := by
      apply access_memory_dst c.args s true .w 12 9 (.offset 0) (history.size - 4)
      · simpa [address, State.readX] using h9
      · exact c.contract.dstNoWrap
      · change history.size - 4 + 4 ≤ _
        omega
    have trace : WordTrace c (builderWords 4) s := by
      refine ⟨⟨by decide, hpc, ha⟩, ?_⟩
      simp +decide [builderWords, WordTrace, Machine.WordsSafe, and_assoc, pword, AccessSafe, accesses, hpc, builderPC,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
    obtain ⟨vector, mem, endPC⟩ := pattern4_builder s
    refine ⟨segment_execWords c _ s hp trace, by decide, ?_, mem, regs, ?_⟩
    · simpa [builderWords, hpc, builderPC, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add] using endPC
    · intro written hw j hj
      change Showcase.lane (execWords [197,198,199,200] s |>.v 0) j = _
      rw [vector, h9]
      exact pattern4_model c.args.dst history s.mem hh h written j hw hj

theorem seed_kept (s : State) : Kept s (execWords seedWords s) := by
  intro r h2 h9 h12 h13 h14
  simp +decide [seedWords, seedControl, execWords, Machine.execWords, pword, execMemory, address, writeback,
    execAdd, execMoveWide, operand, shift, State.read, State.write, Width.bits,
    State.readX, State.writeX, h2, h9, h12, h13, h14]

end Lz4W.Paths.P
