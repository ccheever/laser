import Validator.Showcase.LexerLeaf.Scanners.TemplateExec

/-!
[inferred] Finite action-decoder equations support small execution certificates.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked symbolic paths use explicit atoms.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable (a : EntryInput) (snapshot : Mem) (start limit scratch slots : Nat) (env : Env × Depths)

@[simp] theorem template_atom_0 :
    templateAtom a snapshot start limit scratch slots env (.call [] "frame" [.buffer "toks",.value (.local "$callArgument1"),.value (.local "$callArgument2")] ⟨"scan.lsr",60,3,[]⟩) =
      templateActionExec a snapshot start limit scratch slots env (.frame "$callArgument1" "$callArgument2" ⟨"scan.lsr",60,3,[]⟩) := by
  classical
  have h : templateDecode (.frame "$callArgument1" "$callArgument2" ⟨"scan.lsr",60,3,[]⟩ : TemplateAction).stmt = some (.frame "$callArgument1" "$callArgument2" ⟨"scan.lsr",60,3,[]⟩ : TemplateAction) := by
    simp [templateDecode,templateActions,TemplateAction.stmt,templateQuoteLoopCode]
  simp only [TemplateAction.stmt] at h
  simp only [templateAtom,h,Option.toExcept,Bind.bind,Except.bind]

@[simp] theorem template_atom_1 :
    templateAtom a snapshot start limit scratch slots env (.call ["$callResult39"] "at" [.buffer "b",.value (.local "$callArgument38")] ⟨"scan.lsr",75,28,[]⟩) =
      templateActionExec a snapshot start limit scratch slots env (.at "$callArgument38" "$callResult39" ⟨"scan.lsr",75,28,[]⟩) := by
  classical
  have h : templateDecode (.at "$callArgument38" "$callResult39" ⟨"scan.lsr",75,28,[]⟩ : TemplateAction).stmt = some (.at "$callArgument38" "$callResult39" ⟨"scan.lsr",75,28,[]⟩ : TemplateAction) := by
    simp [templateDecode,templateActions,TemplateAction.stmt,templateQuoteLoopCode]
  simp only [TemplateAction.stmt] at h
  simp only [templateAtom,h,Option.toExcept,Bind.bind,Except.bind]

@[simp] theorem template_atom_2 :
    templateAtom a snapshot start limit scratch slots env (.call [] "frame" [.buffer "toks",.value (.local "$callArgument44"),.value (.local "$callArgument45")] ⟨"scan.lsr",76,9,[]⟩) =
      templateActionExec a snapshot start limit scratch slots env (.frame "$callArgument44" "$callArgument45" ⟨"scan.lsr",76,9,[]⟩) := by
  classical
  have h : templateDecode (.frame "$callArgument44" "$callArgument45" ⟨"scan.lsr",76,9,[]⟩ : TemplateAction).stmt = some (.frame "$callArgument44" "$callArgument45" ⟨"scan.lsr",76,9,[]⟩ : TemplateAction) := by
    simp [templateDecode,templateActions,TemplateAction.stmt,templateQuoteLoopCode]
  simp only [TemplateAction.stmt] at h
  simp only [templateAtom,h,Option.toExcept,Bind.bind,Except.bind]

@[simp] theorem template_atom_3 :
    templateAtom a snapshot start limit scratch slots env (.call [] "frame" [.buffer "toks",.value (.local "$callArgument78"),.value (.local "$callArgument79")] ⟨"scan.lsr",90,9,[]⟩) =
      templateActionExec a snapshot start limit scratch slots env (.frame "$callArgument78" "$callArgument79" ⟨"scan.lsr",90,9,[]⟩) := by
  classical
  have h : templateDecode (.frame "$callArgument78" "$callArgument79" ⟨"scan.lsr",90,9,[]⟩ : TemplateAction).stmt = some (.frame "$callArgument78" "$callArgument79" ⟨"scan.lsr",90,9,[]⟩ : TemplateAction) := by
    simp [templateDecode,templateActions,TemplateAction.stmt,templateQuoteLoopCode]
  simp only [TemplateAction.stmt] at h
  simp only [templateAtom,h,Option.toExcept,Bind.bind,Except.bind]

