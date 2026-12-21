-- @ref LLP 0049.017.014#chunk-contracts
import Images
import WireCheck

namespace Split
open O2.ISA ReaderISA Arm64 Wires
set_option maxHeartbeats 1800000

structure Caller where
  base : Nat
  image : List Nat

def Caller.code (c : Caller) := c.image.map iv

def Caller.last (c : Caller) := c.image.length-1
def delta (c : Caller) (a : IndexRead.Code) := uv a.base - loc (uv c.base) c.last

def selectArg (x y : V) : V := .select (.input 6) (.input 1) x y

-- The portable interface and the register convention are independent
-- of the instruction choices. Unmentioned registers must be preserved.
def demand (scratch : Bool) : Demand := fun i =>
  match i.toNat with
  | 0 => some (.full (selectArg (.input 0) (.input 2)))
  | 1 => some (.word (selectArg (.input 1) (.input 3)))
  | 2 => some (.full (.input 4))
  | 3 => some (.full (.input 5))
  | 4 => some (.word (selectArg (.input 6) (.minus (.input 6) (.input 1))))
  | 5 => some (.full (.input 7))
  | 8 => none
  | 9 => if scratch then none else some (.full (.input i))
  | _ => some (.full (.input i))

structure Front (c : Caller) (a : IndexRead.Code) : Prop where
  fits : ∀ w ∈ c.image, w < 2^32
  routes : Checks c.code c.last (demand a.scratch)
  tail : CorrectAt c.code c.last (.b (delta c a))

def left (s : K) := (s.w 6).toNat < (s.w 1).toNat
instance (s : K) : Decidable (left s) := by unfold left; infer_instance

def offset (s : K) := s.w 6 - s.w 1
def pos (s : K) := if left s then s.w 6 else offset s

-- Describe what the reader needs. Its scratch space and flags are free.
structure Input (s t : K) : Prop where
  base : t.x 0 = if left s then s.x 0 else s.x 2
  size : t.w 1 = if left s then s.w 1 else s.w 3
  live : t.x 2 = s.x 4
  wanted : t.x 3 = s.x 5
  index : t.w 4 = pos s
  reply : t.x 5 = s.x 7
  mem : t.mem = s.mem

variable {c : Caller} {a : IndexRead.Code}

theorem inputs {s t : K} (binds : Binds (demand a.scratch) s t) (same : t.mem = s.mem) :
    Input s t := by
  refine ⟨binds 0 _ rfl,?_,binds 2 _ rfl,binds 3 _ rfl,?_,binds 5 _ rfl,same⟩
  · have e := binds 1 _ rfl
    change low (t.x 1) = low (if left s then s.x 1 else s.x 3) at e
    rw [K.w,e]
    split <;> rfl
  have e := binds 4 _ rfl
  change low (t.x 4) = low (if left s then s.x 6 else widen (offset s)) at e
  rw [K.w,e,pos]
  split
  · rfl
  rw [lowWiden]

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

theorem preserved {s t : K} (binds : Binds (demand a.scratch) s t) :
    Preserved a s t := by
  intro i hi e8 e9
  apply binds i (.full (.input i))
  unfold demand
  split <;> try first | rfl | omega
  next eq => exact (e8 (BitVec.eq_of_toNat_eq eq)).elim
  next eq =>
    have ix : i = 9 := BitVec.eq_of_toNat_eq (by exact eq)
    rw [ite_eq_right (by rw [e9.resolve_left (fun ne => ne ix)]; decide)]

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
    (body : ∀ t, Input s t → Installed a t v) : Runs c a s v := by
  intro q prog
  obtain ⟨t,path,mem,stack,binds⟩ := checked f.routes s
  have given := inputs (a:=a) binds mem
  have frame := preserved (a:=a) binds
  have same : Loaded c.code s.mem (uv c.base) → Loaded c.code t.mem (uv c.base) := by
    rw [mem]; exact id
  have enter := transfer (dst:=uv a.base) path f.tail same sites.1 q prog
  have mapped : Loaded (words a) t.mem (uv a.base) := by rw [mem]; exact sites.2
  obtain ⟨final,back,u,eq,done,store,reply,_,stable,reload,ext⟩ :=
    (body t given q prog (uv a.base) mapped).1
  have saved : Preserved a s u := by
    intro i hi e8 e9
    have nz : i ≠ 0 := by intro h; rw [h] at hi; contradiction
    exact (done.regs i nz e8 e9).trans (frame i hi e8 e9)
  rw [frame 30 (by decide) (by decide) (.inl (by decide))] at eq
  rw [given.reply,mem] at store ext
  rw [given.reply] at reply
  rw [mem] at stable
  have post : Exit c a s v q final :=
    ⟨u,eq,saved,done.stack.trans stack,done.status,store,reply,stable,
      ⟨stable.loaded _ sites.1,reload⟩,ext⟩
  have go := enter.join back
  exact ⟨⟨_,go,post⟩,go.reaches (.here post)⟩

#print axioms compose
end Split
