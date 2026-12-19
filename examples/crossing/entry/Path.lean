-- @ref LLP 0049.019.004#carry-a-proof-across-schedules
import ArmEdit
namespace ArmBlock.Path
open Laser.Portable

-- Backward conditional targets are suggestions for the proof author. Every actual
-- successor, including one from an indirect transfer, must be checked.
def backwardTests (ws : Words) : List Nat :=
  (List.range ws.length).filterMap fun pc => do
    let dest ← match ← fetch ws pc with
      | .branch _ k | .zero _ k | .nonzero _ k => some k
      | _ => none
    guard (dest ≤ pc)
    return dest

inductive Exit where
  | cut (pc : Nat)
  | ret (pc : Nat)
  deriving DecidableEq

def Exit.pc : Exit → Nat | .cut k | .ret k => k

def Exit.checked (ws : Words) (cuts : List Nat) : Exit → Prop
  | .ret k => fetch ws k = some .ret
  | .cut k => k ∈ cuts ∧ ∃ a, fetch ws k = some a ∧ a ≠ .ret

abbrev Post := Exit → State → Writes → Prop

def Reaches (ws : Words) (cuts : List Nat) (e : Env) (pc : Nat) (s : State) (post : Post) :=
  ∃ exit t w, Exit.checked ws cuts exit ∧ Edit.Runs ws e pc s w exit.pc t ∧ post exit t w


-- The continuation gets the updated memory even if a later load
-- precedes the next cut. The final postcondition sees all prior writes.
def ordinary (e : Env) (pc : Nat) (s : State) (go : Env → Nat → State → Writes → Prop)
    (a : Op) : Prop :=
  match next e pc s a with
  | none => False
  | some (k,t) => go e k t []

-- @ref LLP 0049.017.010.003#share-the-edit-step-with-concrete-replay
-- Absence means use the ordinary step. An invalid edit is still
-- classified as an edit. It cannot fall back to ordinary execution.
structure Change where
  addr : Nat
  bytes : Nat
  state : State
  log : Writes

def change (e : Env) (s : State) : Op → Option Change
  | .pairStore d b a off =>
    let p := off.get s (s.r a)
    some ⟨p,32,s,Edit.pair p (s.v d) (s.v b)⟩
  | .pairStoreW d b a off =>
    let p := off.get s (s.r a)
    some ⟨p,8,s,Edit.pairW p (s.r d) (s.r b)⟩
  | .storePost d a off =>
    some ⟨s.r a,4,s.set a (off.get s (s.r a)),[(s.r a,s.low d)]⟩
  | .act (.store d a off) =>
    let p := off.get s (s.r a)
    if p = e.output then none else some ⟨p,4,s,[(p,s.low d)]⟩
  | _ => none

def step (e : Env) (pc : Nat) (s : State) (go : Env → Nat → State → Writes → Prop)
    (op : Op) : Prop :=
  match change e s op with
  | none => ordinary e pc s go op
  | some z =>
    s.result = none ∧ z.addr%4 = 0 ∧ z.addr+z.bytes ≤ 18446744073709551616 ∧
      go (Edit.replay e z.log) (pc+1) z.state z.log

instance stepDec (e pc s op) (go : Env → Nat → State → Writes → Prop)
    [∀ m j t v, Decidable (go m j t v)] : Decidable (step e pc s go op) := by
  unfold step
  split
  · unfold ordinary
    split <;> infer_instance
  · infer_instance

theorem noChange {e pc s op k t} (move : next e pc s op = some (k,t)) :
    change e s op = none := by
  cases op <;> first | rfl | contradiction | skip
  case act a =>
    cases a <;> try rfl
    case store d a off =>
      by_cases h : off.get s (s.r a) = e.output
      · simp [change,h]
      · simp [next,exec,guard,h] at move
        contradiction

