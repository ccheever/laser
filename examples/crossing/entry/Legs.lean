-- @ref LLP 0049.019.007#derive-the-caller-obligations
import Calls
namespace ArmBlock.Link
open Laser.Portable

def writable : CallOp → Bool
  | .move d _ | .shift d .. | .offset d .. | .load d .. => scratch.scalar d
  | .spill true d a _ => scratch.scalar d && scratch.scalar a
  | _ => true

variable {bottom pc : Nat} {s u t : Cpu} {ops : List CallOp}

theorem stepKept {op} (ok : writable op = true) (h : localStep bottom s op = some t) :
    scratch.kept s.regs t.regs := by
  cases op <;> simp only [localStep,Option.bind_eq_bind,Option.pure_def,Option.bind_eq_some_iff,
    Option.some.injEq,reduceCtorEq] at h
  case push =>
    obtain ⟨_,_,rfl⟩ := h
    exact ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩
  case frame => subst t; exact scalarSet (by decide) _
  case pop =>
    obtain ⟨f,_,_,_,rfl⟩ := h
    exact (scalarSet (d:=29) (by decide) _).chain (scalarSet (d:=30) (by decide) _)
  case spill back d a n =>
    cases back <;> simp [Option.bind_eq_some_iff] at h
    · obtain ⟨_,_,_,rfl⟩ := h
      exact ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩
    · obtain ⟨_,_,_,_,_,_,_,rfl⟩ := h
      obtain ⟨x,y⟩ := Bool.and_eq_true _ _ |>.mp ok
      exact (scalarSet x _).chain (scalarSet y _)
  case load =>
    obtain ⟨_,_,_,_,rfl⟩ := h
    exact scalarSet ok _
  all_goals subst t; exact scalarSet ok _

theorem segmentKept (ok : ops.all writable = true) (h : segment bottom s ops = some t) :
    scratch.kept s.regs t.regs := by
  induction ops generalizing s with
  | nil =>
    simp [segment] at h
    subst t
    exact ⟨fun _ _ => rfl,fun _ _ => rfl,fun _ => rfl⟩
  | cons op ops ih =>
    simp only [segment,Option.bind_eq_some_iff] at h
    obtain ⟨u,first,rest⟩ := h
    obtain ⟨a,b⟩ := Bool.and_eq_true _ _ |>.mp ok
    exact (stepKept a first).chain (ih b rest)

def localOp : CallOp → Bool
  | .branch .. => false
  | _ => true

def lead (xs : List CallOp) := xs.takeWhile localOp
def after (xs : List CallOp) := (xs.dropWhile localOp).drop 1
def returnPc (pc : Nat) (xs : List CallOp) := pc + 4*(lead xs).length + 4

def enter (bottom pc : Nat) (xs : List CallOp) (s : Cpu) :=
  (segment bottom s (lead xs)).map fun a => a.set 30 (returnPc pc xs)

def resume (bottom : Nat) (xs : List CallOp) (u : Cpu) :=
  segment bottom u (lead (after xs))

-- Reconstruct both boundaries and the transfer targets from the
-- original list. The local segments may have any length.
def connects (xs : List CallOp) (a b : LinkedEntry) :=
  xs = lead xs ++ .branch true a.symbol ::
    (lead (after xs) ++ [.branch false b.symbol]) ∧
  (lead xs).all writable = true ∧ (lead (after xs)).all writable = true

theorem pair {c : Caller} {entries : List LinkedEntry} {area : Area}
    {a b : LinkedEntry} {i j : Cpu} {w v : Writes}
    (checked : c.checked entries = true) (room : Separated c entries bottom s.sp area)
    (data : ∀ p x, s.mem p = some x → area p) (empty : s.saved = none)
    (lr : ReturnLink s.regs) (shape : connects c.ops a b)
    (ha : a ∈ entries) (hb : b ∈ entries)
    (pre : enter bottom c.origin c.ops s = some i) (aligned : i.sp%16 = 0)
    (first : Leaf area a i u w) (link : u.regs.r 30 = returnPc c.origin c.ops)
    (status : u.regs.r 0 = 0) (kept : scratch.kept i.regs u.regs)
    (post : resume bottom c.ops u = some j) (ready : j.sp%16 = 0)
    (last : Leaf area b j t v) (sp : t.sp = s.sp) (released : t.saved = none)
    (fp : t.regs.r 29 = s.regs.r 29) (back : t.regs.r 30 = s.regs.r 30)
    (ok : t.regs.r 0 = 0) (preserved : scratch.kept j.regs t.regs) :
    Recorded c entries bottom area s t [w,v] := by
  obtain ⟨r,h,rfl⟩ := Option.map_eq_some_iff.mp pre
  have k := (segmentKept shape.2.1 h).chain
    (scalarSet (d:=30) (by decide) (returnPc c.origin c.ops))
  have m := segmentKept shape.2.2 post
  refine ⟨checked,room,data,empty,?_,sp,released,fp,back,ok,lr,
    (k.chain kept).chain (m.chain preserved)⟩
  rw [shape.1,← back]
  exact .localOps h (.invoke ha aligned first link status (.localOps post (.tail hb ready last)))

#print axioms pair
end ArmBlock.Link
