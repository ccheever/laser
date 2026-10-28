import S6.ScanLine.IdentifierSource

/-!
[inferred] Both identifier choices share the actual final cursor/kind assignment
and the same source prefix. The join retains every scan State field and bad_col.
-- @ref LLP 0002.003.001#8-the-s6-pilot — one identifier assignment join.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem identifier_finish_joint (a : EntryInput) (c d : Config) (s : Scope) (cursor finish next : Nat)
    (live : LiveFrame scanLineFn c) (src : Source a c) (header : CursorScope a s cursor finish)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (path : AllocReadPath lexerS3 a identifierKeep {c with todo := .stmt identifierBody::c.todo} d)
    (pending : d.todo = .stmt identifierAssign::c.todo)
    (input : Inputs d [("$assignmentRhs72",u64 next)])
    (sourceValue : ExprPath fullLayouts fullProgram identifierValue s (Val.nat .size next) s) :
    ∃ t, Checked lexerS3 a identifierBody c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      AllocReadEffect identifierKeep c.frame c.state t.state ∧
      Prefix fullLayouts fullProgram identifier s .normal (identifierFinal s next) ∧
      SharedStateAgree scanLineFn c.frame t.state (identifierFinal s next).context ∧
      CursorScope a (identifierFinal s next) next finish ∧ LiveFrame scanLineFn t ∧ Source a t ∧
      Inputs t [("i@1393",u64 next),("kind@1773",u32 1)] := by
  have dLive := alloc_path_live path (Split.live_todo live _)
  obtain ⟨env,run,has⟩ := identifier_assign_exec next
  obtain ⟨t,tailPath,tLive,tTodo,agree⟩ := finite_scalar_stage dLive pending input run
  have tailPath := read_path_restrict tailPath identifier_keep_assign
  have whole := path.trans (read_path_alloc tailPath (fun _ member => member))
  have data := whole
  obtain ⟨_,_,_,_,frame,callers,effect⟩ := data
  have readonly : AllocReadEffect Scan.scanReadonly c.frame c.state t.state := alloc_effect_protect effect (fun name member => effect.params name (identifier_keep_scan name member))
  refine ⟨t,alloc_checked_normal whole tTodo,frame,callers,effect,identifier_source header sourceValue,?_,
    identifier_source_header header,tLive,alloc_path_source whole src,inputs_of_agrees agree has⟩
  exact shared_alloc_read_effect
    (identifier_source_effect.shared_scan (by simp) (by simp) shared) readonly

#print axioms identifier_finish_joint
end S6.ScanLine