def wp (ops : Code) (cuts : List Nat) (post : Post) :
    Nat → Bool → Env → Nat → State → Writes → Prop
  | 0, _, _, _, _, _ => False
  | fuel+1, entered, e, pc, s, acc =>
    match ops[pc]?.join with
    | none => False
    | some op =>
      if op = .ret then post (.ret pc) s acc
      else if entered ∧ pc ∈ cuts then post (.cut pc) s acc
      else step e pc s (fun mem k t w => wp ops cuts post fuel true mem k t (acc++w)) op

theorem consume {ws e pc s op go}
    (f : fetch ws pc = some op) (h : step e pc s go op) :
    ∃ k t w, Edit.Runs ws e pc s w k t ∧ go (Edit.replay e w) k t w := by
  have pureStep (a : Op) (eq : fetch ws pc = some a)
      (fwd : ordinary e pc s go a) :
      ∃ k t w, Edit.Runs ws e pc s w k t ∧ go (Edit.replay e w) k t w := by
    unfold ordinary at fwd
    split at fwd
    · contradiction
    · rename_i k t tr
      exact ⟨k,t,[],.plain eq tr .same,fwd⟩
  cases op with
  | pairStore d b a off =>
    obtain ⟨empty,align,bound,go⟩ := h
    refine ⟨pc+1,s,Edit.pair (off.get s (s.r a)) (s.v d) (s.v b),?_,go⟩
    rw [← List.append_nil (Edit.pair ..)]
    exact .store f empty rfl align bound .same
  | pairStoreW d b a off =>
    obtain ⟨empty,align,bound,go⟩ := h
    refine ⟨pc+1,s,Edit.pairW (off.get s (s.r a)) (s.r d) (s.r b),?_,go⟩
    rw [← List.append_nil (Edit.pairW ..)]
    exact .storeW f empty rfl align bound .same
  | storePost d a off =>
    obtain ⟨empty,align,bound,go⟩ := h
    exact ⟨pc+1,s.set a (off.get s (s.r a)),[(s.r a,s.low d)],
      .storePost f empty align bound .same,go⟩
  | act action =>
    cases action <;> try exact pureStep _ f h
    case store d a off =>
      by_cases eq : off.get s (s.r a) = e.output
      · apply pureStep _ f
        simpa only [step,change,ite_eq_left eq] using h
      · simp only [step,change,ite_eq_right eq] at h
        obtain ⟨empty,align,bound,go⟩ := h
        exact ⟨_,_,_,.storeAt f empty rfl eq align bound .same,go⟩
  | _ => exact pureStep _ f h

-- An accepted run has either stopped or exposes its actual first
-- transition and the remaining execution. This guards against both
-- path checkers agreeing on an incomplete list of edit instructions.
theorem covers {ws e pc s w k t} (run : Edit.Runs ws e pc s w k t) :
    (pc = k ∧ s = t ∧ w = []) ∨
    ∃ op, fetch ws pc = some op ∧ step e pc s (fun m j u v =>
      ∃ tail, w = v++tail ∧ Edit.Runs ws m j u tail k t) op := by
  cases run with
  | same => exact .inl ⟨rfl,rfl,rfl⟩
  | plain f move rest =>
    refine .inr ⟨_,f,?_⟩
    rw [step,noChange move]
    simp only [ordinary,move]
    exact ⟨_,rfl,rest⟩
  | store f empty addr align bound rest | storeW f empty addr align bound rest =>
    subst_vars
    exact .inr ⟨_,f,empty,align,bound,_,rfl,rest⟩
  | storePost f empty align bound rest =>
    exact .inr ⟨_,f,empty,align,bound,_,rfl,rest⟩
  | storeAt f empty addr away align bound rest =>
    refine .inr ⟨_,f,?_⟩
    simp only [step,change,addr,ite_eq_right away]
    exact ⟨empty,align,bound,_,rfl,rest⟩

