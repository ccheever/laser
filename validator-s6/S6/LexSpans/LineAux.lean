import S6.LexSpans.LineSource
import S6.LexSpans.RangePaths

/-!
[inferred] Working range locals preserve the real line/state correspondence.
-- @ref LLP 0002.003.001#8-the-s6-pilot — local range bookkeeping at actual Scopes.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option backward.isDefEq.respectTransparency false

theorem LineSource.aux (source : LineSource a c scope l state count depth code bad)
    (effect : S6.ScanLine.LocalEffect ["j"] scope final) :
    LineSource a c final l state count depth code bad := by
  have view := source.view.local effect (by decide) (by decide) (by decide) (by
    intro name member
    simp [parameterNames] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp)
  exact ⟨view,source.line.after (RootRest.local effect (by simp [rootWorkingNames])),
    (effect.machineRead (by decide)).trans source.savedCount,
    (effect.machineRead (by decide)).trans source.savedDepthRead,
    (effect.machineRead (by decide)).trans source.refusal,
    (effect.machineRead (by decide)).trans source.badCol,
    by simpa only [effect.loans,effect.readonly "refusal" (by decide)] using source.writableRefusal,
    by simpa only [effect.loans,effect.readonly "bad_col" (by decide)] using source.writableBad⟩

end S6.LexSpans
