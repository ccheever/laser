import LaserCheck.EditOutcome

-- @ref LLP 0049.014.003#revision — a command uses a computable
-- function. Returning from it requires evidence for this exact call.
namespace Laser.Edit

def Executed (p : Problem) (c : Caller) (a : Input) (out : Answer) : Prop :=
  c.layout p ∧ valid c.toProfile a.views ∧
  match dispatch (K.start a) c.guards with
  | none => False
  | some (.stop n) => out = ⟨n,a.heap⟩
  | some .enter => p.allows (c.args a) ∧ p.agrees (c.args a) out

structure Service (p : Problem) (c : Caller) where
  invoke : Input → Option Answer
  sound : ∀ a out, invoke a = some out → Executed p c a out

private instance (p : Profile) (v : Views) : Decidable (valid p v) := by
  unfold valid
  infer_instance

variable {p : Problem} {c : Caller} {spec : Input → Decision} {expect : Input → Answer}

def Connected.service (h : Connected p c spec expect) : Service p c where
  invoke a := if valid c.toProfile a.views then some (expect a) else none
  sound := by
    intro a out e
    split at e
    next hv =>
      cases Option.some.inj e
      obtain ⟨route,allows⟩ := h.1.2.2 a hv
      refine ⟨h.1.1,hv,?_⟩
      rw [route]
      have agreement := h.2 a hv
      cases eq : spec a with
      | stop n => rw [eq] at agreement; exact agreement
      | enter => rw [eq] at agreement; exact ⟨allows eq,agreement⟩
    next => contradiction

theorem Connected.invoke (h : Connected p c spec expect) (a : Input)
    (hv : valid c.toProfile a.views) : h.service.invoke a = some (expect a) := by
  simp [Connected.service,hv]

-- A callable total on valid views cannot substitute a different result.
-- Different successful step budgets in the same machine give one answer.
theorem Arm.uniqueRun {code : Arm.Code} {v : Views} {s : Arm.State} {pc n m : Nat}
    {a b : Answer} (l : Arm.run code v n pc s = some a)
    (r : Arm.run code v m pc s = some b) : a = b := by
  induction n generalizing s pc m with
  | zero => simp [Arm.run] at l
  | succ n ih =>
    cases m with
    | zero => simp [Arm.run] at r
    | succ m =>
      cases e : code.ops[pc]? with
      | none => simp [Arm.run,e] at l
      | some op =>
        by_cases ret : op = .ret
        · subst op
          simp only [Arm.run,e] at l r
          exact Option.some.inj (l.symm.trans r)
        cases k : Arm.step code.edit v pc s op with
        | none => cases op <;> simp [Arm.run,e,k] at l ret
        | some z =>
          cases op <;> first | contradiction | (simp [Arm.run,e,k] at l r; exact ih l r)

theorem Problem.unique {x : Input} {a b : Answer}
    (l : p.agrees x a) (r : p.agrees x b) : a = b := by
  obtain ⟨ops,h,one⟩ := l.2
  obtain ⟨ops',k,two⟩ := r.2
  cases Option.some.inj (h.symm.trans k)
  let q : Nat → Arm.Q := fun _ => ⟨0,0,0,0⟩
  obtain ⟨_,lt⟩ := one q
  obtain ⟨_,rt⟩ := two q
  exact Arm.uniqueRun lt rt

def Service.Total (svc : Service p c) :=
  ∀ a, valid c.toProfile a.views → ∃ b, svc.invoke a = some b

theorem Connected.same (h : Connected p c spec expect) (svc : Service p c) (ht : svc.Total) :
    svc.invoke = h.service.invoke := by
  funext x
  by_cases v : valid c.toProfile x.views
  · obtain ⟨out,eq⟩ := ht x v
    rw [eq,h.invoke x v]
    have right := (svc.sound x out eq).2.2
    rw [(h.1.2.2 x v).1] at right
    have left := h.2 x v
    cases e : spec x with
    | stop n => rw [e] at left right; exact congrArg some (right.trans left.symm)
    | enter => rw [e] at left right; exact congrArg some (Problem.unique right.2 left)
  · simp [Connected.service,v]
    cases e : svc.invoke x with
    | none => rfl
    | some out => exact False.elim (v (svc.sound x out e).2.1)

