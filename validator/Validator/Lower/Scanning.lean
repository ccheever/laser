import Validator.Lower.LoopFetch
import Validator.Lower.ScanSafety

/-!
[inferred] The same selected paths carry both code frames and address safety.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — safe scanning composition.
-/
namespace Validator.Lower
open Showcase.IdentStep
set_option maxRecDepth 8192
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
theorem scanning_with_safety (a : Showcase.Spec.Args) (base : Addr) (out : Region) (start : Nat)
    (b : Showcase.Stmt) (hb : loopFree b = true)
    (hinit : Segment start (lower (.mov 5 (imm 16))))
    (hh : Segment (start+1) (loopHead (eq 5 16) b))
    (j : Fin IdentImage.words.length) (hj : j.val = start+3+(code b).length)
    (hi : IdentImage.intended[j.val]'(by have := j.isLt; simpa [IdentImage.words, IdentImage.intended] using this) = loopBack b)
    (bf : ∀ s, s.pc = base+BitVec.ofNat 64 (4*(start+3)) → FramedPath base out (trace b s) s)
    (inv : Showcase.State → Prop)
    (body_safe : ∀ s, inv s → Footprints a b s ∧ inv (eval b s))
    (f : Nat) (s : Arm64.State) (t : Showcase.State) (hinv : inv (view s))
    (hpc : s.pc = base+BitVec.ofNat 64 (4*start))
    (init_inv : ∀ s, inv s → inv (s.setX 5 16))
    (he : Showcase.exec f (scanning b) (view s) = some t) :
    ∃ is, view (execList is s) = t ∧
      (execList is s).pc = base + BitVec.ofNat 64 (4*(start+(code b).length+4)) ∧
      is.length ≤ ((code b).length+3)*f+3 ∧ FramedPath base out is s ∧
      SafePath a is s ∧ inv (view (execList is s)) := by
  let init := lower (.mov 5 (imm 16))
  let u := execList init s
  have hv : view u = Showcase.Instr.eval (view s) (.mov 5 (imm 16)) := mov_correct _ _ s
  have hu : u.pc = base+BitVec.ofNat 64 (4*(start+1)) := by
    rw [(lower_pc (.mov 5 (imm 16)) s), hpc]
    simp [lower,imm,Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  have hw : Showcase.exec f (.while (eq 5 16) b) (view u) = some t := by
    simpa [scanning,i,hv] using he
  obtain ⟨is,hpath,hs,hend,hlen⟩ := loop_simulation (eq 5 16) b hb f u t hw
  have hf := loop_framed base out (start+1) (eq 5 16) b hb hh j (by omega) hi
    (by intro v hp; apply bf v; simpa [Nat.add_assoc] using hp) f u is hu hpath
  have hui : inv (view u) := by
    rw [hv]
    exact init_inv (view s) hinv
  have hsafe := loop_safe a (eq 5 16) b hb inv body_safe f u is hui hpath
  refine ⟨init++is, by simpa [u] using hs, ?_, ?_, ?_, ?_, ?_⟩
  · rw [execList_append,hend,hu]
    simp only [BitVec.add_assoc, ← BitVec.ofNat_add]
    congr 2
    omega
  · have hl : init.length = 1 := rfl
    simp only [List.length_append,hl]
    omega
  · rw [framed_append]
    exact ⟨segment_framed base out start init hinit (by decide) s hpc,hf⟩
  · rw [safe_append]
    exact ⟨by simp [init,lower,imm,SafePath,accesses],hsafe.1⟩
  · simpa only [execList_append] using hsafe.2

theorem space_scanning_safe (m : Mem) (a : Showcase.Spec.Args) (hc : Showcase.Spec.Contract m a)
    (base : Addr) (out : Region) (f : Nat) (s : Arm64.State) (t : Showcase.State)
    (hinv : ScanInv m a (view s)) (hpc : s.pc = base+32)
    (he : Showcase.exec f (scanning spaceBody) (view s) = some t) :
    ∃ is, view (execList is s) = t ∧ (execList is s).pc = base+96 ∧
      is.length ≤ 15*f+3 ∧ FramedPath base out is s ∧
      SafePath a is s ∧ ScanInv m a (view (execList is s)) := by
  simpa [show (code spaceBody).length = 12 by decide] using
    scanning_with_safety a base out 8 spaceBody (by decide) (by decide) (by decide)
      ⟨23,by decide⟩ (by decide) (by decide) (spaceBody_framed base out)
      (ScanInv m a) (by
        intro v hi
        exact ⟨(body_footprints a v hc.srcNoWrap hi.src hi.pos).1,
          (body_inv m a hc v hi).1⟩)
      f s t hinv hpc (by
        intro v hi
        exact ⟨hi.mem,by simpa [Showcase.State.setX] using hi.src,
          by simpa [Showcase.State.setX] using hi.pos,by simpa [Showcase.State.setX,Ready] using hi.ready⟩) he

theorem ident_scanning_safe (m : Mem) (a : Showcase.Spec.Args) (hc : Showcase.Spec.Contract m a)
    (base : Addr) (out : Region) (f : Nat) (s : Arm64.State) (t : Showcase.State)
    (hinv : ScanInv m a (view s)) (hpc : s.pc = base+160)
    (he : Showcase.exec f (scanning identBody) (view s) = some t) :
    ∃ is, view (execList is s) = t ∧ (execList is s).pc = base+288 ∧
      is.length ≤ 31*f+3 ∧ FramedPath base out is s ∧
      SafePath a is s ∧ ScanInv m a (view (execList is s)) := by
  simpa [show (code identBody).length = 28 by decide] using
    scanning_with_safety a base out 40 identBody (by decide) (by decide) (by decide)
      ⟨71,by decide⟩ (by decide) (by decide) (identBody_framed base out)
      (ScanInv m a) (by
        intro v hi
        exact ⟨(body_footprints a v hc.srcNoWrap hi.src hi.pos).2,
          (body_inv m a hc v hi).2⟩)
      f s t hinv hpc (by
        intro v hi
        exact ⟨hi.mem,by simpa [Showcase.State.setX] using hi.src,
          by simpa [Showcase.State.setX] using hi.pos,by simpa [Showcase.State.setX,Ready] using hi.ready⟩) he

#print axioms scanning_with_safety
#print axioms space_scanning_safe
#print axioms ident_scanning_safe
end Validator.Lower
