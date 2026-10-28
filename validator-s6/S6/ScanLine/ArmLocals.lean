import S6.ScanLine.TemplateScope

/-!
[inferred] Every selected arm restores the token's captured begin, diagnostic
cell and token descriptor, including inherited reservations after nested calls.
-- @ref LLP 0002.003.001#8-the-s6-pilot — common arm endpoint observations.
-/
namespace S6.ScanLine
open Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
structure ArmLocals (s t : Scope) : Prop where
  beginRead : machineRead t.context t.loans "begin" = machineRead s.context s.loans "begin"
  badRead : t.context.read "bad_col" = s.context.read "bad_col"
  tokens : machineRead t.context t.loans "toks" = machineRead s.context s.loans "toks"
  reservations : t.context.reservations = s.context.reservations

namespace ArmLocals
variable {s t u : Scope}
theorem refl : ArmLocals s s := ⟨rfl,rfl,rfl,rfl⟩
theorem trans (first : ArmLocals s t) (last : ArmLocals t u) : ArmLocals s u :=
  ⟨last.beginRead.trans first.beginRead,last.badRead.trans first.badRead,last.tokens.trans first.tokens,last.reservations.trans first.reservations⟩
theorem of_effect (effect : LocalEffect writes s t)
    (begin_ : "begin" ∉ writes) (bad : "bad_col" ∉ writes) (tokens : "toks" ∉ writes) : ArmLocals s t :=
  ⟨effect.machineRead begin_,effect.reads "bad_col" bad,effect.machineRead tokens,effect.reservations⟩
theorem with_heap : ArmLocals s (withHeap s heap) := ⟨rfl,rfl,rfl,rfl⟩
end ArmLocals
end S6.ScanLine