namespace K
def wideTimes := binary fun x y => some ((x*y)%(2^64))
def flag (i : Nat) : Pred := fun s => some (s.locals i != 0)
def invert (p : Pred) : Pred := fun s => (p s).map (!·)
def putFlag (i : Nat) (p : Pred) : Cmd := fun s => do
  return .more (s.set i (if ← p s then 1 else 0))

def State.bindView (s : State) (d : Nat) (v : View) : State :=
  {s with views := fun i => if i = d then v else s.views i}

def aliasView (d j : Nat) : Cmd := fun s => some (.more (s.bindView d (s.views j)))
def part (tail : Bool) (d j : Nat) (size : Expr) : Cmd := fun s => do
  let n ← size s
  let v := s.views j
  if n ≤ v.len then
    let u := if tail then View.mk (v.base+n) (v.len-n) else View.mk v.base n
    return .more (s.bindView d u)
  else none

abbrev Hook := Input → Option Answer
def actual (s : State) (order : List Nat) : Input :=
  ⟨fun i => match order[i]? with | some j => s.views j | none => ⟨0,0⟩,s.heap⟩
def call (hook : Hook) (d : Nat) (order : List Nat) : Cmd := fun s => do
  let out ← hook (actual s order)
  return .more {s.set d out.status with heap := out.heap}

inductive Mode where
  | scalar | read | edit
  deriving DecidableEq
structure Client (target : Problem) (parent : Caller) where
  params : List Mode
  wide : Bool
  body : Hook → Nat → Cmd
-- ABI-valid arguments have word-sized scalars and lengths. The ABI,
-- lexical loans and the physical representation remain external.
inductive Arg where
  | scalar (n : Nat) | read (v : View) | edit (v : View)
def Arg.mode : Arg → Mode
  | .scalar _ => .scalar | .read _ => .read | .edit _ => .edit
def Client.start (f : Client p c) (args : List Arg) (a : Heap) : Option State :=
  if args.map Arg.mode == f.params then
    some ⟨fun i => match args[i]? with
           | some (.read v) | some (.edit v) => v
           | _ => ⟨0,0⟩,
          a, fun i => match args[i]? with | some (.scalar n) => n | _ => 0⟩
  else none

def Client.run (f : Client p c) (service : Service p c) := f.body service.invoke
def Client.apply (f : Client p c) (svc : Service p c) (fuel : Nat)
    (args : List Arg) (heap : Heap) : Option Result := do
  let s ← f.start args heap
  f.run svc fuel s

-- @ref LLP 0049.017.008#revision — an earlier client can itself be
-- called with the caller's current values and heap. Fresh locals never
-- escape. Only a completed word return resumes the original frame.
inductive Slot where
  | scalar (i : Nat) | read (i : Nat) | edit (i : Nat)

def Slot.argument (s : State) : Slot → Arg
  | .scalar i => .scalar (s.locals i)
  | .read i => .read (s.views i)
  | .edit i => .edit (s.views i)

def resume (s : State) (dst : Nat) : Option Result → Option Result
  | some (.done a) =>
    if a.status < limit then some (.more {s.set dst a.status with heap := a.heap}) else none
  | _ => none

def Client.enter (f : Client p c) (hook : Hook) (fuel dst : Nat)
    (slots : List Slot) : Cmd := fun s =>
  if f.wide then none else
    resume s dst (do
      let child ← f.start (slots.map (Slot.argument s)) s.heap
      f.body hook fuel child)

theorem Client.enter_apply (f : Client p c) (svc : Service p c) (fuel dst : Nat)
    (slots : List Slot) (s : State) (narrow : f.wide = false) :
    f.enter svc.invoke fuel dst slots s =
    resume s dst (f.apply svc fuel (slots.map (Slot.argument s)) s.heap) := by
  unfold Client.enter
  rw [narrow]
  rfl

theorem Client.substitute (f : Client p c) (h : Connected p c spec expect)
    (svc : Service p c) (ht : svc.Total) : f.apply svc = f.apply h.service := by
  unfold Client.apply Client.run
  rw [h.same svc ht]
end K
end Laser.Edit
