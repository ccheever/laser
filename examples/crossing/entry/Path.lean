-- @ref LLP 0049.019.004#carry-a-proof-across-schedules
import ArmEdit
namespace ArmBlock.Path
open Laser.Portable

abbrev Code := List (Option Op)
def decodeAll (ws : Words) : Code := (List.range ws.length).map (fetch ws)

theorem lookup (ws : Words) (pc : Nat) : (decodeAll ws)[pc]?.join = fetch ws pc := by
  rw [decodeAll,List.getElem?_map]
  by_cases h : pc < ws.length
  · rw [List.getElem?_range h]; rfl
  · rw [List.getElem?_eq_none (by simp; omega),fetch,
      List.getElem?_eq_none (by omega)]
    rfl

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

def step (e : Env) (pc : Nat) (s : State) (go : Env → Nat → State → Writes → Prop) :
    Op → Prop
  | .pairStore d b a off =>
    let p := off.get s (s.r a)
    let w := Edit.pair p (s.v d) (s.v b)
    s.result = none ∧ p%4 = 0 ∧ p+32 ≤ 18446744073709551616 ∧
      go (Edit.replay e w) (pc+1) s w
  -- @ref LLP 0049.019.005#reuse-facts-through-memory-edits
  | .pairStoreW d b a off =>
    let p := off.get s (s.r a)
    let w := Edit.pairW p (s.r d) (s.r b)
    s.result = none ∧ p%4 = 0 ∧ p+8 ≤ 18446744073709551616 ∧
      go (Edit.replay e w) (pc+1) s w
  | .storePost d a off =>
    let w := [(s.r a,s.low d)]
    s.result = none ∧ s.r a%4 = 0 ∧ s.r a+4 ≤ 18446744073709551616 ∧
      go (Edit.replay e w) (pc+1) (s.set a (off.get s (s.r a))) w
  | op => ordinary e pc s go op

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
  | _ => exact pureStep _ f h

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
  simp [wp,step,ordinary,next,exec,Operand.get,State.low,State.set,State.vec,
    State.flags,clip,Option.join,guard,Edit.replay,Edit.pair,Edit.pairW, *])
end ArmBlock.Path
