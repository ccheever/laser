import S6.ScanLine.Header

/-!
[inferred] Shared outer-body endpoints: rank progress, checked break, or a
pending scalar return. This relation carries no per-branch histories.
-- @ref LLP 0002.003.001#8-the-s6-pilot — one outer-body composition interface.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot

inductive BodyResult (a : EntryInput) (initial : LexState) (start finish available : Nat)
    (c : Config) (s : Scope) (current : LexState) (cursor bad : Nat) (rest : List Task) : Prop where
  | advance (t : Config) (final : Scope) (afterState : LexState) (next nextBad : Nat) (mode : Surface.Flow)
      (path : SafePath a {c with todo := .stmt Scan.body::c.todo} t)
      (frame : t.frame=c.frame) (callers : t.callers=c.callers)
      (todo : t.todo = ScanSplit.headTasks (some [finish-cursor]) rest)
      (body : Prefix fullLayouts fullProgram loopBody s mode final)
      (back : mode=.normal ∨ mode=.continueLoop)
      (header : LoopHeader a initial start finish available t final afterState next nextBad)
      (decrease : finish-next < finish-cursor) : BodyResult a initial start finish available c s current cursor bad rest
  | break_ (t : Config) (final : Scope)
      (path : SafePath a {c with todo := .stmt Scan.body::c.todo} t)
      (frame : t.frame=c.frame) (callers : t.callers=c.callers) (todo : t.todo=rest)
      (body : Prefix fullLayouts fullProgram loopBody s .breakLoop final)
      (header : LoopHeader a initial start finish available t final current cursor bad) :
      BodyResult a initial start finish available c s current cursor bad rest
  | returned (t : Config) (final : Scope) (code : Nat)
      (path : SafePath a {c with todo := .stmt Scan.body::c.todo} t)
      (frame : t.frame=c.frame) (callers : t.callers=c.callers)
      (pending : PendingReturn [u32 code] t)
      (body : Prefix fullLayouts fullProgram loopBody s (.returned (Val.nat .u32 code)) final)
      (shared : SharedStateAgree scanLineFn c.frame t.state final.context) :
      BodyResult a initial start finish available c s current cursor bad rest
end S6.ScanLine
