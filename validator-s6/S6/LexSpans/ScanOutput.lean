import S6.LexSpans.ScanEntry

/-!
[inferred] Typed state and bad-column observations are recovered from the
frozen shared inouts, then copied out in source parameter order. The transport
below changes only the suspended caller list used to capture the callee return.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual scan return observations and copy-out.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {start finish : Nat} {frame : Frame} {scope : Scope}

theorem scan_returned_callers
    (post : ScanReturned a {c with callers := stoppedCallers c.callers} initial start finish available values t) :
    ScanReturned a c initial start finish available values {t with callers := c.callers} := by
  rcases post with ⟨current,cursor,bad,code,rfl,codeBound,inputs,bounded,nref,line,base,
    cursorLo,cursorHi,seen,depth,ntok,emptyFlags,singleFlag,success,badLo,badHi,
    tokenPrefix,credit,source,tokens,pool,effect⟩
  exact ⟨current,cursor,bad,code,rfl,codeBound,inputs,bounded,nref,line,base,
    cursorLo,cursorHi,seen,depth,ntok,emptyFlags,singleFlag,success,badLo,badHi,
    tokenPrefix,credit,source,tokens,pool,⟨effect.1,rfl,effect.2.2⟩⟩

theorem scan_bad_source (plain : Schema.ContextOK scope.context)
    (inouts : InoutsAgree scanLineFn frame ir scope.context)
    (input : frame.read ir "bad_col@1360" = .ok (u32 bad)) :
    scope.context.read "bad_col" = .ok (Val.nat .u32 bad) := by
  obtain ⟨raw,read,irRead⟩ := inouts (.inout ["bad_col@1360"]) (by simp [scanLineFn,LaserFragment.fn_934])
    _ rfl "bad_col@1360" (by simp)
  have same := Except.ok.inj (irRead.symm.trans input)
  subst raw
  have flat : (do scalarValue (← scope.context.read "bad_col")) = .ok (u32 bad) := by
    simpa only [scalarizedValue,
      show (("bad_col@1360".splitOn "@").head?).getD "bad_col@1360" = "bad_col" from by cbv,
      show ¬ ("bad_col@1360".splitOn ".").length > 1 from by cbv,
      ↓reduceIte,Bind.bind,Except.bind,Pure.pure,Except.pure] using read
  obtain ⟨value,valueRead,scalar⟩ := except_bind_ok flat
  simpa only [Schema.scalar_u32 (Schema.context_read plain valueRead) scalar] using valueRead

def rootScanReturned (s : Scope) (heap : State) (actual : List (String × Val)) (bad : Nat) : Scope :=
  {s with context := (({s.context with heap}).set "s" (.record actual)).set "bad_col" (Val.nat .u32 bad)}

theorem root_scan_copy (stateRead : callee.read "s" = .ok (.record actual))
    (badRead : callee.read "bad_col" = .ok (Val.nat .u32 bad)) :
    copyOut source callee [("s","s"),("bad_col","bad_col")] =
      .ok (({source with heap := callee.heap}).set "s" (.record actual) |>.set "bad_col" (Val.nat .u32 bad)) := by
  simp only [copyOut,callExit,List.foldlM,stateRead,badRead,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms scan_returned_callers
#print axioms scan_bad_source
end S6.LexSpans
