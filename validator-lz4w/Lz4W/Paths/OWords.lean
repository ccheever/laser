import Lz4W.Paths.OMachine

/-! [observed] Straight-line paths through words 108–122 and 136–138.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — offset checks before either match departure.
-/
namespace Lz4W.Paths.O
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
attribute [-simp] Lower.exec_add

def inputPath : List Word := [
  (108, .addSub .x64 true false 12 1 (.shifted 0 .lsl 0)),
  (109, .addSub .x64 true true 31 12 (.imm 2)),
  (110, .branchCond 3 496)]

def offsetPath : List Word := [
  (111, .memory true .h 8 0 (.post 2)),
  (112, .addSub .x64 true false 12 2 (.shifted 4 .lsl 0)),
  (113, .addSub .x64 true true 31 8 (.shifted 12 .lsl 0)),
  (114, .condCompare .x64 true 8 (.imm 0) 9 4),
  (115, .branchCond 0 476)]

def departPath : List Word := [
  (116, .addSub .x64 true false 9 2 (.shifted 8 .lsl 0)),
  (117, .logical .x64 .orr false 5 31 (.shifted 2 .lsl 0)),
  (118, .logical .x64 .and false 7 6 (.imm 15)),
  (119, .addSub .w32 true true 31 7 (.imm 15)),
  (120, .branchCond 0 12)]

def shortPath : List Word := [
  (121, .addSub .x64 false false 7 7 (.imm 4)),
  (122, .branch false 56)]

def capacityPath : List Word := [
  (136, .addSub .x64 true false 12 3 (.shifted 2 .lsl 0)),
  (137, .addSub .x64 true true 31 7 (.shifted 12 .lsl 0)),
  (138, .branchCond 8 384)]

theorem input_listed : listed inputPath := by
  simp only [listed, inputPath, List.forall_mem_cons, List.forall_mem_nil]
  decide
theorem offset_listed : listed offsetPath := by
  simp only [listed, offsetPath, List.forall_mem_cons, List.forall_mem_nil]
  decide
theorem depart_listed : listed departPath := by
  simp only [listed, departPath, List.forall_mem_cons, List.forall_mem_nil]
  decide
theorem short_listed : listed shortPath := by
  simp only [listed, shortPath, List.forall_mem_cons, List.forall_mem_nil]
  decide
theorem capacity_listed : listed capacityPath := by
  simp only [listed, capacityPath, List.forall_mem_cons, List.forall_mem_nil]
  decide

def inputState (c : Context) (s : State) (pos : Nat) : State :=
  { s.writeX 12 (BitVec.ofNat 64 (c.args.n-pos)) with
    pc := pc c (if c.args.n-pos < 2 then 234 else 111)
    flags := cmpFlags (BitVec.ofNat 64 (c.args.n-pos)) 2 }

