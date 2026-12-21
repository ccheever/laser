-- @ref LLP 0049.017.014#chunk-contracts
import Chunks
namespace StageISA
open O2.ISA
set_option maxHeartbeats 1600000

structure Advance (w : List I) : Prop where
  src : CorrectAt w 7 (.addSubImm .W64 .ADD (.gpr 0) (.gpr 0) 8 false)
  dst : CorrectAt w 8 (.addSubImm .W64 .ADD (.gpr 2) (.gpr 2) 8 false)
  sub : CorrectAt w 9 (.addSubImm .W64 .SUB (.gpr 1) (.gpr 1) 2 false)
  back : CorrectAt w 10 (.cbz .W32 true (.gpr 1) (-20))

def bump (s : K) := ((s.set 0 (s.x 0+8)).set 2 (s.x 2+8)).set 1 (s.x 1-2)

theorem frame (p : Bool) (s : K) : kept p s (bump s) := by
  refine ⟨rfl,?_⟩
  intro r h k l _ _
  simp only [bump,K.x,K.set,Arm64.RegFile.read,Arm64.RegFile.write,
    ite_eq_right h,ite_eq_right k,ite_eq_right l]

variable {w : List I} {p : Bool}

theorem advance (g : Advance w) (s : K) :
    Leg w 7 s (some (if len (bump s) = 0 then 11 else 5)) (bump s) := by
  let a := s.set 0 (s.x 0+8)
  let b := a.set 2 (s.x 2+8)
  have src : Leg w 7 s (some 8) a := by
    apply along g.src
    exact result (Arm64.AddWithCarry64 (s.x 0) 8 false).1 (fun _ _ => rfl) (add64 _ _)
  have dst : Leg w 8 a (some 9) b := by
    apply along g.dst
    exact result (Arm64.AddWithCarry64 (s.x 2) 8 false).1 (fun _ _ => rfl) (add64 _ _)
  have sub : Leg w 9 b (some 10) (bump s) := by
    apply along g.sub
    exact result (Arm64.AddWithCarry64 (s.x 1) (~~~2) true).1 (fun _ _ => rfl) (sub64 _ _)
  have back := branch (s := bump s) (j:=5) _ ((narrow ((bump s).x 1) == 0) != true)
    g.back (by rfl) (fun _ _ => rfl)
  rw [zeroTest] at back
  apply src.next
  apply dst.next
  apply sub.next
  by_cases eq : len (bump s) = 0 <;> simp [eq] at back ⊢ <;> exact back

-- No induction hypotheses about instruction order, temporary registers
-- or memory events. Only the live cursor and permissions cross a cut.
structure Cursor where
  left : Nat
  src : U
  dst : U
  mem : Mem

def Cursor.next (c : Cursor) : Cursor :=
  ⟨c.left-1,c.src+8,c.dst+8,transfer c.mem c.src c.dst⟩

def step (c : Cursor) : O2.Move Cursor Mem :=
  if c.left = 1 then .done c.next.mem else .more c.next

def canMove (m : Mem) (x y : U) (n : Nat) :=
  ∀ i, i < n → m.canRead (x+uv (8*i)) 8 ∧ m.canWrite (y+uv (8*i)) 8

structure Live (p : Bool) (s : K) (c : Cursor) (t : K) : Prop where
  pos : 0 < c.left
  size : len t = 2*c.left
  source : t.x 0 = c.src
  dest : t.x 2 = c.dst
  memory : t.mem = c.mem
  stack : kept p s t
  stable : Stable s.mem t.mem
  access : canMove t.mem (t.x 0) (t.x 2) c.left
  reply : t.mem.canWrite (t.x 4) 8

def loop (w : List I) (p : Bool) (s : K) : Loop Cursor Mem :=
  ⟨w,step,Cursor.left,fun _ => 5,Live p s,fun _ m t => Return p s t m 1⟩

theorem checks (chunk : Copy w p) (adv : Advance w) (yes : Exit w 11 1) (s : K) :
    (loop w p s).Checks := by
  intro c t h
  change Live p s c t at h
  have ok := h.access 0 h.pos
  rw [show t.x 0+uv (8*0) = t.x 0 from BitVec.add_zero _,
      show t.x 2+uv (8*0) = t.x 2 from BitVec.add_zero _] at ok
  obtain ⟨a,first,same,src,num,dst,mem⟩ := chunk t ok.1 ok.2
  have stable : Stable t.mem a.mem := by
    rw [mem]; exact stable64 _ _ _ ok.2
  let b := bump a
  have bound := h.pos
  have count : len a = 2*c.left := by rw [len,num]; exact h.size
  have rest : len b = 2*(c.left-1) := by
    change Staging.count (a.x 1-2) = _
    unfold len at count
    rw [Staging.less _ (by omega)]
    omega
  have body : Leg w 5 t (some (if len b = 0 then 11 else 5)) b :=
    first.thenAt (advance adv a) stable.loaded
  have fixed : Stable t.mem b.mem := stable
  have regs := same.thenKeep (frame p a)
  have wr : b.mem.canWrite (b.x 4) 8 := by rw [fixed.write,regs.slot]; exact h.reply
  have image : b.mem = c.next.mem := by
    change a.mem = _
    rw [mem,h.memory,h.source,h.dest]; rfl
  change (loop w p s).atStep c t (step c)
  unfold step
  split
  next last =>
    rw [ite_eq_left (by omega)] at body
    obtain ⟨u,tail,out⟩ := finish yes p b wr
    have live := h.stack.thenKeep regs
    refine ⟨u,body.thenAt tail fixed.loaded,live.thenKeep out.frame,out.status,
      (h.stable.next fixed).next out.fixed,?_⟩
    change u.mem = c.next.mem.write64 (s.x 4) 1
    rw [out.image,live.slot,image]; rfl
  next more =>
    rw [ite_eq_right (by omega)] at body
    refine ⟨show c.left-1 < c.left by omega,fun _ _ e => e,b,body,fixed,
      show 0 < c.left-1 by omega,rest,?_,?_,image,h.stack.thenKeep regs,h.stable.next fixed,?_,wr⟩
    · change a.x 0+8 = c.src+8
      rw [src,h.source]
    · change a.x 2+8 = c.dst+8
      rw [dst,h.dest]
    intro i lt
    change i < c.left-1 at lt
    have off (x : U) : x+8+uv (8*i) = x+uv (8*(i+1)) := by
      rw [BitVec.add_assoc,Nat.mul_succ,Nat.add_comm]
      simp only [uv,BitVec.ofNat_add]; rfl
    change b.mem.canRead (a.x 0+8+uv (8*i)) 8 ∧ b.mem.canWrite (a.x 2+8+uv (8*i)) 8
    rw [fixed.read,fixed.write,off,off,src,dst]
    exact h.access (i+1) (by omega)

-- A fuel-independent specification. The fallback may be any memory.
def moved : Nat → U → U → Mem → Mem
  | 0, _, _, m => m
  | n+1, x, y, m => moved n (x+8) (y+8) (transfer m x y)

theorem drive (n : Nat) (x y : U) (m fallback : Mem) :
    O2.drive step (n+2) ⟨n+1,x,y,m⟩ fallback = moved (n+1) x y m := by
  induction n generalizing x y m with
  | zero => rfl
  | succ n ih =>
    rw [O2.drive,step,ite_eq_right (by simp)]
    exact ih _ _ _

end StageISA
