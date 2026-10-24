import Validator.Lower.BufferFacts
import Validator.Lower.Loops

/-!
[inferred] The sentinel bounds every intermediate cursor, not only the result.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — bounds at all loop iterations.
-/
namespace Validator.Lower
open Showcase Showcase.IdentStep
set_option maxRecDepth 8192
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure ScanInv (m : Mem) (a : Spec.Args) (s : Showcase.State) : Prop where
  mem : s.mem = m
  src : s.x 0 = a.src
  pos : (s.x 1).toNat ≤ a.n
  ready : Ready s

theorem distance_bound (m : Mem) (a : Spec.Args) (s : Showcase.State) (keep : Nat → Bool)
    (d : Showcase.State → U64) (hi : ScanInv m a s) (sentinel : keep a.n = false)
    (classify : ∀ p e, s.x 1 = BitVec.ofNat 64 p → p ≤ e →
      (∀ j, p ≤ j → j < e → keep j = true) → keep e = false →
      (d s).toNat = min 16 (e-p)) : (d s).toNat ≤ a.n-(s.x 1).toNat := by
  let p := (s.x 1).toNat
  let e := Spec.scan keep (a.n-p) p
  have hb := scan_bounds keep (a.n-p) p
  change p ≤ e ∧ e ≤ p+(a.n-p) at hb
  have hp : p ≤ a.n := hi.pos
  have hd := classify p e (by simp [p]) hb.1
    (by intro j hj he; exact scan_before keep (a.n-p) p j hj he)
    (scan_boundary keep (a.n-p) p (by rw [show p+(a.n-p) = a.n by omega]; exact sentinel))
  change (d s).toNat ≤ a.n-p
  omega

theorem body_inv (m : Mem) (a : Spec.Args) (h : Spec.Contract m a)
    (s : Showcase.State) (hi : ScanInv m a s) :
    ScanInv m a (eval spaceBody s) ∧ ScanInv m a (eval identBody s) := by
  have pad : Spec.byteAt m a a.n = 10 := h.padding a.n (by omega) (by omega)
  have ds : (spaceDistance s).toNat ≤ a.n-(s.x 1).toNat :=
    distance_bound m a s (fun j => Spec.space (Spec.byteAt m a j)) spaceDistance hi
      (by simp [pad,Spec.space]) (fun p e hp hpe hb he => space_distance s m a p e hi.mem hi.src hp hpe hb he)
  have di : (identDistance s).toNat ≤ a.n-(s.x 1).toNat :=
    distance_bound m a s (fun j => Spec.continues (Spec.byteAt m a j) (Spec.byteAt m a (j+1))) identDistance hi
      (by simp [pad,Spec.continues,Spec.letter]) (fun p e hp hpe hb he => ident_distance s m a p e hi.mem hi.src hp hpe hb he)
  obtain ⟨u,hu,hup,_,huf,hur⟩ := spaceBody_correct 0 s hi.ready
  obtain ⟨v,hv,hvp,_,hvf,hvr⟩ := identBody_correct 0 s hi.ready
  rw [eval_correct spaceBody (by decide)] at hu
  rw [eval_correct identBody (by decide)] at hv
  have hsu : eval spaceBody s = u := Option.some.inj hu
  have hsv : eval identBody s = v := Option.some.inj hv
  rw [hsu,hsv]
  constructor
  · refine ⟨huf.1.trans hi.mem,huf.2.1.trans hi.src,?_,hur⟩
    rw [hup,BitVec.toNat_add]
    have hm := Nat.mod_le ((s.x 1).toNat+(spaceDistance s).toNat) (2^64)
    have hp := hi.pos
    omega
  · refine ⟨hvf.1.trans hi.mem,hvf.2.1.trans hi.src,?_,hvr⟩
    rw [hvp,BitVec.toNat_add]
    have hm := Nat.mod_le ((s.x 1).toNat+(identDistance s).toNat) (2^64)
    have hp := hi.pos
    omega

theorem loop_safe (a : Spec.Args) (c : Cond) (b : Stmt) (hb : loopFree b = true)
    (inv : Showcase.State → Prop)
    (body : ∀ s, inv s → Footprints a b s ∧ inv (eval b s))
    (f : Nat) (s : Arm64.State) (xs : List Arm64.Instr)
    (hi : inv (view s)) (he : loopPath f c b s = some xs) :
    SafePath a xs s ∧ inv (view (execList xs s)) := by
  induction f generalizing s xs with
  | zero =>
    cases hc : c.eval (view s) with
    | true => simp [loopPath,hc] at he
    | false =>
      have hx : xs = loopHead c b := by simpa [loopPath,hc] using he.symm
      rw [hx]
      exact ⟨safe_head _ _ _ _,by simpa using hi⟩
  | succ f ih =>
    cases hc : c.eval (view s) with
    | false =>
      have hx : xs = loopHead c b := by simpa [loopPath,hc] using he.symm
      rw [hx]
      exact ⟨safe_head _ _ _ _,by simpa using hi⟩
    | true =>
      cases ht : loopPath f c b (loopNext c b s) with
      | none => simp [loopPath,hc,ht] at he
      | some tail =>
        have hx : xs = loopHead c b ++ trace b (execList (loopHead c b) s) ++ [loopBack b] ++ tail := by
          simpa [loopPath,hc,ht] using he.symm
        have hn : inv (view (loopNext c b s)) := by rw [loopNext_view c b hb]; exact (body _ hi).2
        obtain ⟨htsafe,hti⟩ := ih (loopNext c b s) tail hn ht
        rw [hx]
        constructor
        · rw [safe_append,safe_append,safe_append]
          refine ⟨⟨⟨safe_head _ _ _ _,?_⟩,safe_jump _ _ _⟩,?_⟩
          · apply trace_safe a b hb
            simpa using (body _ hi).1
          · simpa [loopNext] using htsafe
        · simpa [loopNext] using hti

#print axioms distance_bound
#print axioms body_inv
#print axioms loop_safe
end Validator.Lower
