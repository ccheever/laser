import Lz4W.Paths.RFinal

-- @ref LLP 0010.002#2-choices — reuse Image.decoded_eq without changing statements.

/-! [observed] Scalar execution facts for words 236–242. These helpers are
local to R so shared Machine files remain frozen.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — strict ending guards.
-/
namespace Lz4W.Paths.R
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 200000
set_option backward.isDefEq.respectTransparency false

def endCmp : Instr := .addSub .x64 true true 31 5 (.shifted 4 .lsl 0)
def endBranch : Instr := .branchCond 0 24
def litCmp : Instr := .addSub .x64 true true 31 7 (.imm 5)
def litBranch : Instr := .branchCond 3 (BitVec.ofInt 64 (-20))
def distSub : Instr := .addSub .x64 true false 12 2 (.shifted 5 .lsl 0)
def distCmp : Instr := .addSub .x64 true true 31 12 (.imm 12)
def distBranch : Instr := .branchCond 3 (BitVec.ofInt 64 (-32))

theorem end_cmp_word : Image.instructions[236]? = some endCmp := by
  rw [Image.lookup_eq]
  rfl
theorem end_branch_word : Image.instructions[237]? = some endBranch := by
  rw [Image.lookup_eq]
  rfl
theorem lit_cmp_word : Image.instructions[238]? = some litCmp := by
  rw [Image.lookup_eq]
  rfl
theorem lit_branch_word : Image.instructions[239]? = some litBranch := by
  rw [Image.lookup_eq]
  rfl
theorem dist_sub_word : Image.instructions[240]? = some distSub := by
  rw [Image.lookup_eq]
  rfl
theorem dist_cmp_word : Image.instructions[241]? = some distCmp := by
  rw [Image.lookup_eq]
  rfl
theorem dist_branch_word : Image.instructions[242]? = some distBranch := by
  rw [Image.lookup_eq]
  rfl

theorem end_cmp_exec (s : State) : exec endCmp s =
    {s with flags := (addWithCarry (s.x 5) (~~~s.x 4) true).2, pc := s.pc + 4} := by
  simp [endCmp, execAdd, operand, shift, State.read, State.write,
    Width.bits, State.readX, State.writeX, BitVec.shiftLeft_zero]

theorem lit_cmp_exec (s : State) : exec litCmp s =
    {s with flags := (addWithCarry (s.x 7) (~~~5) true).2, pc := s.pc + 4} := by
  simp [litCmp, execAdd, operand, State.read, State.write,
    Width.bits, State.readX, State.writeX]

theorem dist_sub_exec (s : State) : exec distSub s =
    {s.writeX 12 (s.x 2 - s.x 5) with pc := s.pc + 4} := by
  simp [distSub, execAdd, operand, shift, State.read, State.write,
    Width.bits, State.readX, BitVec.shiftLeft_zero, Lower.sub_value]

theorem dist_cmp_exec (s : State) : exec distCmp s =
    {s with flags := (addWithCarry (s.x 12) (~~~12) true).2, pc := s.pc + 4} := by
  simp [distCmp, execAdd, operand, State.read, State.write,
    Width.bits, State.readX, State.writeX]

/-- [observed] A scalar branch's byte displacement is checked independently
of the code base, including negative displacements. -/
theorem pc_displace (c : Context) (j k : Nat) (delta : Addr)
    (h : BitVec.ofNat 64 (4*j) + delta = BitVec.ofNat 64 (4*k)) :
    pc c j + delta = pc c k := by
  simpa only [pc, ptr, BitVec.add_assoc] using congrArg (c.base + ·) h

def afterEnd (s : State) : State := exec endBranch (exec endCmp s)
def afterLit (s : State) : State := exec litBranch (exec litCmp (afterEnd s))
def afterDist (s : State) : State :=
  exec distBranch (exec distCmp (exec distSub (afterLit s)))

theorem exec_mem_of_no_stores (i : Instr) (s : State)
    (h : Conformance.stores i s = []) : (exec i s).mem = s.mem := by
  funext p
  apply Conformance.exec_frame
  intro q n hm
  rw [h] at hm
  cases hm

theorem after_end_mem (s : State) : (afterEnd s).mem = s.mem := by
  rw [afterEnd, end_cmp_exec]
  rfl
