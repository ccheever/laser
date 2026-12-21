-- @ref LLP 0049.017.014#chunk-contracts
import Images

namespace Split
open O2.ISA ReaderISA Arm64
set_option maxHeartbeats 1800000

structure Caller where
  base : Nat
  image : List Nat

def Caller.code (c : Caller) := c.image.map iv
def delta (c : Caller) (a : IndexRead.Code) := uv a.base - loc (uv c.base) 7

structure Front (c : Caller) (a : IndexRead.Code) : Prop where
  fits : ∀ w ∈ c.image, w < 2^32
  length : c.image.length = 8
  sub : CorrectAt c.code 0 (.addSubShift .W32 .SUBS (.gpr 8) (.gpr 6) (.gpr 1) .LSL 0)
  base : CorrectAt c.code 1 (.condSelect .W64 .CSEL (.gpr 0) (.gpr 0) (.gpr 2) .CC)
  len : CorrectAt c.code 2 (.condSelect .W32 .CSEL (.gpr 1) (.gpr 1) (.gpr 3) .CC)
  id : CorrectAt c.code 3 (.logicalShift .W64 .ORR (.gpr 2) .xzr (.gpr 4) .LSL 0)
  want : CorrectAt c.code 4 (.logicalShift .W64 .ORR (.gpr 3) .xzr (.gpr 5) .LSL 0)
  idx : CorrectAt c.code 5 (.condSelect .W32 .CSEL (.gpr 4) (.gpr 6) (.gpr 8) .CC)
  out : CorrectAt c.code 6 (.logicalShift .W64 .ORR (.gpr 5) .xzr (.gpr 7) .LSL 0)
  tail : CorrectAt c.code 7 (.b (delta c a))

def left (s : K) := (s.w 6).toNat < (s.w 1).toNat
instance (s : K) : Decidable (left s) := by unfold left; infer_instance

def offset (s : K) := s.w 6 - s.w 1
def pos (s : K) := if left s then s.w 6 else offset s
def diffAt (s : K) := (s.compare (s.w 6) (s.w 1)).set 8 (widen (offset s))
def ptr (s : K) := (diffAt s).set 0 (if left s then s.x 0 else s.x 2)
def size (s : K) := (ptr s).set 1 (widen (if left s then s.w 1 else s.w 3))
def tagsAt (s : K) := ((size s).set 2 (s.x 4)).set 3 (s.x 5)
def args (s : K) := ((tagsAt s).set 4 (widen (pos s))).set 5 (s.x 7)

theorem lo (s : K) : (!(diff (s.w 6) (s.w 1)).c) = true ↔ left s := by
  rw [diffC]
  simp [left]

variable {c : Caller} {a : IndexRead.Code}

theorem prepare (f : Front c a) (s : K) :
    Leg c.code 0 s (some 7) (args s) := by
  have sub : Leg c.code 0 s (some 1) (diffAt s) := by
    apply along f.sub
    intro q pc
    let x := low (narrow (s.x 6))
    let y := low (widen (low (narrow (s.x 1)) <<< 0))
    change K.place ((s.compare x y).set 8 (narrow (widen
      (AddWithCarry32 x (~~~y) true).1))) q (pc+4) = _
    simp only [sub32,x,y,narrow,lowWiden,BitVec.shiftLeft_zero]
    rfl
  have base : Leg c.code 1 (diffAt s) (some 2) (ptr s) := by
    apply along f.base
    refine result (if !(diff (s.w 6) (s.w 1)).c then s.x 0 else s.x 2) (fun _ _ => rfl) ?_
    simp only [lo]
  have len : Leg c.code 2 (ptr s) (some 3) (size s) := by
    apply along f.len
    refine result (narrow (if !(diff (s.w 6) (s.w 1)).c then narrow (s.x 1)
      else narrow (s.x 3))) (fun _ _ => rfl) ?_
    simp only [lo,narrow]
    split <;> rw [lowWiden] <;> rfl
  have moveId : Leg c.code 3 (size s) (some 4) ((size s).set 2 (s.x 4)) := by
    apply along f.id
    refine result (0 ||| (s.x 4 <<< 0)) (fun _ _ => rfl) (by simp)
  have want : Leg c.code 4 ((size s).set 2 (s.x 4)) (some 5) (tagsAt s) := by
    apply along f.want
    refine result (0 ||| (s.x 5 <<< 0)) (fun _ _ => rfl) (by simp)
  have index : Leg c.code 5 (tagsAt s) (some 6) ((tagsAt s).set 4 (widen (pos s))) := by
    apply along f.idx
    refine result (narrow (if !(diff (s.w 6) (s.w 1)).c then narrow (s.x 6)
      else narrow (widen (offset s)))) (fun _ _ => rfl) ?_
    simp only [lo,narrow,pos,lowWiden]
    split <;> rw [lowWiden] <;> rfl
  have out : Leg c.code 6 ((tagsAt s).set 4 (widen (pos s))) (some 7) (args s) := by
    apply along f.out
    refine result (0 ||| (s.x 7 <<< 0)) (fun _ _ => rfl) (by simp)
  exact sub.next (base.next (len.next (moveId.next (want.next (index.next out)))))

