import SInline.EmitEffect
import SInline.EmitArguments
import SInline.RootPath

-- @ref LLP 0002.003#118-s4-the-route — expose the complete actual cloned emit prefix for each root site, preserving original caller reads while allowing its private shared homes to change.
namespace SInline.RootInlineEmit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape.EmitProof Simple SInline.Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem call_resources (site : Call) (certificate : EmitCertificate site)
    (argumentSyntax : EmitArguments site certificate) (owner : site.caller = "lex_spans")
    (a : EntryInput) (c : Config) (s : LexState) (kind begin finish col available : Nat)
    (live : LiveFrame inlineRoot c)
    (lookup : StoreLookupSound inlineProgram a c.frame (tokenLookup a))
    (lengths : ∀ n, Sound (tokenLengths a n) (eval c.frame c.state (.len n)))
    (nowrap : (tokenRegion a).NoWrap)
    (bounds : EmitBounds a s kind begin finish col available) (inputs : Inputs c (s.values "s@5117"))
    (value0 : eval c.frame c.state (valueArgument site 0) = .ok (u32 kind))
    (value1 : eval c.frame c.state (valueArgument site 1) = .ok (u64 begin))
    (value2 : eval c.frame c.state (valueArgument site 2) = .ok (u64 finish))
    (value3 : eval c.frame c.state (valueArgument site 3) = .ok (u64 col))
    (todo : c.todo = .stmt site.expanded::rest) :
    ∃ t, Nonempty (S4Shape.Callee.Prefix inlineProgram a c t) ∧
      Effect inlineRoot c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ["s@5117.ntok"] ∧
      Nonempty (RootPath.Prefix (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c t) ∧
      LiveFrame inlineRoot t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧ t.todo = rest ∧
      Inputs t (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@5117") ∧
      (∀ name ∈ S4Shape.V2.shapeRoot.locals.map (·.name), name ≠ "s@5117.ntok" →
        t.frame.read t.state name = c.frame.read c.state name) ∧
      t.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      t.state.initialized = (flatModel a c.state s kind begin finish col).initialized := by
  let base := {c with todo := rest}
  have target : targetFunction site = inlineRoot := by simp [targetFunction,owner]
  have source : sourceFunction site = S4Shape.V2.shapeRoot := by simp [sourceFunction,owner]
  have stateName : callerStateName site = "s@5117" := by simp [callerStateName,owner]
  have ntokName : certificate.expansion.name "s@989.ntok" = "s@5117.ntok" := by rw [certificate.ntokName,stateName]; rfl
  have targetLive : LiveFrame (targetFunction site) base := by rw [target]; exact Split.live_todo live _
  have stateInputs : Inputs base (Alpha.renameEnv certificate.expansion.name (s.values "s@989")) := by
    rw [certificate.stateMap,stateName]
    exact inputs
  have values : ∀ item ∈ emitSnapshotItems certificate.expansion kind begin finish col,
      eval base.frame base.state item.expression = .ok item.value := by
    intro item member
    rw [emitSnapshotItems,argumentSyntax.snapshots] at member
    simp only [Arguments.bindValues,List.zip_cons_cons,List.zip_nil_left,List.map_cons,List.map_nil,
      List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact value0
    · exact value1
    · exact value2
    · exact value3
  obtain ⟨t,checked,effect,memory,initialized,accesses,out,kept⟩ := emit_effect_with_resources site certificate a base s
    kind begin finish col available targetLive stateInputs values lookup lengths nowrap bounds
  have effectRoot : Effect inlineRoot c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ["s@5117.ntok"] := by
    simpa only [Effect,base,target,ntokName] using effect
  have tail : t.todo = rest := by cases checked.segment <;> assumption
  have path : Steps inlineProgram checked.count c t := by
    have path := checked.segment.path
    change Steps inlineProgram checked.count {c with todo := .stmt site.expanded::rest} t at path
    rw [Split.restore_todo todo] at path
    exact path
  have safe : AccessSafe inlineProgram a checked.count c := by
    have safe := checked.safe
    change AccessSafe inlineProgram a checked.count {c with todo := .stmt site.expanded::rest} at safe
    rw [Split.restore_todo todo] at safe
    exact safe
  have finalInputs : Inputs t (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@5117") := by
    change Inputs t (Alpha.renameEnv certificate.expansion.name
      (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989")) at out
    simpa only [certificate.stateMap,stateName] using out
  refine ⟨t,⟨⟨checked.count,path,safe,checked.immutable⟩⟩,effectRoot,
    ⟨⟨checked.count,path,S4Shape.V2.RootMemory.CallLockstep.effect_bytes effectRoot⟩⟩,
    live.after effectRoot.1 effectRoot.2.1 effectRoot.2.2.1 effectRoot.2.2.2.1,
    effectRoot.1,effectRoot.2.1,tail,finalInputs,?_,memory,initialized⟩
  intro name member other
  exact kept name (List.mem_filter.mpr ⟨by rw [source]; exact member,by simpa only [ntokName,bne_iff_ne] using other⟩)


 theorem call (site : Call) (certificate : EmitCertificate site)
    (argumentSyntax : EmitArguments site certificate) (owner : site.caller = "lex_spans")
    (a : EntryInput) (c : Config) (s : LexState) (kind begin finish col available : Nat)
    (live : LiveFrame inlineRoot c) (tokens : Tokens a c)
    (bounds : EmitBounds a s kind begin finish col available) (inputs : Inputs c (s.values "s@5117"))
    (value0 : eval c.frame c.state (valueArgument site 0) = .ok (u32 kind))
    (value1 : eval c.frame c.state (valueArgument site 1) = .ok (u64 begin))
    (value2 : eval c.frame c.state (valueArgument site 2) = .ok (u64 finish))
    (value3 : eval c.frame c.state (valueArgument site 3) = .ok (u64 col))
    (todo : c.todo = .stmt site.expanded::rest) :
    ∃ t, Nonempty (S4Shape.Callee.Prefix inlineProgram a c t) ∧
      Effect inlineRoot c t (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) ["s@5117.ntok"] ∧
      Nonempty (RootPath.Prefix (TokenRange a s.ntok (if s.nref = 0 then 1 else 0)) c t) ∧
      LiveFrame inlineRoot t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧ t.todo = rest ∧
      Inputs t (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@5117") ∧
      (∀ name ∈ S4Shape.V2.shapeRoot.locals.map (·.name), name ≠ "s@5117.ntok" →
        t.frame.read t.state name = c.frame.read c.state name) ∧
      t.state.mem = (flatModel a c.state s kind begin finish col).mem ∧
      t.state.initialized = (flatModel a c.state s kind begin finish col).initialized :=
  call_resources site certificate argumentSyntax owner a c s kind begin finish col available live
    (store_lookup_inline a c tokens) (token_lengths tokens) (token_nowrap tokens)
    bounds inputs value0 value1 value2 value3 todo

#print axioms call_resources
#print axioms call
end SInline.RootInlineEmit
