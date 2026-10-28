import S6.LexSpans.RootPrefix

/-!
[inferred] The declaration and snapshot stages change State, the temporary
last record, and the captured range local j. Every line-coordinate root remains
readable with exactly its original value, even across heap-changing stores.
-- @ref LLP 0002.003.001#8-the-s6-pilot — retain actual source coordinates between root stages.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
set_option backward.isDefEq.respectTransparency false

def rootWorkingNames : List String :=
  ["s","last","j","saved_count","saved_depth","refusal","bad_col","count","popped","only_attributes","consumed"]

def RootRest (s t : Scope) : Prop := ∀ name, name ∉ rootWorkingNames →
  machineRead t.context t.loans name = machineRead s.context s.loans name

theorem RootRest.refl : RootRest s s := fun _ _ => rfl
theorem RootRest.trans (first : RootRest s t) (last : RootRest t u) : RootRest s u :=
  fun name absent => (last name absent).trans (first name absent)
theorem RootRest.local (effect : S6.ScanLine.LocalEffect writes s t)
    (subset : ∀ name ∈ writes, name ∈ rootWorkingNames) : RootRest s t := by
  intro name absent
  exact effect.machineRead (fun member => absent (subset name member))

def CopyRest (s t : Scope) : Prop := ∀ name, name ≠ "j" →
  machineRead t.context t.loans name = machineRead s.context s.loans name

theorem CopyRest.refl : CopyRest s s := fun _ _ => rfl
theorem CopyRest.trans (first : CopyRest s t) (last : CopyRest t u) : CopyRest s u :=
  fun name absent => (last name absent).trans (first name absent)
theorem CopyRest.local (effect : S6.ScanLine.LocalEffect ["j"] s t) : CopyRest s t :=
  fun name absent => effect.machineRead (by simpa only [List.mem_singleton] using absent)
theorem CopyRest.root (same : CopyRest s t) : RootRest s t :=
  fun name absent => same name (fun eq => absent (by simp [rootWorkingNames,eq]))

end S6.LexSpans