@[simp] theorem template_atom_4 :
    templateAtom a snapshot start limit scratch slots env (.load "$loadField9" "b" (.local "$index8") "value" (.guard ⟨"scan.lsr",63,13,[]⟩ "E_INDEX_OUT_OF_RANGE")) =
      templateActionExec a snapshot start limit scratch slots env (.source "$loadField9" (.local "$index8") (.guard ⟨"scan.lsr",63,13,[]⟩ "E_INDEX_OUT_OF_RANGE")) := by
  classical
  have h : templateDecode (.source "$loadField9" (.local "$index8") (.guard ⟨"scan.lsr",63,13,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction).stmt = some (.source "$loadField9" (.local "$index8") (.guard ⟨"scan.lsr",63,13,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction) := by
    simp [templateDecode,templateActions,TemplateAction.stmt,templateQuoteLoopCode]
  simp only [TemplateAction.stmt] at h
  simp only [templateAtom,h,Option.toExcept,Bind.bind,Except.bind]

@[simp] theorem template_atom_5 :
    templateAtom a snapshot start limit scratch slots env (.load "$loadField20" "toks" (.local "$index19") "start" (.guard ⟨"scan.lsr",68,17,[]⟩ "E_INDEX_OUT_OF_RANGE")) =
      templateActionExec a snapshot start limit scratch slots env (.depth "$loadField20" (.local "$index19") (.guard ⟨"scan.lsr",68,17,[]⟩ "E_INDEX_OUT_OF_RANGE")) := by
  classical
  have h : templateDecode (.depth "$loadField20" (.local "$index19") (.guard ⟨"scan.lsr",68,17,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction).stmt = some (.depth "$loadField20" (.local "$index19") (.guard ⟨"scan.lsr",68,17,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction) := by
    simp [templateDecode,templateActions,TemplateAction.stmt,templateQuoteLoopCode]
  simp only [TemplateAction.stmt] at h
  simp only [templateAtom,h,Option.toExcept,Bind.bind,Except.bind]

@[simp] theorem template_atom_6 :
    templateAtom a snapshot start limit scratch slots env (.checkAccess "toks" (.local "$index56") ["start"] true (.guard ⟨"scan.lsr",82,9,[]⟩ "E_INDEX_OUT_OF_RANGE")) =
      templateActionExec a snapshot start limit scratch slots env (.checkIndex (.local "$index56") (.guard ⟨"scan.lsr",82,9,[]⟩ "E_INDEX_OUT_OF_RANGE")) := by
  classical
  have h : templateDecode (.checkIndex (.local "$index56") (.guard ⟨"scan.lsr",82,9,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction).stmt = some (.checkIndex (.local "$index56") (.guard ⟨"scan.lsr",82,9,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction) := by
    simp [templateDecode,templateActions,TemplateAction.stmt,templateQuoteLoopCode]
  simp only [TemplateAction.stmt] at h
  simp only [templateAtom,h,Option.toExcept,Bind.bind,Except.bind]

@[simp] theorem template_atom_7 :
    templateAtom a snapshot start limit scratch slots env (.store "toks" (.local "$index56") "start" (.local "$assignmentRhs59") (.guard ⟨"scan.lsr",82,9,[]⟩ "E_INDEX_OUT_OF_RANGE")) =
      templateActionExec a snapshot start limit scratch slots env (.store (.local "$index56") (.local "$assignmentRhs59") (.guard ⟨"scan.lsr",82,9,[]⟩ "E_INDEX_OUT_OF_RANGE")) := by
  classical
  have h : templateDecode (.store (.local "$index56") (.local "$assignmentRhs59") (.guard ⟨"scan.lsr",82,9,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction).stmt = some (.store (.local "$index56") (.local "$assignmentRhs59") (.guard ⟨"scan.lsr",82,9,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction) := by
    simp [templateDecode,templateActions,TemplateAction.stmt,templateQuoteLoopCode]
  simp only [TemplateAction.stmt] at h
  simp only [templateAtom,h,Option.toExcept,Bind.bind,Except.bind]

@[simp] theorem template_atom_8 :
    templateAtom a snapshot start limit scratch slots env (.checkAccess "toks" (.local "$index70") ["start"] true (.guard ⟨"scan.lsr",87,11,[]⟩ "E_INDEX_OUT_OF_RANGE")) =
      templateActionExec a snapshot start limit scratch slots env (.checkIndex (.local "$index70") (.guard ⟨"scan.lsr",87,11,[]⟩ "E_INDEX_OUT_OF_RANGE")) := by
  classical
  have h : templateDecode (.checkIndex (.local "$index70") (.guard ⟨"scan.lsr",87,11,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction).stmt = some (.checkIndex (.local "$index70") (.guard ⟨"scan.lsr",87,11,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction) := by
    simp [templateDecode,templateActions,TemplateAction.stmt,templateQuoteLoopCode]
  simp only [TemplateAction.stmt] at h
  simp only [templateAtom,h,Option.toExcept,Bind.bind,Except.bind]

@[simp] theorem template_atom_9 :
    templateAtom a snapshot start limit scratch slots env (.store "toks" (.local "$index70") "start" (.local "$assignmentRhs73") (.guard ⟨"scan.lsr",87,11,[]⟩ "E_INDEX_OUT_OF_RANGE")) =
      templateActionExec a snapshot start limit scratch slots env (.store (.local "$index70") (.local "$assignmentRhs73") (.guard ⟨"scan.lsr",87,11,[]⟩ "E_INDEX_OUT_OF_RANGE")) := by
  classical
  have h : templateDecode (.store (.local "$index70") (.local "$assignmentRhs73") (.guard ⟨"scan.lsr",87,11,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction).stmt = some (.store (.local "$index70") (.local "$assignmentRhs73") (.guard ⟨"scan.lsr",87,11,[]⟩ "E_INDEX_OUT_OF_RANGE") : TemplateAction) := by
    simp [templateDecode,templateActions,TemplateAction.stmt,templateQuoteLoopCode]
  simp only [TemplateAction.stmt] at h
  simp only [templateAtom,h,Option.toExcept,Bind.bind,Except.bind]

@[simp] theorem template_atom_10 :
    templateAtom a snapshot start limit scratch slots env (.while (.seq (.seq (.assign "$lhs86" (.local "i@1597"))
 (.assign "$rhs87" (.local "limit@1463")))
 (.seq (.assign "$shortCircuitLeft88" (.binary .lt .unsigned (.local "$lhs86") (.local "$rhs87")))
 (.seq (.assign "$shortCircuitResult89" (.local "$shortCircuitLeft88"))
 (.ite .skip (.local "$shortCircuitLeft88") (.seq (.seq (.assign "$index90" (.local "i@1597"))
 (.seq (.guard (.binary .lt .unsigned (.local "$index90") (.len "b")) ⟨"scan.lsr", 94, 28, []⟩ "E_INDEX_OUT_OF_RANGE")
 (.load "$loadField91" "b" (.local "$index90") "value" (.guard ⟨"scan.lsr", 94, 28, []⟩ "E_INDEX_OUT_OF_RANGE"))))
 (.seq (.assign "$equalityLeft92" (.local "$loadField91"))
 (.seq (.assign "$equalityRight93" (.lit (.bits .w8 34)))
 (.assign "$shortCircuitResult89" (.boolNot (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft92") (.local "$equalityRight93")))))))) .skip)))) (.local "$shortCircuitResult89") ⟨"while@2503", [⟨(.andThen (.andThen (.lit (.bool true)) (.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1)) (0) (9007199254740991)))) (.orElse (.boolNot (.binary .le .unsigned (.local "i@1597") (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1))))) (.andThen (.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1)) (0) (9007199254740991))) (.lit (.bool true))))), ⟨"scan.lsr", 94, 39, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "i@1597") (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1)))) (.binary .le .unsigned (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1))) (.len "b"))), ⟨"scan.lsr", 94, 39, []⟩⟩], (.binary .sub .unsigned (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1))) (.local "i@1597")), ⟨"scan.lsr", 94, 9, []⟩, [⟨(.andThen (.andThen (.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.safe .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1)) (0) (9007199254740991))) (.lit (.bool true))) (.safe .sub .unsigned (.binary .add .unsigned (.local "limit@1463") (.lit (.bits .w64 1))) (.local "i@1597") (0) (9007199254740991))), ⟨"scan.lsr", 94, 88, []⟩⟩], [], []⟩ (.seq (.seq (.assign "$compoundPlace94" (.local "i@1597"))
 (.ite (.seq (.seq (.assign "$index96" (.local "i@1597"))
 (.guard (.binary .lt .unsigned (.local "$index96") (.len "b")) ⟨"scan.lsr", 95, 19, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.load "$loadField97" "b" (.local "$index96") "value" (.guard ⟨"scan.lsr", 95, 19, []⟩ "E_INDEX_OUT_OF_RANGE"))
 (.seq (.assign "$equalityLeft98" (.local "$loadField97"))
 (.assign "$equalityRight99" (.lit (.bits .w8 92)))))) (.andThen (.lit (.bool true)) (.binary .eq .unsigned (.local "$equalityLeft98") (.local "$equalityRight99"))) (.assign "$ifResult95" (.lit (.bits .w64 2))) (.assign "$ifResult95" (.lit (.bits .w64 1)))))
 (.seq (.assign "$assignmentRhs100" (.local "$ifResult95"))
 (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace94") (.local "$assignmentRhs100") (0) (9007199254740991)) ⟨"scan.lsr", 95, 11, []⟩ "E_OVERFLOW")
 (.assign "i@1597" (.binary .add .unsigned (.local "$compoundPlace94") (.local "$assignmentRhs100"))))))) =
      templateActionExec a snapshot start limit scratch slots env (.quote) := by
  classical
  change templateAtom a snapshot start limit scratch slots env templateQuoteLoopCode = _
  have h : templateDecode (.quote : TemplateAction).stmt = some (.quote : TemplateAction) := by
    simp [templateDecode,templateActions,TemplateAction.stmt,templateQuoteLoopCode]
  simp only [TemplateAction.stmt] at h
  simp only [templateAtom,h,Option.toExcept,Bind.bind,Except.bind]

theorem template_atom_quote :
    templateAtom a snapshot start limit scratch slots env templateQuoteLoopCode =
      templateActionExec a snapshot start limit scratch slots env .quote :=
  template_atom_10 a snapshot start limit scratch slots env

open Lean Meta Elab Tactic
elab "template_quote_step" : tactic => withMainContext do
  let target ← instantiateMVars (← getMainTarget)
  unless target.isAppOfArity ``Eq 3 do throwError "expected atom equation"
  let lhs := target.getArg! 1
  unless lhs.isAppOfArity ``templateAtom 8 do throwError "expected template atom"
  let stmt ← whnf (lhs.getArg! 7)
  unless stmt.isAppOf ``Stmt.while do throwError "expected nested quote loop"
  evalTactic (← `(tactic| change templateAtom _ _ _ _ _ _ _ templateQuoteLoopCode = _))
  evalTactic (← `(tactic| rw [template_atom_quote]))

end Validator.Showcase.FragmentV1.Lexer.Scanners