theorem after_end_x (s : State) : (afterEnd s).x = s.x := by
  rw [afterEnd, end_cmp_exec]
  rfl
theorem after_lit_mem (s : State) : (afterLit s).mem = s.mem := by
  rw [afterLit, lit_cmp_exec]
  exact after_end_mem s
theorem after_lit_x (s : State) : (afterLit s).x = s.x := by
  rw [afterLit, lit_cmp_exec]
  exact after_end_x s
theorem after_dist_mem (s : State) : (afterDist s).mem = s.mem := by
  unfold afterDist
  rw [exec_mem_of_no_stores distBranch _ rfl,
    exec_mem_of_no_stores distCmp _ rfl,
    exec_mem_of_no_stores distSub _ rfl, after_lit_mem]
theorem after_dist_x (s : State) (r : Fin 31) (hr : r ≠ 12) :
    (afterDist s).x r = s.x r := by
  have hval : r.val ≠ 12 := by intro he; apply hr; exact Fin.ext he
  rw [afterDist, dist_sub_exec, dist_cmp_exec]
  simp [distBranch, exec,
    State.writeX, hval, after_lit_x]

theorem after_end_pc (c : Context) (s : State) (hp : s.pc = pc c 236) :
    (afterEnd s).pc = if s.x 5 = s.x 4 then pc c 243 else pc c 238 := by
  have h237 : s.pc + 4 = pc c 237 := hp ▸ pc_displace c 236 237 4 (by decide)
  rw [afterEnd, end_cmp_exec]
  change (if condition (addWithCarry (s.x 5) (~~~s.x 4) true).2 0
    then (s.pc + 4) + 24 else (s.pc + 4) + 4) = _
  have flag : condition (addWithCarry (s.x 5) (~~~s.x 4) true).2 0 = (s.x 5 == s.x 4) :=
    Lower.condition_sub .eq _ _
  rw [flag, h237]
  by_cases he : s.x 5 = s.x 4
  · simp only [beq_iff_eq, he, ↓reduceIte]
    exact pc_displace c 237 243 24 (by decide)
  · simp only [beq_iff_eq, he, ↓reduceIte]
    exact pc_displace c 237 238 4 (by decide)

theorem after_lit_pc (c : Context) (s : State) (hp : (afterEnd s).pc = pc c 238) :
    (afterLit s).pc = if (s.x 7).toNat < 5 then pc c 234 else pc c 240 := by
  have h239 : (afterEnd s).pc + 4 = pc c 239 := hp ▸ pc_displace c 238 239 4 (by decide)
  rw [afterLit, lit_cmp_exec]
  change (if condition (addWithCarry ((afterEnd s).x 7) (~~~5) true).2 3
    then ((afterEnd s).pc + 4) + BitVec.ofInt 64 (-20) else ((afterEnd s).pc + 4) + 4) = _
  rw [after_end_x, h239]
  have flag : condition (addWithCarry (s.x 7) (~~~5) true).2 3 = decide ((s.x 7).toNat < 5) := by
    simpa [Lower.condCode, BitVec.lt_def] using Lower.condition_sub .lo (s.x 7) 5
  rw [flag]
  by_cases he : (s.x 7).toNat < 5
  · simp only [decide_eq_true_eq, he, ↓reduceIte]
    exact pc_displace c 239 234 (BitVec.ofInt 64 (-20)) (by decide)
  · simp only [decide_eq_true_eq, he, ↓reduceIte]
    exact pc_displace c 239 240 4 (by decide)

