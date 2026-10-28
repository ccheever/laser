import S6.LexSpans.SpaceIR
import S6.LexSpans.SpaceSource
import S6.LexSpans.CursorJoint

/-!
[inferred] The whitespace cursor and tab flag are paired at each real loop
header. The common cursor induction yields the same stopping byte and preserves
every root heap byte/init bit and unaffected source local.
-- @ref LLP 0002.003.001#8-the-s6-pilot — close the actual whitespace loop, including calls and tab handling.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare.CoreRules S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure SpacePair (a : EntryInput) (memory : Mem) (begin finish : Nat) (origin : Scope)
    (frame : Frame) (state : State) (source : Scope) (cursor : Nat) : Prop where
  ir : SpaceIR.Inv a memory begin finish frame state cursor
  tab : ∃ flag, SpaceSource a source cursor finish flag ∧ frame.read state "tab@5805" = .ok (.bool flag)
  locals : S6.ScanLine.LocalEffect ["pos","tab"] origin source
  memory : state.mem = source.context.heap.mem
  initialized : state.initialized = source.context.heap.initialized

variable {c : Config}

theorem space_pair_prepare (pair : SpacePair a memory begin finish origin c.frame c.state source cursor) :
    ∃ t, Checked lexerS3 a RootPhysical.spacePrep c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect RootPhysical.keep c.frame c.state t.state ∧
      SpacePair a memory begin finish origin t.frame t.state source cursor ∧
      evalBool t.frame t.state RootPhysical.spaceCond = .ok (RootPhysical.Space.test a memory finish cursor) := by
  obtain ⟨flag,sourceHeader,tabRead⟩ := pair.tab
  obtain ⟨t,checked,frame,effect,next,truth,tab⟩ := SpaceIR.prepare_exact a memory begin finish c cursor pair.ir flag tabRead
  exact ⟨t,checked,frame,effect,⟨next,⟨flag,sourceHeader,tab⟩,pair.locals,
    effect.1.2.1.trans pair.memory,effect.1.2.2.1.trans pair.initialized⟩,truth⟩

theorem space_pair_advance (pair : SpacePair a memory begin finish origin c.frame c.state source cursor)
    (test : RootPhysical.Space.test a memory finish cursor = true) :
    cursor < finish ∧ ∃ t final, Checked lexerS3 a RootPhysical.spaceBody c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect RootPhysical.keep c.frame c.state t.state ∧
      SpacePair a memory begin finish origin t.frame t.state final (cursor+1) ∧
      BodyPath fullLayouts fullProgram spaceBody source .normal final := by
  obtain ⟨flag,sourceHeader,tabRead⟩ := pair.tab
  obtain ⟨inside,t,checked,frame,effect,next,tab⟩ := SpaceIR.advance_exact a memory begin finish c cursor pair.ir flag tabRead test
  have same : source.context.heap.mem = memory := pair.memory.symm.trans pair.ir.2.2.2.1
  let isTab := source.context.heap.mem (a.source+BitVec.ofNat 64 cursor) == 9#8
  let final := spaceScope source cursor isTab
  have localEffect : S6.ScanLine.LocalEffect ["pos","tab"] source final := space_scope_effect
  refine ⟨inside,t,final,checked,frame,effect,
    ⟨next,⟨flag || isTab,sourceHeader.advance,?_⟩,pair.locals.trans localEffect,
      (effect.1.2.1.trans pair.memory).trans (congrArg State.mem localEffect.heap).symm,
      (effect.1.2.2.1.trans pair.initialized).trans (congrArg State.initialized localEffect.heap).symm⟩,?_⟩
  · simpa only [isTab,same] using tab
  · exact (space_body_source sourceHeader inside pair.ir.2.2.2.2.2.2.1).to_path

theorem space_pair_test (helpers : Joint.HelpersReady)
    (pair : SpacePair a memory begin finish origin c.frame c.state source cursor) :
    ExprPath fullLayouts fullProgram spaceCondition source (.bool (RootPhysical.Space.test a memory finish cursor)) source := by
  obtain ⟨flag,header,_⟩ := pair.tab
  have same : source.context.heap.mem = memory := pair.memory.symm.trans pair.ir.2.2.2.1
  simpa only [same] using space_test_source helpers header pair.ir.2.2.2.2.2.1 pair.ir.2.2.2.2.2.2.1

