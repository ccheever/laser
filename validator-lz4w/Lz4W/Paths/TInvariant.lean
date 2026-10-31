import Lz4W.Paths.TFinish
import Lz4W.Paths.TAbstract

/-! [inferred] Re-establish the shared invariant after exact match completion.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — one invariant at every cut.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

theorem capacity_invariant (c : Context) (a : Abstract.State) (off len : Nat) (s t : State)
    (h : LoopInv c .matchCopy a s) (ha : a.phase = .matchCopy off len)
    (hover : c.args.cap < a.out.size+len) (seg : Segment c s t 3)
    (hm : t.mem = s.mem) (hloc : t.pc = pc c 234) :
    LoopInv c (.refused .matchCapacity) {a with phase := .refuse} t := by
  have answer : c.answer = none := by
    rw [←h.answer]
    exact resume_match_over c.input c.args.cap a off len ha hover
  refine {
    limits := h.limits
    position := h.position
    capacity := h.capacity
    lastBound := h.lastBound
    location := hloc
    phase := trivial
    guards := trivial
    scalars := trivial
    phaseRegs := trivial
    source := ?_
    historyBytes := ?_
    image := ?_
    frame := frame_trans h.frame seg.frame
    abi := abi_trans h.abi seg.abi
    answer := ?_ }
  · rw [hm]; exact h.source
  · rw [hm]; exact h.historyBytes
  · rw [hm]; exact h.image
  · rw [answer]
    exact resume_refused _ _ _ rfl

theorem completed_invariant (c : Context) (a : Abstract.State) (off len : Nat) (s t : State) (count : Nat)
    (h : LoopInv c .matchCopy a s) (ha : a.phase = .matchCopy off len)
    (ho : 0 < off) (hh : off ≤ a.out.size) (hc : a.out.size+len ≤ c.args.cap)
    (seg : Segment c s t count) (hr : CopyRegs c a off len len t)
    (hb : bytes t.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len).size =
      a.out ++ Lz4Spec.matchBytes a.out off len)
    (hpos : a.pos < c.args.n) (hloc : t.pc = pc c 19) :
    LoopInv c .token (afterMatch a off len) t := by
  refine {
    limits := h.limits
    position := h.position
    capacity := ?_
    lastBound := ?_
    location := hloc
    phase := trivial
    guards := hpos
    scalars := ?_
    phaseRegs := trivial
    source := (source_of_frame c.contract.srcNoWrap c.contract.dataDisjoint seg.frame).trans h.source
    historyBytes := hb
    image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image seg.frame
    frame := frame_trans h.frame seg.frame
    abi := abi_trans h.abi seg.abi
    answer := ?_ }
  · simpa only [afterMatch,ByteArray.size_append,Lz4Spec.matchBytes_size] using hc
  · intro start hs
    change some a.out.size = some start at hs
    have eq : start = a.out.size := (Option.some.inj hs).symm
    subst start
    simp only [afterMatch,ByteArray.size_append,Lz4Spec.matchBytes_size]
    omega
  · exact ⟨hr.input,hr.inputEnd,by simpa only [afterMatch,ByteArray.size_append,Lz4Spec.matchBytes_size] using hr.output,
      hr.outputEnd,hr.outputBase,hr.matchStart,hr.inputMargin,hr.outputMargin⟩
  · exact (resume_after_match c.input c.args.cap a off len ha ho hh hc).symm.trans h.answer

theorem match_end_invariant (c : Context) (a : Abstract.State) (off len : Nat) (s t : State) (count : Nat)
    (h : LoopInv c .matchCopy a s) (ha : a.phase = .matchCopy off len)
    (ho : 0 < off) (hh : off ≤ a.out.size) (hc : a.out.size+len ≤ c.args.cap)
    (seg : Segment c s t count)
    (hb : bytes t.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len).size =
      a.out ++ Lz4Spec.matchBytes a.out off len)
    (hpos : a.pos = c.args.n) (hloc : t.pc = pc c 234) :
    LoopInv c (.refused .matchAtEnd) {(afterMatch a off len) with phase := .refuse} t := by
  have answer : c.answer = none := by
    rw [←h.answer,resume_after_match c.input c.args.cap a off len ha ho hh hc]
    apply resume_token_at_end _ _ _ rfl
    simpa only [Context.input,bytes_size,afterMatch] using hpos
  refine {
    limits := h.limits
    position := h.position
    capacity := ?_
    lastBound := ?_
    location := hloc
    phase := trivial
    guards := trivial
    scalars := trivial
    phaseRegs := trivial
    source := (source_of_frame c.contract.srcNoWrap c.contract.dataDisjoint seg.frame).trans h.source
    historyBytes := hb
    image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image seg.frame
    frame := frame_trans h.frame seg.frame
    abi := abi_trans h.abi seg.abi
    answer := ?_ }
  · simpa only [afterMatch,ByteArray.size_append,Lz4Spec.matchBytes_size] using hc
  · intro start hs
    change some a.out.size = some start at hs
    have eq : start = a.out.size := (Option.some.inj hs).symm
    subst start
    simp only [afterMatch,ByteArray.size_append,Lz4Spec.matchBytes_size]
    omega
  · rw [answer]
    exact resume_refused _ _ _ rfl

#print axioms capacity_invariant
#print axioms completed_invariant
#print axioms match_end_invariant
end Lz4W.Paths.T