theorem after_dist_pc (c : Context) (s : State) (hp : (afterLit s).pc = pc c 240) :
    (afterDist s).pc = if (s.x 2 - s.x 5).toNat < 12 then pc c 234 else pc c 243 := by
  have h242 : (afterLit s).pc + 4 + 4 = pc c 242 := by
    rw [hp, pc_displace c 240 241 4 (by decide), pc_displace c 241 242 4 (by decide)]
  rw [afterDist, dist_sub_exec, dist_cmp_exec]
  change (if condition (addWithCarry ((afterLit s).x 2 - (afterLit s).x 5) (~~~12) true).2 3
    then ((afterLit s).pc + 4 + 4) + BitVec.ofInt 64 (-32) else ((afterLit s).pc + 4 + 4) + 4) = _
  rw [after_lit_x, h242]
  have flag : condition (addWithCarry (s.x 2 - s.x 5) (~~~12) true).2 3 =
      decide ((s.x 2 - s.x 5).toNat < 12) := by
    simpa [Lower.condCode, BitVec.lt_def] using Lower.condition_sub .lo (s.x 2 - s.x 5) 12
  rw [flag]
  by_cases he : (s.x 2 - s.x 5).toNat < 12
  · simp only [decide_eq_true_eq, he, ↓reduceIte]
    exact pc_displace c 242 234 (BitVec.ofInt 64 (-32)) (by decide)
  · simp only [decide_eq_true_eq, he, ↓reduceIte]
    exact pc_displace c 242 243 4 (by decide)

theorem after_end_segment (c : Context) (s : State) (image : Placed c.base s.mem)
    (hp : s.pc = pc c 236) : Segment c s (afterEnd s) 2 := by
  have one := segment_step_at c s image 236 endCmp end_cmp_word hp (access_none rfl)
  have image1 : Placed c.base (exec endCmp s).mem := by simpa [end_cmp_exec] using image
  have hp1 : (exec endCmp s).pc = pc c 237 := by
    simpa [end_cmp_exec, hp] using pc_displace c 236 237 4 (by decide)
  have two := segment_step_at c (exec endCmp s) image1 237 endBranch end_branch_word hp1 (access_none rfl)
  exact segment_trans c s _ _ 1 1 one two

theorem after_lit_segment (c : Context) (s : State) (image : Placed c.base s.mem)
    (hp : s.pc = pc c 236) (hp2 : (afterEnd s).pc = pc c 238) :
    Segment c s (afterLit s) 4 := by
  have pre := after_end_segment c s image hp
  have image2 : Placed c.base (afterEnd s).mem := by rw [after_end_mem]; exact image
  have three := segment_step_at c (afterEnd s) image2 238 litCmp lit_cmp_word hp2 (access_none rfl)
  have image3 : Placed c.base (exec litCmp (afterEnd s)).mem := by simpa [lit_cmp_exec] using image2
  have hp3 : (exec litCmp (afterEnd s)).pc = pc c 239 := by
    simpa [lit_cmp_exec, hp2] using pc_displace c 238 239 4 (by decide)
  have four := segment_step_at c (exec litCmp (afterEnd s)) image3 239 litBranch lit_branch_word hp3 (access_none rfl)
  exact segment_trans c s _ _ 2 2 pre (segment_trans c _ _ _ 1 1 three four)

theorem after_dist_segment (c : Context) (s : State) (image : Placed c.base s.mem)
    (hp : s.pc = pc c 236) (hp2 : (afterEnd s).pc = pc c 238)
    (hp4 : (afterLit s).pc = pc c 240) : Segment c s (afterDist s) 7 := by
  have pre := after_lit_segment c s image hp hp2
  have image4 : Placed c.base (afterLit s).mem := by rw [after_lit_mem]; exact image
  have five := segment_step_at c (afterLit s) image4 240 distSub dist_sub_word hp4 (access_none rfl)
  have image5 : Placed c.base (exec distSub (afterLit s)).mem := by
    simpa [dist_sub_exec, State.writeX] using image4
  have hp5 : (exec distSub (afterLit s)).pc = pc c 241 := by
    simpa [dist_sub_exec, hp4] using pc_displace c 240 241 4 (by decide)
  have six := segment_step_at c (exec distSub (afterLit s)) image5 241 distCmp dist_cmp_word hp5 (access_none rfl)
  have image6 : Placed c.base (exec distCmp (exec distSub (afterLit s))).mem := by
    simpa [dist_cmp_exec] using image5
  have hp6 : (exec distCmp (exec distSub (afterLit s))).pc = pc c 242 := by
    simpa [dist_cmp_exec, hp5] using pc_displace c 241 242 4 (by decide)
  have seven := segment_step_at c (exec distCmp (exec distSub (afterLit s))) image6
    242 distBranch dist_branch_word hp6 (access_none rfl)
  exact segment_trans c s _ _ 4 3 pre (segment_trans c _ _ _ 1 2 five (segment_trans c _ _ _ 1 1 six seven))

end Lz4W.Paths.R
