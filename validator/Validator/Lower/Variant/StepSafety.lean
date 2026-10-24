import Validator.Lower.BufferFacts
import Validator.Lower.ScanSafety
import Validator.Showcase.Variant.StepProof

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] all paired-block loads are bounded.
namespace Validator.Lower.Variant
open Showcase
open Showcase.IdentStep (i imm eq)
open Showcase.IdentStep2
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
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

theorem block_inv (m : Mem) (a : Spec.Args) (h : Spec.Contract m a)
    (s : Showcase.State) (hi : ScanInv m a s) :
    ScanInv m a (eval spaceBlock s) ∧ ScanInv m a (eval identBlock s) := by
  have pad : Spec.byteAt m a a.n = 10 := h.padding a.n (by omega) (by omega)
  have ds : (spaceDistance s).toNat ≤ a.n-(s.x 1).toNat :=
    distance_bound m a s (fun j => Spec.space (Spec.byteAt m a j)) spaceDistance hi
      (by simp [pad,Spec.space]) (fun p e hp hpe hb he => space_distance s m a p e hi.mem hi.src hp hpe hb he)
  have di : (identDistance s).toNat ≤ a.n-(s.x 1).toNat :=
    distance_bound m a s (fun j => Spec.continues (Spec.byteAt m a j) (Spec.byteAt m a (j+1))) identDistance hi
      (by simp [pad,Spec.continues,Spec.letter]) (fun p e hp hpe hb he => ident_distance s m a p e hi.mem hi.src hp hpe hb he)
  obtain ⟨u,hu,hup,_,huf,hur⟩ := spaceBlock_correct 0 s hi.ready
  obtain ⟨v,hv,hvp,_,hvf,hvr⟩ := identBlock_correct 0 s hi.ready
  rw [eval_correct spaceBlock (by decide)] at hu
  rw [eval_correct identBlock (by decide)] at hv
  have hsu : eval spaceBlock s = u := Option.some.inj hu
  have hsv : eval identBlock s = v := Option.some.inj hv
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

theorem block_footprints (a : Showcase.Spec.Args) (s : Showcase.State)
    (hn : a.src.toNat+a.n+64 < 2^64) (h0 : s.x 0 = a.src) (hp : (s.x 1).toNat ≤ a.n) :
    Footprints a spaceBlock s ∧ Footprints a identBlock s := by
  have hz : s.x 1 = BitVec.ofNat 64 (s.x 1).toNat := by simp
  have hload : Span (sourceRegion a) (s.x 0+s.x 1) 16 := by
    rw [h0,hz]
    simpa using source_span a hn (s.x 1).toNat 0 16 hp (by decide)
  have hnext : Span (sourceRegion a) (s.x 0+s.x 1+16) 16 := by
    rw [h0,hz]
    exact source_span a hn (s.x 1).toNat 16 16 hp (by decide)
  have hone : (16#12).setWidth 64 = (16 : Addr) := rfl
  constructor
  · simpa only [spaceBlock,classify,advance,Showcase.IdentStep.advance,Showcase.block,List.foldr,i,Footprints,Footprint,
      eval,Showcase.Instr.eval,Showcase.State.setX,Showcase.IntOp.eval,Showcase.Arg.eval,
      Showcase.State.setV,if_pos rfl,↓reduceIte,true_and,and_true] using hload
  · simpa only [identBlock,classify,advance,Showcase.IdentStep.advance,Showcase.block,List.foldr,i,Footprints,Footprint,
      eval,Showcase.Instr.eval,Showcase.State.setX,Showcase.IntOp.eval,Showcase.Arg.eval,
      Showcase.State.setV,imm,hone,↓reduceIte,true_and,and_true] using And.intro hload hnext

theorem starts_footprints (a : Showcase.Spec.Args) (s : Showcase.State)
    (hn : a.src.toNat+a.n+64 < 2^64) (h0 : s.x 0 = a.src) (hp : (s.x 1).toNat ≤ a.n) :
    Footprints a starts s := by
  have hload : Span (sourceRegion a) (s.x 0+s.x 1) 16 := by
    have hz : s.x 1 = BitVec.ofNat 64 (s.x 1).toNat := by simp
    rw [h0,hz]
    simpa using source_span a hn (s.x 1).toNat 0 16 hp (by decide)
  simpa [starts,classify,Showcase.block,i,Footprints,Footprint,eval,Showcase.Instr.eval,
    Showcase.State.setX,Showcase.IntOp.eval,Showcase.Arg.eval,Span,Showcase.Width.bytes] using hload

theorem paired_safety (m : Mem) (a : Spec.Args) (b : Stmt)
    (body : ∀ s, ScanInv m a s → Footprints a b s ∧ ScanInv m a (eval b s))
    (s : Showcase.State) (hi : ScanInv m a s) :
    Footprints a (paired b) s ∧ ScanInv m a (eval (paired b) s) := by
  obtain ⟨hf,hu⟩ := body s hi
  constructor
  · change Footprints a b s ∧ _
    refine ⟨hf,?_⟩
    cases hc : (eq 5 16).eval (eval b s) with
    | false => simp [Footprints,hc]
    | true =>
      simp only [Footprints,hc,↓reduceIte]
      exact ⟨(body _ hu).1,trivial⟩
  · simp only [paired,eval]
    split
    · have hv := (body _ hu).2
      refine ⟨hv.mem,?_,?_,?_⟩
      · simpa [eval,i,Instr.eval,State.setX] using hv.src
      · simpa [eval,i,Instr.eval,State.setX] using hv.pos
      · simpa [eval,i,Instr.eval,State.setX,Ready] using hv.ready
    · exact hu

theorem body_safety (m : Mem) (a : Spec.Args) (h : Spec.Contract m a)
    (s : Showcase.State) (hi : ScanInv m a s) :
    (Footprints a spaceBody s ∧ ScanInv m a (eval spaceBody s)) ∧
    (Footprints a identBody s ∧ ScanInv m a (eval identBody s)) := by
  constructor
  · exact paired_safety m a spaceBlock (fun s hi =>
      ⟨(block_footprints a s h.srcNoWrap hi.src hi.pos).1,(block_inv m a h s hi).1⟩) s hi
  · exact paired_safety m a identBlock (fun s hi =>
      ⟨(block_footprints a s h.srcNoWrap hi.src hi.pos).2,(block_inv m a h s hi).2⟩) s hi

#print axioms body_safety
end Validator.Lower.Variant
