import Validator.Lower.ImagePaths
import Validator.Lower.Loops

/-!
[inferred] A loop's code survives every iteration; recursion follows source fuel.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — backward-edge fetches.
-/
namespace Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem loop_framed (base : Addr) (out : Region) (start : Nat)
    (c : Showcase.Cond) (b : Showcase.Stmt) (hb : loopFree b = true)
    (hh : Segment start (loopHead c b))
    (j : Fin IdentImage.words.length) (hj : j.val = start+2+(code b).length)
    (hi : IdentImage.intended[j.val]'(by have := j.isLt; simpa [IdentImage.words, IdentImage.intended] using this) = loopBack b)
    (body_frame : ∀ s, s.pc = base+BitVec.ofNat 64 (4*(start+2)) →
      FramedPath base out (trace b s) s)
    (f : Nat) (s : Arm64.State) (is : List Arm64.Instr)
    (hpc : s.pc = base+BitVec.ofNat 64 (4*start)) (he : loopPath f c b s = some is) :
    FramedPath base out is s := by
  induction f generalizing s is with
  | zero =>
    cases hc : c.eval (view s) with
    | true => simp [loopPath,hc] at he
    | false =>
      have hx : is = loopHead c b := by simpa [loopPath,hc] using he.symm
      rw [hx]
      exact head_framed base out start c _ s hh hpc
  | succ f ih =>
    cases hc : c.eval (view s) with
    | false =>
      have hx : is = loopHead c b := by simpa [loopPath,hc] using he.symm
      rw [hx]
      exact head_framed base out start c _ s hh hpc
    | true =>
      cases ht : loopPath f c b (loopNext c b s) with
      | none => simp [loopPath,hc,ht] at he
      | some tail =>
        have hx : is = loopHead c b ++ trace b (execList (loopHead c b) s) ++ [loopBack b] ++ tail := by
          simpa [loopPath,hc,ht] using he.symm
        have hphead : (execList (loopHead c b) s).pc = base+BitVec.ofNat 64 (4*(start+2)) := by
          rw [loopHead,head_pc,hc]; simp [hpc,Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
        have hpback : (execList (trace b (execList (loopHead c b) s)) (execList (loopHead c b) s)).pc =
            base+BitVec.ofNat 64 (4*j.val) := by
          rw [trace_pc b hb, hphead, hj]
          simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
        rw [hx,framed_append,framed_append,framed_append]
        refine ⟨⟨⟨head_framed base out start c _ s hh hpc,body_frame _ hphead⟩,?_⟩,?_⟩
        · exact jump_framed base out j _ _ hi hpback
        · have hn : (loopNext c b s).pc = base+BitVec.ofNat 64 (4*start) :=
            (loopNext_pc c b hb s hc).trans hpc
          simpa [loopNext] using ih (loopNext c b s) tail hn ht

#print axioms loop_framed
end Validator.Lower