theorem input_execute (c : Context) (s : State) (pos : Nat)
    (hp : s.pc = pc c 108) (h0 : s.x 0 = ptr c.args.src pos)
    (h1 : s.x 1 = ptr c.args.src c.args.n) (hb : pos ≤ c.args.n)
    (hn : c.args.n < 2^64) : execute inputPath s = inputState c s pos := by
  have hrem : (BitVec.ofNat 64 (c.args.n-pos)).toNat = c.args.n-pos := by
    simp only [BitVec.toNat_ofNat]; omega
  simp (disch := decide) only [execute, Machine.execWords, inputPath, exec_sub, exec_cmpi, Lower.exec_branchCond, Machine.cmp_lo, Machine.cmp_ls, Machine.cmp_eq]
  simp +decide [inputState, Machine.cmp_lo, State.readX, State.writeX,
    hp, h0, h1, ptr_sub_ptr _ _ _ hb, hrem, Nat.mod_eq_of_lt (by omega : c.args.n-pos < 2^64)]
  split <;> simp +decide [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

theorem input_segment (c : Context) (s : State) (pos : Nat)
    (hi : Placed c.base s.mem) (hp : s.pc = pc c 108)
    (h0 : s.x 0 = ptr c.args.src pos) (h1 : s.x 1 = ptr c.args.src c.args.n)
    (hb : pos ≤ c.args.n) (hn : c.args.n < 2^64) :
    Segment c s (inputState c s pos) 3 := by
  rw [← input_execute c s pos hp h0 h1 hb hn]
  apply segment_of_checked c inputPath s input_listed hi
  simp (disch := decide) only [checked, Machine.WordsSafe, and_assoc, inputPath, exec_sub, exec_cmpi, Lower.exec_branchCond, Machine.cmp_lo, Machine.cmp_ls, Machine.cmp_eq]
  simp +decide [ AccessSafe, accesses, State.readX, State.writeX,
    hp, pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

@[simp] theorem exec_ccmp (s : State) :
    exec (.condCompare .x64 true 8 (.imm 0) 9 4) s =
      {s with
        pc := s.pc + 4
        flags := if condition s.flags 9 then cmpFlags (s.readX 8) 0 else flagsOfBits 4} := by
  rfl

def offsetState (c : Context) (s : State) (pos out off : Nat) : State :=
  { ((s.writeX 8 (BitVec.ofNat 64 off)).writeX 0 (ptr c.args.src (pos+2))).writeX 12 (BitVec.ofNat 64 out) with
    pc := pc c (if off = 0 ∨ out < off then 234 else 116)
    flags := if off ≤ out then cmpFlags (BitVec.ofNat 64 off) 0 else flagsOfBits 4 }

theorem offset_execute (c : Context) (s : State) (pos out off : Nat)
    (hp : s.pc = pc c 111) (h0 : s.x 0 = ptr c.args.src pos)
    (h2 : s.x 2 = ptr c.args.dst out) (h4 : s.x 4 = c.args.dst)
    (hout : out < 2^64) (hoff : off < 2^64)
    (hload : (s.mem.readLE (ptr c.args.src pos) 2).setWidth 64 = BitVec.ofNat 64 off) :
    execute offsetPath s = offsetState c s pos out off := by
  have hsub : ptr c.args.dst out - c.args.dst = BitVec.ofNat 64 out := by
    simpa using ptr_sub_ptr c.args.dst out 0 (by omega)
  have ho : (BitVec.ofNat 64 off).toNat = off := by simp [Nat.mod_eq_of_lt hoff]
  have hu : (BitVec.ofNat 64 out).toNat = out := by simp [Nat.mod_eq_of_lt hout]
  have hz : ((BitVec.ofNat 64 off) == (0#64)) = decide (off = 0) := by
    apply Bool.eq_iff_iff.mpr
    simp +decide [← BitVec.toNat_inj, ho]
  simp only [execute, Machine.execWords, offsetPath, exec_sub, exec_cmp, exec_ccmp, Lower.exec_branchCond, exec_memory_eq, Machine.cmp_lo, Machine.cmp_ls, Machine.cmp_eq]
  simp +decide [offsetState, Machine.cmp_ls, Machine.cmp_eq, execMemory, writeback, Size.bytes,
    State.readX, State.writeX, State.write, hp, h0, h2, h4, hsub, hload,
    ho, hu, hz, Nat.mod_eq_of_lt hoff, Nat.mod_eq_of_lt hout]
  simp +decide [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  split <;> split <;> simp_all +decide [condition, flagsOfBits, Machine.cmp_z, hz, Nat.not_lt_of_ge]

theorem offset_segment (c : Context) (s : State) (pos out off : Nat)
    (hi : Placed c.base s.mem) (hp : s.pc = pc c 111)
    (h0 : s.x 0 = ptr c.args.src pos) (h2 : s.x 2 = ptr c.args.dst out)
    (h4 : s.x 4 = c.args.dst) (hout : out < 2^64) (hoff : off < 2^64)
    (hload : (s.mem.readLE (ptr c.args.src pos) 2).setWidth 64 = BitVec.ofNat 64 off)
    (havail : pos + 2 ≤ c.args.n) :
    Segment c s (offsetState c s pos out off) 5 := by
  rw [← offset_execute c s pos out off hp h0 h2 h4 hout hoff hload]
  apply segment_of_checked c offsetPath s offset_listed hi
  have ha : AccessSafe c.args (.memory true .h 8 0 (.post 2)) s :=
    access_load_source c.args s .h 8 0 (.post 2) pos
      (by simp [State.readX, h0]) c.contract.srcNoWrap havail
  simp only [checked, Machine.WordsSafe, and_assoc, offsetPath, exec_sub, exec_cmp, exec_ccmp, Lower.exec_branchCond, exec_memory_eq, Machine.cmp_lo, Machine.cmp_ls, Machine.cmp_eq]
  simp +decide [ ha, AccessSafe, accesses, execMemory,
    writeback, State.readX, State.writeX, State.write, hp, Size.bytes,
    pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  simpa +decide [AccessSafe, accesses, State.readX, Size.bytes, ptr] using ha

@[simp] theorem exec_mov5 (s : State) :
    exec (.logical .x64 .orr false 5 31 (.shifted 2 .lsl 0)) s =
      {s.writeX 5 (s.readX 2) with pc := s.pc+4} := by
  rw [Lower.exec_logical]
  simp +decide [execLogical, State.read, State.write, State.readX, operand, shift, Width.bits]

@[simp] theorem exec_nibble (s : State) :
    exec (.logical .x64 .and false 7 6 (.imm 15)) s =
      {s.writeX 7 (s.readX 6 &&& 15) with pc := s.pc+4} := by
  rw [Lower.exec_logical]
  simp +decide [execLogical, State.read, State.write, operand, Width.bits, State.writeX]

theorem low_nibble (token : Nat) :
    BitVec.ofNat 64 token &&& (15#64) = BitVec.ofNat 64 (token % 16) := by
  change BitVec.ofNat 64 token &&& BitVec.ofNat 64 (2^4-1) = _
  rw [← BitVec.ofNat_and, Nat.and_two_pow_sub_one_eq_mod]

theorem low_nibble32 (token : Nat) :
    BitVec.ofNat 32 token &&& (15#32) = BitVec.ofNat 32 (token % 16) := by
  change BitVec.ofNat 32 token &&& BitVec.ofNat 32 (2^4-1) = _
  rw [← BitVec.ofNat_and, Nat.and_two_pow_sub_one_eq_mod]

def departState (c : Context) (s : State) (out off token : Nat) : State :=
  { ((s.writeX 9 (ptr c.args.dst (out-off))).writeX 5 (ptr c.args.dst out)).writeX 7 (BitVec.ofNat 64 (token%16)) with
    pc := pc c (if token%16 = 15 then 123 else 121)
    flags := cmpFlags (BitVec.ofNat 32 (token%16)) 15 }

theorem depart_execute (c : Context) (s : State) (out off token : Nat)
    (hp : s.pc = pc c 116) (h2 : s.x 2 = ptr c.args.dst out)
    (h8 : s.x 8 = BitVec.ofNat 64 off) (h6 : s.x 6 = BitVec.ofNat 64 token)
    (hb : off ≤ out) : execute departPath s = departState c s out off token := by
  have hz : ((BitVec.ofNat 32 (token%16)) == (15#32)) = decide (token%16 = 15) := by
    apply Bool.eq_iff_iff.mpr
    simp only [beq_iff_eq, decide_eq_true_eq, ← BitVec.toNat_inj, BitVec.toNat_ofNat]
    have : token%16 < 16 := Nat.mod_lt _ (by decide)
    omega
  simp (disch := decide) only [execute, Machine.execWords, departPath, exec_sub, exec_mov5, exec_nibble,
    exec_cmp32i, Lower.exec_branchCond, Machine.cmp_eq]
  simp +decide [departState, State.readX, State.writeX, hp, h2, h8, h6, ptr_sub _ _ _ hb,
    low_nibble, low_nibble32, hz]
  split <;> simp +decide [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

theorem depart_segment (c : Context) (s : State) (out off token : Nat)
    (hi : Placed c.base s.mem) (hp : s.pc = pc c 116)
    (h2 : s.x 2 = ptr c.args.dst out) (h8 : s.x 8 = BitVec.ofNat 64 off)
    (h6 : s.x 6 = BitVec.ofNat 64 token) (hb : off ≤ out) :
    Segment c s (departState c s out off token) 5 := by
  rw [← depart_execute c s out off token hp h2 h8 h6 hb]
  apply segment_of_checked c departPath s depart_listed hi
  simp (disch := decide) only [checked, Machine.WordsSafe, and_assoc, departPath, exec_sub, exec_mov5, exec_nibble,
    exec_cmp32i, Lower.exec_branchCond]
  simp +decide [AccessSafe, accesses, State.readX, State.writeX, hp,
    pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

@[simp] theorem exec_add4 (s : State) :
    exec (.addSub .x64 false false 7 7 (.imm 4)) s =
      {s.writeX 7 (s.readX 7 + 4) with pc := s.pc+4} := by
  rw [Lower.exec_add]
  simp +decide [execAdd, State.read, State.readX, State.write, State.writeX,
    Width.bits, operand, Lower.add_value]

def shortState (c : Context) (s : State) (nibble : Nat) : State :=
  { s.writeX 7 (BitVec.ofNat 64 (nibble+4)) with pc := pc c 136 }

theorem short_execute (c : Context) (s : State) (nibble : Nat)
    (hp : s.pc = pc c 121) (h7 : s.x 7 = BitVec.ofNat 64 nibble) :
    execute shortPath s = shortState c s nibble := by
  simp only [execute, Machine.execWords, shortPath, exec_add4, Lower.exec_branch]
  simp +decide [shortState, State.readX, State.writeX, hp, h7,
    pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

theorem short_segment (c : Context) (s : State) (nibble : Nat)
    (hi : Placed c.base s.mem) (hp : s.pc = pc c 121)
    (h7 : s.x 7 = BitVec.ofNat 64 nibble) :
    Segment c s (shortState c s nibble) 2 := by
  rw [← short_execute c s nibble hp h7]
  apply segment_of_checked c shortPath s short_listed hi
  simp only [checked, Machine.WordsSafe, and_assoc, shortPath, exec_add4, Lower.exec_branch]
  simp +decide [AccessSafe, accesses, State.readX, State.writeX, hp,
    pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

def capacityState (c : Context) (s : State) (out len : Nat) : State :=
  { s.writeX 12 (BitVec.ofNat 64 (c.args.cap-out)) with
    pc := pc c (if c.args.cap-out < len then 234 else 139)
    flags := cmpFlags (BitVec.ofNat 64 len) (BitVec.ofNat 64 (c.args.cap-out)) }

theorem capacity_execute (c : Context) (s : State) (out len : Nat)
    (hp : s.pc = pc c 136) (h2 : s.x 2 = ptr c.args.dst out)
    (h3 : s.x 3 = ptr c.args.dst c.args.cap) (h7 : s.x 7 = BitVec.ofNat 64 len)
    (hb : out ≤ c.args.cap) (hc : c.args.cap < 2^64) (hl : len < 2^64) :
    execute capacityPath s = capacityState c s out len := by
  have hrem : (BitVec.ofNat 64 (c.args.cap-out)).toNat = c.args.cap-out := by
    simp only [BitVec.toNat_ofNat]; omega
  have hlen : (BitVec.ofNat 64 len).toNat = len := by simp [Nat.mod_eq_of_lt hl]
  simp only [execute, Machine.execWords, capacityPath, exec_sub, exec_cmp, Lower.exec_branchCond, Machine.cmp_hi]
  simp +decide [capacityState, State.readX, State.writeX, hp, h2, h3, h7,
    ptr_sub_ptr _ _ _ hb, hrem, hlen, Nat.mod_eq_of_lt hl, Nat.mod_eq_of_lt (by omega : c.args.cap-out < 2^64)]
  split <;> simp +decide [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

theorem capacity_segment (c : Context) (s : State) (out len : Nat)
    (hi : Placed c.base s.mem) (hp : s.pc = pc c 136)
    (h2 : s.x 2 = ptr c.args.dst out) (h3 : s.x 3 = ptr c.args.dst c.args.cap)
    (h7 : s.x 7 = BitVec.ofNat 64 len) (hb : out ≤ c.args.cap)
    (hc : c.args.cap < 2^64) (hl : len < 2^64) :
    Segment c s (capacityState c s out len) 3 := by
  rw [← capacity_execute c s out len hp h2 h3 h7 hb hc hl]
  apply segment_of_checked c capacityPath s capacity_listed hi
  simp only [checked, Machine.WordsSafe, and_assoc, capacityPath, exec_sub, exec_cmp, Lower.exec_branchCond]
  simp +decide [AccessSafe, accesses, State.readX, State.writeX, hp,
    pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

end Lz4W.Paths.O
