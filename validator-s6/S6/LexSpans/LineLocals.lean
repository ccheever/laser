import S6.LexSpans.RootRest

/-!
[inferred] The immutable coordinates of a nonblank physical line stay paired
with the IR line resources while indentation and refusal locals are updated.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source scalar boundary between root stages.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false

structure LineLocals (s : Scope) (pos finish next : Nat) (tab : Bool) (indent : Nat) : Prop where
  posRead : machineRead s.context s.loans "pos" = .ok (Val.nat .size pos)
  endRead : machineRead s.context s.loans "end" = .ok (Val.nat .size finish)
  nextRead : machineRead s.context s.loans "next" = .ok (Val.nat .size next)
  tabRead : machineRead s.context s.loans "tab" = .ok (.bool tab)
  indentRead : machineRead s.context s.loans "indent" = .ok (Val.nat .size indent)

theorem LineLocals.after (line : LineLocals s pos finish next tab indent) (same : RootRest s t) :
    LineLocals t pos finish next tab indent :=
  ⟨(same "pos" (by decide)).trans line.posRead,(same "end" (by decide)).trans line.endRead,
   (same "next" (by decide)).trans line.nextRead,(same "tab" (by decide)).trans line.tabRead,
   (same "indent" (by decide)).trans line.indentRead⟩

end S6.LexSpans
