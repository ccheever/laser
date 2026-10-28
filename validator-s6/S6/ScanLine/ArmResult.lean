import S6.ScanLine.RouteReady

/-!
[inferred] A single endpoint relation records successful classification or an
actual pending refusal. It contains no execution history or completion premise.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic dispatcher joins.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

inductive ArmResult (a : EntryInput) (origin c : Config) (s : Scope) (initial current : LexState)
    (start finish cursor available : Nat) (stmt : Validator.Showcase.FragmentV1.Stmt) (source : List Surface.Stmt) : Prop where
  | refused (t : Config) (final : Scope) (code : Nat)
      (checked : Checked lexerS3 a stmt c .returned [u32 code] t)
      (frame : t.frame=c.frame) (callers : t.callers=c.callers)
      (body : Prefix fullLayouts fullProgram source s (.returned (Val.nat .u32 code)) final)
      (shared : SharedStateAgree scanLineFn c.frame t.state final.context) :
      ArmResult a origin c s initial current start finish cursor available stmt source
  | normal (t : Config) (final : Scope) (next kind depth : Nat)
      (checked : Checked lexerS3 a stmt c .normal [] t)
      (frame : t.frame=c.frame) (callers : t.callers=c.callers)
      (body : Prefix fullLayouts fullProgram source s .normal final)
      (shared : SharedStateAgree scanLineFn c.frame t.state final.context)
      (candidate : ScanSplit.Candidate a origin t initial current start finish cursor next available kind depth)
      (header : CursorScope a final next finish) (fields : FieldsAgree final.context {current with depth})
      (locals : ArmLocals s final)
      (kindRead : machineRead final.context final.loans "kind" = .ok (Val.nat .u32 kind)) :
      ArmResult a origin c s initial current start finish cursor available stmt source

variable {a : EntryInput} {origin c : Config} {s : Scope} {initial current : LexState}
  {start finish cursor available : Nat}

theorem arm_select {cond : Validator.Showcase.FragmentV1.Expr} (live : LiveFrame scanLineFn c)
    (run : CoreRules.Symbolic.exec scanLineFn.locals routeKeep CoreRules.Symbolic.noLengths env prep = .ok (env',none))
    (test : CoreRules.Symbolic.eval env' CoreRules.Symbolic.noLengths cond = .ok (.bool flag))
    (inputs : Inputs c env)
    (selected : ∀ (q : Config), CoreRules.ReadPath lexerS3 a routeKeep
        {c with todo := .stmt (.ite prep cond yes no)::c.todo} q →
      q.todo = .stmt (if flag then yes else no)::c.todo →
      ArmResult a origin {q with todo := c.todo} s initial current start finish cursor available
        (if flag then yes else no) (if flag then yesSource else noSource))
    (wrap : ∀ flow final, Prefix fullLayouts fullProgram (if flag then yesSource else noSource) s flow final →
      Prefix fullLayouts fullProgram wholeSource s flow final) :
    ArmResult a origin c s initial current start finish cursor available (.ite prep cond yes no) wholeSource := by
  let startIR := {c with todo := .stmt (.ite prep cond yes no)::c.todo}
  obtain ⟨q,path,qLive,todo,agree⟩ := scalar_select_stage (c := startIR) (Split.live_todo live _) rfl inputs run test
  have data := path
  obtain ⟨_,_,_,_,qFrame,qCallers,_⟩ := data
  have prefixPath := SafePath.of_alloc (read_path_alloc path (fun _ member => member))
  cases selected q path todo with
  | refused t final code body frame callers sourcePath shared =>
    have suffixPath : SafePath a q t := by
      have path := SafePath.of_checked body
      change SafePath a {q with todo := .stmt (if flag then yes else no)::c.todo} t at path
      rwa [Split.restore_todo todo] at path
    have checked : Checked lexerS3 a (.ite prep cond yes no) c .returned [u32 code] t := by
      cases body.segment with
      | returned _ pending scope values =>
        exact SafePath.returned (prefixPath.trans suffixPath) pending values (callers.trans qCallers)
    exact .refused t final code checked (frame.trans qFrame) (callers.trans qCallers) (wrap _ _ sourcePath)
      (by simpa only [qFrame] using shared)
  | normal t final next kind depth body frame callers sourcePath shared candidate header fields locals kindRead =>
    have suffixPath : SafePath a q t := by
      have path := SafePath.of_checked body
      change SafePath a {q with todo := .stmt (if flag then yes else no)::c.todo} t at path
      rwa [Split.restore_todo todo] at path
    have tTodo : t.todo=c.todo := by cases body.segment <;> assumption
    exact .normal t final next kind depth (SafePath.normal (prefixPath.trans suffixPath) tTodo (callers.trans qCallers))
      (frame.trans qFrame) (callers.trans qCallers) (wrap _ _ sourcePath) (by simpa only [qFrame] using shared)
      candidate header fields locals kindRead

#print axioms arm_select
end S6.ScanLine
