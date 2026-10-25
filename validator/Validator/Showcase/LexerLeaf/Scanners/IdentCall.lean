import Validator.Showcase.LexerLeaf.Scanners.IdentAllocate
import Validator.Showcase.LexerLeaf.Scanners.IdentReady

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked argument forwarding into the identifier summary.

namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {start limit : Nat} {dst : Name}
theorem ident_prepare (source : Source a c)
    (rank : 1 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (arg1 arg2 dst : Name) (ba1 ba2 bd : Binding)
    (harg1 : c.frame.binding arg1 = .ok ba1) (hread1 : c.frame.read c.state arg1 = .ok (u64 start))
    (harg2 : c.frame.binding arg2 = .ok ba2) (hread2 : c.frame.read c.state arg2 = .ok (u64 limit))
    (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = .int .w64 .unsigned .size) :
    prepareCall lexerS3 c [dst] "ident_end" [.buffer "b",.value (.local arg1),.value (.local arg2)] =
      .ok {identCallee a c dst start limit with todo := [.stmt LaserFragment.fn_945.body]} := by
  have noName : c.frame.function ≠ "ident_end" := by intro he; rw [he] at rank; contradiction
  have noCallers : c.callers.any (·.frame.function == "ident_end") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have hn : caller.frame.function ≠ "ident_end" := by
      intro he; have := ranks caller hc; rw [he] at this; contradiction
    simp [hn]
  have noRec : (c.frame.function == "ident_end" || c.callers.any (·.frame.function == "ident_end")) = false := by simp [noName,noCallers]
  have hpools := source_pool_names source.2 source.1.2.1
  have collisionProp : ¬ ∃ b ∈ c.frame.buffers, (b.role == .constant) = true ∧ b.name = "b" := by
    rintro ⟨b,hb,hr,hn⟩
    exact hpools b (List.mem_filter.mpr ⟨hb,hr⟩) hn
  have hc1 : ba1.cell < c.state.nextCell := bounds ba1 (binding_member harg1)
  have hc2 : ba2.cell < c.state.nextCell := bounds ba2 (binding_member harg2)
  have hr1 : c.state.cells ba1.cell = some (u64 start) := by
    cases he : c.state.cells ba1.cell <;> simp_all [Frame.read,harg1,Option.toExcept,Bind.bind,Except.bind]
  have hr2 : c.state.cells ba2.cell = some (u64 limit) := by
    cases he : c.state.cells ba2.cell <;> simp_all [Frame.read,harg2,Option.toExcept,Bind.bind,Except.bind]
  have hf1 : c.frame.bindings.find? (·.decl.name == arg1) = some ba1 := by
    cases he : c.frame.bindings.find? (·.decl.name == arg1) <;> simp_all [Frame.binding,Option.toExcept]
  have hf2 : c.frame.bindings.find? (·.decl.name == arg2) = some ba2 := by
    cases he : c.frame.bindings.find? (·.decl.name == arg2) <;> simp_all [Frame.binding,Option.toExcept]
  have hd : distinct [dst] = true := by simp [distinct,List.eraseDups_cons]
  have ht : (bd.decl.ty == .int .w64 .unsigned .size) = true := by rw [htype]; rfl
  simp only [prepareCall,noRec,Bool.false_eq_true,↓reduceIte,
    show lexerS3.function "ident_end" = .ok LaserFragment.fn_945 from rfl,
    show LaserFragment.fn_945.results = [.int .w64 .unsigned .size] from rfl,
    Bind.bind,Except.bind,List.length_cons,List.length_nil,bne_self_eq_false,hd,Bool.not_true,Bool.or_false,
    List.mapM,List.mapM.loop,hdst,List.zip_cons_cons,List.zip_nil_right,List.all_cons,List.all_nil,ht,Bool.and_self,ident_allocate]
  simp (disch := omega) [show LaserFragment.fn_945.params = [.buffer ⟨"b","u8",false⟩,.value "start@811",.value "limit@824"] from rfl,
    prepareArgs,prepareArg,reads,harg1,harg2,source.2,Frame.write,Frame.binding,Frame.read,State.setCell,htype,ht,
    show (Ty.int .w64 .unsigned .size == Ty.int .w64 .unsigned .size) = true from rfl,
    hf1,hf2,identFrame,identCallee,FragmentV1.eval,hr1,hr2,collisionProp,
    show ba2.cell ≠ c.state.nextCell from by omega,
    show (Width.w64 == Width.w64) = true from rfl,overlap,Option.toExcept,Bind.bind,Except.bind,
    Pure.pure,Except.pure,List.find?,Ty.accepts,u64]
  intro b hb hr hn
  exact collisionProp ⟨b,hb,hr,hn.symm⟩

#print axioms ident_prepare
end Validator.Showcase.FragmentV1.Lexer.Scanners