theorem sound {ws cuts post fuel entered e pc s acc}
    (h : wp (decodeAll ws) cuts post fuel entered e pc s acc) :
    Reaches ws cuts e pc s (fun exit t w => post exit t (acc++w)) := by
  induction fuel generalizing entered e pc s acc with
  | zero => exact False.elim h
  | succ n ih =>
    rw [wp,lookup] at h
    cases f : fetch ws pc with
    | none => rw [f] at h; contradiction
    | some op =>
      rw [f] at h
      dsimp only at h
      split at h
      · rename_i r
        subst op
        exact ⟨.ret pc,s,[],f,.same,by simpa using h⟩
      · rename_i ne
        split at h
        · rename_i c
          exact ⟨.cut pc,s,[],⟨c.2,op,f,ne⟩,.same,by simpa using h⟩
        · obtain ⟨k,t,v,first,go⟩ := consume f h
          obtain ⟨exit,u,w,ok,run,last⟩ := ih go
          exact ⟨exit,u,_,ok,first.thenRun run,by simpa only [List.append_assoc] using last⟩


-- A caller that requires actual progress can demand the first step.
-- Self-edges satisfy this obligation, so a rank argument is still needed.
theorem departure {ws cuts post n e pc s}
    (h : wp (decodeAll ws) cuts post (n+1) false e pc s [])
    (live : fetch ws pc ≠ some .ret) :
    ∃ op, fetch ws pc = some op ∧
      step e pc s (fun mem k t w => wp (decodeAll ws) cuts post n true mem k t w) op := by
  rw [wp,lookup] at h
  cases f : fetch ws pc with
  | none => rw [f] at h; contradiction
  | some op =>
    have ne : op ≠ .ret := by intro eq; rw [eq] at f; contradiction
    exact ⟨op,rfl,by simpa only [f,ne,ite_false,Bool.false_eq_true,false_and,List.nil_append] using h⟩

-- Budget exhaustion is failure. The default admits straight-line paths
-- as long as the image. Longer paths can use sound with another budget.
theorem derive {ws cuts post e pc s}
    (h : wp (decodeAll ws) cuts post ws.length false e pc s []) :
    Reaches ws cuts e pc s post := sound h

-- Layout queries are computed on the linked words. A failed unique
-- choice is a proof obligation, never a default address.
def exactlyOne (xs : List Nat) (ok : xs.length = 1 := by decide +kernel) :=
  xs[0]'(by omega)

def returns (ws : Words) : List Nat :=
  (List.range ws.length).filter fun pc => decide (fetch ws pc = some .ret)

@[simp] theorem word32 (n : Nat) : W (W n) = W n := Nat.mod_mod _ _
@[simp] theorem wordLiteral (n : Nat) (h : n < 4294967296) : W n = n :=
  Nat.mod_eq_of_lt h
@[simp] theorem hi (x y : Nat) : (compare32 x y).test .hi = decide (x > y) := by
  apply Bool.eq_iff_iff.mpr
  simp [Flags.test,compare32]
  omega
@[simp] theorem equal (x y : Nat) : (compare32 x y).test .eq = decide (x = y) := by
  apply Bool.eq_iff_iff.mpr
  simp [Flags.test,compare32]
@[simp] theorem ne (x y : Nat) : (compare32 x y).test .ne = decide (x ≠ y) := by
  apply Bool.eq_iff_iff.mpr
  simp [Flags.test,compare32]

-- Keep modular subtraction opaque to numeral normalization until its
-- operands have been reduced. These are equations of the existing model.
def offset (x y : Nat) := X (x+18446744073709551616-y)
@[simp] theorem above (s p i) : Addr.get s p (.plus i) = X (p+i) := rfl
@[simp] theorem below (s p i) : Addr.get s p (.minus i) = offset p i := rfl

theorem rewind (p a b : Nat) (le : b ≤ a) (fits : b ≤ 18446744073709551616)
    (lim : p+(a-b) < 18446744073709551616) :
    offset (X (p+a)) b = p+(a-b) := by
  unfold offset X
  omega

macro "linked_path" : tactic => `(tactic| (
  apply derive
  conv in decodeAll _ => cbv
  conv in List.length _ => cbv))

macro "run_path" : tactic => `(tactic|
  simp [wp,step,change,ordinary,next,exec,Operand.get,State.low,State.set,State.vec,
    State.flags,clip,Option.join,guard,Edit.replay,Edit.pair,Edit.pairW, *])
end ArmBlock.Path