-- Join two independently placed bodies. The branch target is calculated
-- from the actual symbol addresses. It may be earlier than the caller.
theorem transfer {w : List I} {i : Nat} {b dst : U} {s t : K}
    (path : Leg w 0 s (some i) t)
    (tail : CorrectAt w i (.b (dst-loc b i))) (same : Loaded w s.mem b → Loaded w t.mem b)
    (mapped : Loaded w s.mem b) (q : CPU) (prog : Program) :
    Path prog (s.place q b) (t.place q dst) := by
  have start := path q prog b mapped
  rw [show loc b 0 = b from BitVec.add_zero _,target] at start
  refine start.join ?_
  obtain ⟨h,dec,ok⟩ := tail
  obtain ⟨align,perm,ins⟩ := same mapped i h
  have branch : execInstPure (.b (dst-loc b i)) (t.place q (loc b i)) =
      t.place q dst := by
    change t.place q (loc b i + (dst-loc b i)) = _
    rw [BitVec.add_comm,BitVec.sub_add_cancel]
  have fetch : CpuProgram.fetchMem prog t.mem (loc b i) = some (.b (dst-loc b i)) := by
    simp [CpuProgram.fetchMem,align,perm,ins,dec]
  have one : Path prog (t.place q (loc b i)) (execInstPure (.b (dst-loc b i))
    (t.place q (loc b i))) := Path.once rfl fetch ok
  exact branch ▸ one

def Preserved (a : IndexRead.Code) (s t : K) :=
  ∀ i : R, 5 < i.toNat → i ≠ 8 → (i ≠ 9 ∨ a.scratch = false) → t.x i = s.x i

theorem kept {s t : K} (h : EndState a.scratch (args s) t) : Preserved a s t := by
  intro i hi e8 e9
  have ne (n : Nat) (small : n ≤ 5) : i ≠ BitVec.ofNat 5 n := by
    intro eq
    rw [eq,BitVec.toNat_ofNat] at hi; omega
  rw [h.regs i (ne 0 (by decide)) e8 e9]
  have h1 : i ≠ 1 := ne 1 (by decide)
  have h2 : i ≠ 2 := ne 2 (by decide)
  have h3 : i ≠ 3 := ne 3 (by decide)
  have h4 : i ≠ 4 := ne 4 (by decide)
  have h5 : i ≠ 5 := ne 5 (by decide)
  have h0 : i ≠ 0 := ne 0 (by decide)
  simp only [args,tagsAt,size,ptr,diffAt,K.compare,K.set,K.x,RegFile.read,RegFile.write,
    ite_eq_right h5,ite_eq_right h4,ite_eq_right h3,ite_eq_right h2,ite_eq_right h1,
    ite_eq_right h0,ite_eq_right e8]

def Mapped (c : Caller) (a : IndexRead.Code) (m : O2.ISA.Mem) :=
  Loaded c.code m (uv c.base) ∧ Loaded (words a) m (uv a.base)

def Exit (c : Caller) (a : IndexRead.Code) (s : K) (v : U) (q final : CPU) :=
  ∃ t, final = K.place t q (s.x 30) ∧ Preserved a s t ∧ t.sp = s.sp ∧ t.x 0 = 0 ∧
    t.mem = s.mem.write64 (s.x 7) v ∧ t.mem.read64 (s.x 7) = v ∧
    Stable s.mem t.mem ∧ Mapped c a t.mem ∧
    ∀ p, ¬Within (s.x 7) 8 p → t.mem.cells p = s.mem.cells p

def Runs (c : Caller) (a : IndexRead.Code) (s : K) (v : U) :=
  ∀ q prog, (∃ final, Path prog (s.place q (uv c.base)) final ∧ Exit c a s v q final) ∧
    StepReaches prog (Exit c a s v q) (s.place q (uv c.base))

theorem compose {s v} (f : Front c a) (sites : Mapped c a s.mem)
    (body : Installed a (args s) v) : Runs c a s v := by
  intro q prog
  have enter := transfer (dst:=uv a.base) (prepare f s) f.tail id sites.1 q prog
  obtain ⟨final,path,t,eq,done,store,reply,_,stable,reload,ext⟩ :=
    (body q prog (uv a.base) sites.2).1
  have post : Exit c a s v q final :=
    ⟨t,eq,kept done,done.stack,done.status,store,reply,stable,
      ⟨stable.loaded _ sites.1,reload⟩,ext⟩
  have go := enter.join path
  exact ⟨⟨_,go,post⟩,go.reaches (.here post)⟩

#print axioms compose
end Split
