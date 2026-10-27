import SInline.Program
import S4Shape.Callee.At
import Validator.Showcase.LexerLeaf.Scanners.AtCall

-- @ref LLP 0002.003#118-s4-the-route — program-parametric lookahead preparation for the cloned identifier body.
namespace SInline.Ident.Primitive
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

def interface : S4Shape.Callee.SameInterface inlineProgram := ⟨rfl,rfl,rfl⟩
abbrev VSource := S4Shape.Callee.SourceView inlineProgram

theorem v_source_lengths (source : VSource a c) (n : Name) :
    Sound (sourceLengths a n) (Validator.Showcase.FragmentV1.eval c.frame c.state (.len n)) :=
  S4Shape.Callee.sourceView_lengths interface source n

variable {a : EntryInput} {c : Config} {i : BitVec 64}

theorem at_lookup : inlineProgram.function "at" = .ok LaserFragment.fn_944 := by rfl

/-- Any expression whose roots and value are checked in the allocated snapshot
can be passed directly; the readonly buffer reserves no scalar root. -/
theorem at_prepare_value (source : VSource a c)
    (names : distinct (c.frame.buffers.map (·.name)) = true)
    (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function)
    (expr : Expr) (roots : List Root) (value : BitVec 64)
    (hroots : Validator.Showcase.FragmentV1.reads c.frame expr = .ok roots)
    (snapshot : Validator.Showcase.FragmentV1.eval c.frame
      {c.state with nextCell := c.state.nextCell+6} expr = .ok (.bits .w64 value))
    (dst : Name) (bd : Binding) (hdst : c.frame.binding dst = .ok bd)
    (htype : bd.decl.ty = .int .w8 .unsigned .machine) :
    prepareCall inlineProgram c [dst] "at" [.buffer "b",.value expr] =
      .ok {atCallee a c dst value with todo := [.stmt LaserFragment.fn_944.body]} := by
  have noRec := no_at_recursion rank ranks
  have hpools := source_pool_names source.2.1 names
  have collisionProp : ¬ ∃ b ∈ c.frame.buffers, (b.role == .constant) = true ∧ b.name = "b" := by
    rintro ⟨b,hb,hr,hn⟩
    exact hpools b (List.mem_filter.mpr ⟨hb,hr⟩) hn
  have hd : distinct [dst] = true := by simp [distinct,List.eraseDups_cons]
  have ht : (bd.decl.ty == .int .w8 .unsigned .machine) = true := by rw [htype]; rfl
  simp only [prepareCall,noRec,Bool.false_eq_true,↓reduceIte,at_lookup,
    show LaserFragment.fn_944.results = [.int .w8 .unsigned .machine] from rfl,
    Bind.bind,Except.bind,List.length_cons,List.length_nil,bne_self_eq_false,hd,
    Bool.not_true,Bool.or_false,List.mapM,List.mapM.loop,hdst,List.zip_cons_cons,
    List.zip_nil_right,List.all_cons,List.all_nil,ht,Bool.and_self,at_allocate]
  simp [show LaserFragment.fn_944.params = [.buffer ⟨"b","u8",false⟩,.value "i@698"] from rfl,
    prepareArgs,prepareArg,hroots,snapshot,source.2.1,Frame.write,Frame.binding,List.find?,State.setCell,htype,ht,at_binding,atFrame,atCallee,
    overlap,collisionProp,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
    Ty.accepts,show (Ty.int .w8 .unsigned .machine == Ty.int .w8 .unsigned .machine) = true from rfl,
    show (Width.w64 == Width.w64) = true from rfl]
  intro b hb hr hn
  exact collisionProp ⟨b,hb,hr,hn.symm⟩

theorem at_prepare_next (source : VSource a c)
    (names : distinct (c.frame.buffers.map (·.name)) = true)
    (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function)
    (arg dst : Name) (ba bd : Binding)
    (harg : c.frame.binding arg = .ok ba) (hread : c.frame.read c.state arg = .ok (.bits .w64 i))
    (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = .int .w8 .unsigned .machine) :
    prepareCall inlineProgram c [dst] "at"
      [.buffer "b",.value (.binary .add .unsigned (.local arg) (.lit (.bits .w64 1)))] =
      .ok {atCallee a c dst (i+1) with todo := [.stmt LaserFragment.fn_944.body]} := by
  apply at_prepare_value source names rank ranks _ [.scalar ba.root] (i+1) _ _ dst bd hdst htype
  · simp [Validator.Showcase.FragmentV1.reads,harg,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · have read : c.frame.read {c.state with nextCell := c.state.nextCell+6} arg = .ok (.bits .w64 i) := hread
    simp only [Validator.Showcase.FragmentV1.eval,read,Bind.bind,Except.bind,Pure.pure,Except.pure]
    exact unsigned_add .w64 i 1

#print axioms at_prepare_next
end SInline.Ident.Primitive
