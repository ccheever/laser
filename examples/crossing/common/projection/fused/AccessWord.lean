-- @ref LLP 0049.017.014#register-returns
import Cursor
namespace Fused
open O2.ISA Arm64 FindRow
set_option maxHeartbeats 2500000
set_option maxRecDepth 12000

local macro "word" : tactic => `(tactic| exact ⟨by decide,rfl,by intro h; cases h⟩)

-- A readable view is supplied by the host. Access is justified
-- only at an index strictly below the corresponding element count.
def cell (p : U) (j : U) := p + (j <<< 2)
def View (s : K) (p len : R) :=
  ∀ j : U, j.toNat < (s.w len).toNat → s.mem.canRead (cell (s.x p) j) 4
def atWord (s : K) (p : R) (j : U) := s.mem.read32 (cell (s.x p) j)
structure Views (s : K) : Prop where
  tags : Readable s
  pins : View s 5 6
  lengths : View s 7 10
  slab : View s 11 12

def index (b pitch pos : I) := widen pos + widen b * widen pitch
def lookup (s : K) (b : I) :=
  let j := index b (s.w 13) (s.w 14)
  if (s.w 12).toNat ≤ j.toNat then denied else widen (atWord s 11 j)

def fetchBank (s : K) (b : I) :=
  if (s.w 10).toNat ≤ b.toNat then denied else
  if (atWord s 7 (widen b) >>> 2).toNat ≤ (s.w 14).toNat then denied else
  if (s.w 13).toNat ≤ (s.w 14).toNat then denied else lookup s b

def answer (s : K) (v : Nat) :=
  if v = 0 then denied else
  let r := iv (v-1)
  if (s.w 6).toNat ≤ r.toNat then denied else
  fetchBank s (atWord s 5 (widen r) - 1)

variable {s : K} {f : PState}

theorem wide (x : I) : (widen x).toNat = x.toNat := by simp [widen]; omega

theorem exactIndex (b pitch pos : I) :
    (index b pitch pos).toNat = pos.toNat + b.toNat * pitch.toNat := by
  have le := Nat.mul_le_mul (show b.toNat ≤ 2^32-1 by omega)
    (show pitch.toNat ≤ 2^32-1 by omega)
  have prod : b.toNat * pitch.toNat < 2^64 := by omega
  have sum : pos.toNat + b.toNat * pitch.toNat < 2^64 := by omega
  simp only [index,BitVec.toNat_add,BitVec.toNat_mul,wide,Nat.mod_eq_of_lt prod,Nat.mod_eq_of_lt sum]

theorem diff64C (x y : U) :
    (AddWithCarry64 x (~~~y) true).2.c = decide (y.toNat ≤ x.toNat) := by
  apply Bool.eq_iff_iff.mpr
  simp [AddWithCarry64,BitVec.msb_eq_decide]
  omega

theorem finishRead {j x : U} (a : Views s) (ok : j.toNat < (s.w 12).toNat) :
    Finishes s 30 (cursor s j x f) (widen (atWord s 11 j)) := by
  let t := cursor s j x f
  let out := t.set 0 (widen (atWord s 11 j))
  have read : Leg reader 30 t (some 31) out := by
    apply along (show CorrectAt reader 30 (.ldr .W32 .W32 false (.gpr 0)
      (.RegOffset (.gpr 11) (.gpr 8) .UXTX 2)) by word)
    intro q pc
    change (if !s.mem.canRead (cell (s.x 11) j) 4 then _
      else (t.set 0 (narrow (widen (atWord s 11 j)))).place q (pc+4)) = _
    rw [a.slab j ok]
    simp only [narrow,lowWiden]
    rfl
  exact ⟨out,read.next (returning (show CorrectAt reader 31 (.ret (.gpr 30)) by word)
    (fun _ _ => rfl)),j,x,f,rfl⟩

theorem bound {j x : U} (a : Views s) :
    Finishes s 28 (cursor s j x f)
      (if (s.w 12).toNat ≤ j.toNat then denied else widen (atWord s 11 j)) := by
  let y := widen (s.w 12)
  let g := (AddWithCarry64 j (~~~y) true).2
  have cmp : Leg reader 28 (cursor s j x f) (some 29) (cursor s j x g) := by
    apply along (show CorrectAt reader 28 (.addSubExt .W64 .SUBS .xzr
      (.gpr 8) (.gpr 12) .UXTW 0) by word)
    intro q pc
    change K.place (cursor s j x (AddWithCarry64 j (~~~(y <<< 0)) true).2) q (pc+4) = _
    rw [BitVec.shiftLeft_zero]
  have br := branch (s:=cursor s j x g) (j:=32) 12 g.c
    (show CorrectAt reader 29 (.bCond .CS 12) by word) rfl (fun _ _ => rfl)
  simp only [g,diff64C,y,wide,decide_eq_true_eq] at br
  apply guard (cmp.next br)
  · intro h; exact ite_eq_left h
  intro h
  rw [ite_eq_right h]
  exact finishRead a (Nat.lt_of_not_ge h)

theorem widened {b : I} {x : U} (a : Views s) :
    Finishes s 26 (cursor s (widen b) x f) (lookup s b) := by
  let t := cursor s (widen b) x f
  let u := cursor s (widen b) (widen (s.w 14)) f
  have mov : Leg reader 26 t (some 27) u := by
    unfold u
    rw [←put9 (x:=x) (widen _)]
    apply along (show CorrectAt reader 26 (.logicalShift .W32 .ORR (.gpr 9) .xzr
      (.gpr 14) .LSL 0) by word)
    refine result (narrow (widen (low (0#64 ||| widen (low (narrow (s.x 14)) <<< 0)))))
      (fun _ _ => rfl) ?_
    simp only [BitVec.zero_or,BitVec.shiftLeft_zero,narrow,lowWiden]
    rfl
  have mad : Leg reader 27 u (some 28)
      (cursor s (index b (s.w 13) (s.w 14)) (widen (s.w 14)) f) := by
    rw [←put8 (i:=widen b) (index _ _ _)]
    apply along (show CorrectAt reader 27 (.dataProc3 .W64 .UMADDL (.gpr 8)
      (.gpr 8) (.gpr 13) (.gpr 9)) by word)
    refine result (index (low (widen b)) (s.w 13) (s.w 14)) (fun _ _ => rfl) ?_
    rw [lowWiden]
  exact follow (mov.next mad) (bound a)

theorem checkPitch {b : I} {x : U} (a : Views s) :
    Finishes s 24 (cursor s (widen b) x f)
      (if (s.w 13).toNat ≤ (s.w 14).toNat then denied else lookup s b) := by
  let t := cursor s (widen b) x f
  have cmp : Leg reader 24 t (some 25) (t.compare (s.w 14) (s.w 13)) := by
    apply along (show CorrectAt reader 24 (.addSubShift .W32 .SUBS .xzr
      (.gpr 14) (.gpr 13) .LSL 0) by word)
    refine flags (diff (low (narrow (s.x 14))) (low (widen (low (narrow (s.x 13)) <<< 0))))
      (fun _ _ => rfl) ?_
    simp only [narrow,lowWiden,BitVec.shiftLeft_zero]
    rfl
  have br := carryBranch (pc:=32) cmp (by word)
  apply guard (i:=widen b) (x:=x) (f:=diff (s.w 14) (s.w 13)) br
  · intro h; exact ite_eq_left h
  intro h
  rw [ite_eq_right h]
  exact widened a

theorem checkLength {b len : I} (a : Views s) :
    Finishes s 22 (cursor s (widen b) (widen len) f)
      (if (len >>> 2).toNat ≤ (s.w 14).toNat then denied else
       if (s.w 13).toNat ≤ (s.w 14).toNat then denied else lookup s b) := by
  let t := cursor s (widen b) (widen len) f
  have cmp : Leg reader 22 t (some 23) (t.compare (s.w 14) (len >>> 2)) := by
    apply along (show CorrectAt reader 22 (.addSubShift .W32 .SUBS .xzr
      (.gpr 14) (.gpr 9) .LSR 2) by word)
    refine flags (diff (low (narrow (s.x 14))) (low (widen (low (narrow (widen len)) >>> 2))))
      (fun _ _ => rfl) ?_
    simp only [narrow,lowWiden]
    rfl
  have br := carryBranch (pc:=32) cmp (by word)
  apply guard (i:=widen b) (x:=widen len) (f:=diff (s.w 14) (len >>> 2)) br
  · intro h; exact ite_eq_left h
  intro h
  rw [ite_eq_right h]
  exact checkPitch a

-- Pin and length checks both index a u32 view using the same register.
theorem checkView {pc : Nat} {b : I} {x : U} (p n : R)
    (base : (cursor s (widen b) x f).x p = s.x p)
    (count : (cursor s (widen b) x f).x n = s.x n)
    (access : View s p n) (pOk : (p == 31) = false) (nOk : (n == 31) = false)
    (cmpWord : CorrectAt reader pc (.addSubShift .W32 .SUBS .xzr (.gpr 8) (.gpr n) .LSL 0))
    (brWord : CorrectAt reader (pc+1) (.bCond .CS (ReaderISA.distance (pc+1) 32)))
    (loadWord : CorrectAt reader (pc+2) (.ldr .W32 .W32 false (.gpr 9)
      (.RegOffset (.gpr p) (.gpr 8) .UXTW 2)))
    (post : U)
    (k : ∀ g, Finishes s (pc+3) (cursor s (widen b) (widen (atWord s p (widen b))) g) post) :
    Finishes s pc (cursor s (widen b) x f)
      (if (s.w n).toNat ≤ b.toNat then denied else post) := by
  let t := cursor s (widen b) x f
  have cmp : Leg reader pc t (some (pc+1)) (t.compare b (s.w n)) := by
    apply along cmpWord
    refine flags (diff (low (narrow (widen b)))
      (low (widen (low (narrow (if n == 31 then 0 else t.x n)) <<< 0)))) (fun _ _ => rfl) ?_
    simp only [nOk,Bool.false_eq_true,ite_false,t,count,narrow,lowWiden,BitVec.shiftLeft_zero]
    rfl
  have br := carryBranch (pc:=32) cmp brWord
  let g := diff b (s.w n)
  apply guard (i:=widen b) (x:=x) (f:=g) br
  · intro h; exact ite_eq_left h
  intro h
  rw [ite_eq_right h]
  let u := cursor s (widen b) x g
  have rd := access (widen b) (by rw [wide]; exact Nat.lt_of_not_ge h)
  refine follow ?_ (k g)
  rw [←put9 (x:=x) (widen (atWord _ _ _))]
  apply along loadWord
  intro q pc'
  let addr := cell (if p == 31 then 0 else t.x p) (narrow (widen b))
  change (if !s.mem.canRead addr 4 then _
    else (u.set 9 (narrow (widen (s.mem.read32 addr)))).place q (pc'+4)) = _
  have eq : addr = cell (s.x p) (widen b) := by
    simp only [addr,pOk,Bool.false_eq_true,ite_false,t,base,narrow,lowWiden]
  rw [eq,rd]
  simp only [narrow,lowWiden]
  rfl

theorem bank {b : I} {x : U} (a : Views s) :
    Finishes s 19 (cursor s (widen b) x f) (fetchBank s b) := by
  exact checkView 7 10 rfl rfl a.lengths rfl rfl (by word) (by word) (by word) _
    (fun _ => checkLength a)

theorem pin {r : I} {x : U} (a : Views s) :
    Finishes s 15 (cursor s (widen r) x f)
      (if (s.w 6).toNat ≤ r.toNat then denied else fetchBank s (atWord s 5 (widen r) - 1)) := by
  apply checkView 5 6 rfl rfl a.pins rfl rfl (by word) (by word) (by word)
  intro g
  have dec := subOne (s:=s) (i:=widen r) (x:=widen (atWord s 5 (widen r))) (f:=g)
    (pc:=18) 9 rfl (by word)
  have eq : (cursor s (widen r) (widen (atWord s 5 (widen r))) g).w 9 =
      atWord s 5 (widen r) := lowWiden _
  rw [eq] at dec
  exact follow dec (bank a)

theorem tail (a : Views s) : Continues reader s (fun v t => Returns s t (answer s v)) := by
  intro v small x f
  have bound : v < 2^32 := Nat.lt_of_le_of_lt small (s.w 1).isLt
  have z := branch (s:=cursor s (uv v) x f) (j:=32) 76 (narrow (uv v) == 0)
    (show CorrectAt reader 13 (.cbz .W32 false (.gpr 8) 76) by word) rfl (fun _ _ => rfl)
  have eq : (narrow (uv v) == 0) = decide (v = 0) := by
    apply Bool.eq_iff_iff.mpr
    rw [beq_iff_eq,decide_eq_true_iff,←BitVec.toNat_inj]
    rw [narrow,wide,(atIndex v bound).2]
    rfl
  simp only [eq,decide_eq_true_eq] at z
  change Finishes s 13 (cursor s (uv v) x f) (answer s v)
  apply guard z
  · intro h
    simp only [answer,h,ite_true]
  intro h
  have sub := subOne (s:=s) (i:=uv v) (x:=x) (f:=f) (pc:=14) 8 rfl (by word)
  have pred : (cursor s (uv v) x f).w 8 - 1 = iv (v-1) := by
    change low (uv v) - 1 = _
    apply BitVec.eq_of_toNat_eq
    rw [BitVec.toNat_sub,(atIndex v bound).2]
    simp [iv]
    omega
  rw [pred] at sub
  rw [answer,ite_eq_right h]
  exact follow sub (pin a)

theorem fused (a : Views s) :
    ∃ v t, Leg reader 0 s none t ∧ Returns s t (answer s v) ∧ Result s v := by
  exact scanInto (by constructor <;> word) (by constructor <;> word) a.tags _ (tail a)

#print axioms exactIndex
#print axioms fused
end Fused
