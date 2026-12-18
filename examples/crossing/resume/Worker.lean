import Prefix

-- @ref LLP 0049.017.008#revision — only the local expression and
-- the decoded instruction step depend on the chosen transformation.
open Laser.Edit Laser.Edit.Prefix
namespace Resume

def action (op : Word → Word) (x : Word) : Option Word :=
  if x.toNat = 0 then none else some (op x)

def body (value : K.Expr) : K.Cmd :=
  K.check [] (K.seq [K.read 3 0 (K.get 2),K.set 4 (K.get 3),
    K.branch (K.eq (K.get 4) (K.lit 0)) (K.seq [K.ret (K.sub (K.len 0) (K.get 2))]) (K.seq []),
    K.store 1 (K.get 2) value])

def computes (value : K.Expr) (op : Word → Word) :=
  ∀ s : K.State, s.locals 4 < limit → value s = some (op (word (s.locals 4))).toNat

theorem runK {value : K.Expr} {op : Word → Word} (eq : computes value op)
    (v : Views) (cap : (v 0).len ≤ (v 1).len)
    (n i : Nat) (hi : i+n = (v 0).len) (h : Heap) (r : Nat → Nat) :
    K.follow (K.seq [K.ret (K.lit 0)]) (K.iterations 2 (body value) i n ⟨v,h,r⟩) =
      some (.done (walk (action op) n ((v 0).base+i) ((v 1).base+i) h)) := by
  induction n generalizing i h r with
  | zero => rfl
  | succ n ih =>
    have one : i < (v 0).len := by omega
    have two : i < (v 1).len := by omega
    have sub : (v 0).len-i = n+1 := by omega
    rw [K.iterations,walk]
    unfold computes at eq
    by_cases zero : (h ((v 0).base+i)).toNat = 0
    · simp [body,K.check,K.accepts,K.seq,K.follow,K.read,K.set,K.State.set,K.get,
        K.branch,K.eq,K.cmp,K.lit,K.ret,K.sub,K.len,K.binary,action,zero,one,sub,Nat.le_of_lt one]
    · let x := h ((v 0).base+i)
      let t := (((K.State.mk v h r).set 2 i).set 3 x.toNat).set 4 x.toNat
      have step : body value ((K.State.mk v h r).set 2 i) =
          some (.more {t with heap := write h ((v 1).base+i) (op x)}) := by
        simp [body,K.check,K.accepts,K.seq,K.follow,K.read,K.set,K.State.set,K.get,
          K.branch,K.eq,K.cmp,K.lit,K.store,eq,zero,one,two,word,t,x,
          show (h ((v 0).base+i)).toNat < limit from (h _).isLt]
      dsimp only
      rw [step,action,ite_eq_right zero]
      simp only [K.follow]
      exact ih (i+1) (by omega) _ _
end Resume