theorem space_loop_joint (helpers : Joint.HelpersReady) (a : EntryInput) (c : Config) (source : Scope)
    (begin finish : Nat) (initialTab : Bool)
    (ir : SpaceIR.Inv a c.state.mem begin finish c.frame c.state begin)
    (sourceReady : SpaceSource a source begin finish initialTab)
    (tabRead : c.frame.read c.state "tab@5805" = .ok (.bool initialTab))
    (shared : Joint.Entry.heap c source) :
    ∃ t final pos tab, Checked lexerS3 a RootPhysical.spaceLoop c .normal [] t ∧
      t.frame = c.frame ∧ ReadEffect RootPhysical.keep c.frame c.state t.state ∧
      begin ≤ pos ∧ pos ≤ finish ∧ SpaceSource a final pos finish tab ∧
      S6.ScanLine.LocalEffect ["pos","tab"] source final ∧ Joint.Entry.heap t final ∧
      (pos = finish ∨ spaceByte (byteAt a t.state.mem pos) = false) ∧
      ScanLine.Prefix fullLayouts fullProgram [.annotatedLoop spaceCondition spaceInvariants spaceRank spaceBody]
        source .normal final ∧ Inputs t [("pos@5780",u64 pos),("end@5725",u64 finish),("tab@5805",.bool tab)] := by
  let inv := SpacePair a c.state.mem begin finish source
  have initial : inv c.frame c.state source begin := ⟨ir,⟨initialTab,sourceReady,tabRead⟩,S6.ScanLine.LocalEffect.refl,shared.1,shared.2⟩
  obtain ⟨t,final,pos,path,done,stopped,todo,sourceLoop⟩ := cursor_joint a
    RootPhysical.spacePrep RootPhysical.spaceBody RootPhysical.spaceCond RootPhysical.spaceAnn
    spaceCondition spaceInvariants spaceRank spaceBody finish
    (by have := sourceReady.view.maxInput; have := ir.2.2.2.2.2.2.1; omega)
    (RootPhysical.Space.test a c.state.mem finish) inv
    (fun c s i pair => SpaceIR.invariant_checks pair.ir)
    (fun c s i pair => space_pair_prepare pair)
    (fun c s i pair => SpaceIR.rank_checks pair.ir)
    (fun c s i pair => space_pair_test helpers pair)
    (fun c s i pair => by obtain ⟨_,header,_⟩ := pair.tab; exact space_invariants_source header pair.ir.2.2.2.2.2.1 pair.ir.2.2.2.2.2.2.1)
    (fun c s i pair => by obtain ⟨_,header,_⟩ := pair.tab; exact space_rank_source header pair.ir.2.2.2.2.2.1 pair.ir.2.2.2.2.2.2.1)
    (fun c s i pair test => space_pair_advance pair test)
    c source begin none ir.2.2.2.2.2.1 initial (Or.inl rfl)
  have checked : Checked lexerS3 a RootPhysical.spaceLoop c .normal [] t :=
    checked_while_from_path lexerS3 a c RootPhysical.spaceCond path todo
  obtain ⟨tab,finalHeader,finalTab⟩ := done.tab
  have stop : pos = finish ∨ spaceByte (byteAt a t.state.mem pos) = false := by
    by_cases last : pos = finish
    · exact Or.inl last
    · right
      have upper := done.ir.2.2.2.2.2.1
      have stopped' : (c.state.mem (a.source+BitVec.ofNat 64 pos) == 32#8 ||
          c.state.mem (a.source+BitVec.ofNat 64 pos) == 9#8) = false := by
        simpa [RootPhysical.Space.test,show pos < finish by omega] using stopped
      simpa [spaceByte,byteAt,done.ir.2.2.2.1,bits_beq] using stopped'
  obtain ⟨_,_,_,_,frame,_,effect⟩ := path
  refine ⟨t,final,pos,tab,checked,frame,effect,done.ir.2.2.2.2.1,done.ir.2.2.2.2.2.1,
    finalHeader,done.locals,⟨done.memory,done.initialized⟩,stop,
    ScanLine.Prefix.annotatedLoop (space_invariants_source sourceReady ir.2.2.2.2.2.1 ir.2.2.2.2.2.2.1) sourceLoop,?_⟩
  obtain ⟨other,inputs⟩ := done.ir.2.2.2.2.2.2.2
  intro pair member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl
  · exact inputs _ (by simp)
  · exact inputs _ (by simp)
  · exact finalTab

#print axioms space_loop_joint
end S6.LexSpans
