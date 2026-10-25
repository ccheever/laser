import Validator.Showcase.LexerLeaf.Scanners.FrameCall

/-!
[inferred] Writable token forwarding reserves a region, disjoint from scalar argument roots.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — actual frame call preparation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {index : Nat} {depth : BitVec 32}

theorem frame_prepare (tokens : Tokens a c) (live : Live c)
    (arg1 arg2 : Name) (ba1 ba2 : Binding)
    (harg1 : c.frame.binding arg1 = .ok ba1) (hread1 : c.frame.read c.state arg1 = .ok (u64 index))
    (harg2 : c.frame.binding arg2 = .ok ba2) (hread2 : c.frame.read c.state arg2 = .ok (.bits .w32 depth)) :
    prepareCall lexerS3 c [] "frame" [.buffer "toks",.value (.local arg1),.value (.local arg2)] =
      .ok {frameCallee a c index depth with todo := [.stmt LaserFragment.fn_946.body]} := by
  have noName : c.frame.function ≠ "frame" := by intro he; have := live.rank; rw [he] at this; contradiction
  have noCallers : c.callers.any (·.frame.function == "frame") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have hn : caller.frame.function ≠ "frame" := by
      intro he; have := live.ranks caller hc; rw [he] at this; contradiction
    simp [hn]
  have noRec : (c.frame.function == "frame" || c.callers.any (·.frame.function == "frame")) = false := by simp [noName,noCallers]
  have hpools := toks_pool_names tokens
  have collisionProp : ¬ ∃ b ∈ c.frame.buffers, (b.role == .constant) = true ∧ b.name = "toks" := by
    rintro ⟨b,hb,hr,hn⟩
    exact hpools b (List.mem_filter.mpr ⟨hb,hr⟩) hn
  have hc1 : ba1.cell < c.state.nextCell := live.bounds ba1 (binding_member harg1)
  have hc2 : ba2.cell < c.state.nextCell := live.bounds ba2 (binding_member harg2)
  have hr1 : c.state.cells ba1.cell = some (u64 index) := by
    cases he : c.state.cells ba1.cell <;> simp_all [Frame.read,harg1,Option.toExcept,Bind.bind,Except.bind]
  have hr2 : c.state.cells ba2.cell = some (.bits .w32 depth) := by
    cases he : c.state.cells ba2.cell <;> simp_all [Frame.read,harg2,Option.toExcept,Bind.bind,Except.bind]
  have hf1 : c.frame.bindings.find? (·.decl.name == arg1) = some ba1 := by
    cases he : c.frame.bindings.find? (·.decl.name == arg1) <;> simp_all [Frame.binding,Option.toExcept]
  have hf2 : c.frame.bindings.find? (·.decl.name == arg2) = some ba2 := by
    cases he : c.frame.bindings.find? (·.decl.name == arg2) <;> simp_all [Frame.binding,Option.toExcept]
  simp only [prepareCall,noRec,Bool.false_eq_true,↓reduceIte,
    show lexerS3.function "frame" = .ok LaserFragment.fn_946 from rfl,
    show LaserFragment.fn_946.results = [] from rfl,
    Bind.bind,Except.bind,List.length_nil,bne_self_eq_false,show distinct [] = true from rfl,
    Bool.not_true,Bool.or_false,List.mapM_nil,List.zip_nil_left,List.all_nil,frame_allocate]
  simp (disch := omega) [show LaserFragment.fn_946.params = [.buffer ⟨"toks","Token",true⟩,.value "at@1288",.value "depth@1298"] from rfl,
    prepareArgs,prepareArg,reads,harg1,harg2,tokens.2,Frame.write,Frame.binding,Frame.read,State.setCell,
    hf1,hf2,frameFrame,frameCallee,tokenBuffer,FragmentV1.eval,hr1,hr2,collisionProp,
    show ba2.cell ≠ c.state.nextCell from by omega,
    show (Width.w64 == Width.w64) = true from rfl,
    show (Width.w32 == Width.w32) = true from rfl,
    overlap,show (Root.scalar ba1.root == Root.region "toks") = false from rfl,
    show (Root.scalar ba2.root == Root.region "toks") = false from rfl,Option.toExcept,Bind.bind,Except.bind,
    Pure.pure,Except.pure,List.find?,Ty.accepts,u64]
  all_goals
    intro b hb hr hn
    exact collisionProp ⟨b,hb,hr,hn.symm⟩

#print axioms frame_prepare
end Validator.Showcase.FragmentV1.Lexer.Scanners
