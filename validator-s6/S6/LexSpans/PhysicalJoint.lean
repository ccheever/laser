import S6.LexSpans.PhysicalIR
import S6.LexSpans.PhysicalSource
import S6.LexSpans.CursorJoint

/-!
[inferred] One invocation of the shared cursor bridge supplies the real
physical-line search on both machines, with all bytes/init bits and unaffected
source locals preserved. No stopping-position oracle is assumed.
-- @ref LLP 0002.003.001#8-the-s6-pilot — close the physical-line loop through finite construct certificates.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare.CoreRules S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 10000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure PhysicalPair (a : EntryInput) (memory : Mem) (begin : Nat) (origin : Scope)
    (frame : Frame) (state : State) (source : Scope) (cursor : Nat) : Prop where
  ir : RootPhysical.SearchInv a memory begin frame state cursor
  view : PhysicalSource a source cursor
  locals : S6.ScanLine.LocalEffect ["physical_end"] origin source
  memory : state.mem = source.context.heap.mem
  initialized : state.initialized = source.context.heap.initialized

variable {c : Config}

theorem physical_pair_prepare (pair : PhysicalPair a memory begin origin c.frame c.state source cursor) :
    ∃ t, Checked lexerS3 a RootPhysical.physicalPrep c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect RootPhysical.keep c.frame c.state t.state ∧
      PhysicalPair a memory begin origin t.frame t.state source cursor ∧
      evalBool t.frame t.state RootPhysical.physicalCond = .ok (RootPhysical.physicalTest a memory cursor) := by
  obtain ⟨t,checked,frame,effect,next,truth⟩ := PhysicalIR.prepare_checked a memory begin c cursor pair.ir
  exact ⟨t,checked,frame,effect,⟨next,pair.view,pair.locals,effect.1.2.1.trans pair.memory,effect.1.2.2.1.trans pair.initialized⟩,truth⟩

theorem physical_pair_advance (pair : PhysicalPair a memory begin origin c.frame c.state source cursor)
    (test : RootPhysical.physicalTest a memory cursor = true) :
    cursor < a.n ∧ ∃ t final, Checked lexerS3 a RootPhysical.physicalBody c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect RootPhysical.keep c.frame c.state t.state ∧
      PhysicalPair a memory begin origin t.frame t.state final (cursor+1) ∧
      BodyPath fullLayouts fullProgram physicalBody source .normal final := by
  obtain ⟨inside,t,checked,frame,effect,next⟩ := PhysicalIR.advance_checked a memory begin c cursor pair.ir test
  let final := put source "physical_end" (Val.nat .size (cursor+1))
  have localEffect : S6.ScanLine.LocalEffect ["physical_end"] source final := S6.ScanLine.LocalEffect.put (by simp)
  exact ⟨inside,t,final,checked,frame,effect,
    ⟨next,pair.view.advance,pair.locals.trans localEffect,effect.1.2.1.trans pair.memory,effect.1.2.2.1.trans pair.initialized⟩,
    (physical_body_source pair.view inside).to_path⟩

theorem physical_pair_test (pair : PhysicalPair a memory begin origin c.frame c.state source cursor) :
    ExprPath fullLayouts fullProgram physicalCondition source (.bool (RootPhysical.physicalTest a memory cursor)) source := by
  have same : source.context.heap.mem = memory := pair.memory.symm.trans pair.ir.2.2.2.1
  simpa only [same] using physical_test_source pair.view pair.ir.2.2.2.2.2.1

theorem physical_loop_joint (a : EntryInput) (c : Config) (source : Scope) (begin : Nat)
    (ir : RootPhysical.SearchInv a c.state.mem begin c.frame c.state begin)
    (sourceReady : PhysicalSource a source begin) (shared : Joint.Entry.heap c source)
    (inside : begin < a.n) :
    ∃ t final finish, Checked lexerS3 a RootPhysical.physicalLoop c .normal [] t ∧
      t.frame = c.frame ∧ ReadEffect RootPhysical.keep c.frame c.state t.state ∧
      begin ≤ finish ∧ finish ≤ a.n ∧ PhysicalSource a final finish ∧
      S6.ScanLine.LocalEffect ["physical_end"] source final ∧ Joint.Entry.heap t final ∧
      (finish = a.n ∨ byteAt a t.state.mem finish = 10) ∧
      ScanLine.Prefix fullLayouts fullProgram [.annotatedLoop physicalCondition physicalInvariants physicalRank physicalBody]
        source .normal final ∧ Inputs t [("physical_end@5453",u64 finish),("n@4773",u64 a.n)] := by
  let inv := PhysicalPair a c.state.mem begin source
  have initial : inv c.frame c.state source begin := ⟨ir,sourceReady,S6.ScanLine.LocalEffect.refl,shared.1,shared.2⟩
  obtain ⟨t,final,finish,path,done,stopped,todo,sourceLoop⟩ := cursor_joint a
    RootPhysical.physicalPrep RootPhysical.physicalBody RootPhysical.physicalCond RootPhysical.physicalAnn
    physicalCondition physicalInvariants physicalRank physicalBody a.n
    (by have := sourceReady.view.maxInput; omega) (RootPhysical.physicalTest a c.state.mem) inv
    (fun c s i pair => PhysicalIR.invariant_checks pair.ir)
    (fun c s i pair => physical_pair_prepare pair)
    (fun c s i pair => PhysicalIR.rank_checks pair.ir)
    (fun c s i pair => physical_pair_test pair)
    (fun c s i pair => physical_invariants_source pair.view pair.ir.2.2.2.2.2.1)
    (fun c s i pair => physical_rank_source pair.view pair.ir.2.2.2.2.2.1)
    (fun c s i pair test => physical_pair_advance pair test)
    c source begin none (by omega) initial (Or.inl rfl)
  have checked : Checked lexerS3 a RootPhysical.physicalLoop c .normal [] t :=
    checked_while_from_path lexerS3 a c RootPhysical.physicalCond path todo
  have stop : finish = a.n ∨ byteAt a t.state.mem finish = 10 := by
    by_cases last : finish = a.n
    · exact Or.inl last
    · right
      have upper := done.ir.2.2.2.2.2.1
      have byte : c.state.mem (a.source+BitVec.ofNat 64 finish) = 10 := by
        simpa [RootPhysical.physicalTest,show finish < a.n by omega] using stopped
      simp only [byteAt,done.ir.2.2.2.1,byte]
      rfl
  obtain ⟨count,steps,safe,immutable,frame,callers,effect⟩ := path
  exact ⟨t,final,finish,checked,frame,effect,done.ir.2.2.2.2.1,done.ir.2.2.2.2.2.1,
    done.view,done.locals,⟨done.memory,done.initialized⟩,stop,
    ScanLine.Prefix.annotatedLoop (physical_invariants_source sourceReady (by omega)) sourceLoop,done.ir.2.2.2.2.2.2⟩

#print axioms physical_loop_joint
end S6.LexSpans
