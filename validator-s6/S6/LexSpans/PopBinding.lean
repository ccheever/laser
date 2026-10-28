import S6.LexSpans.PopSource

/-!
[inferred] The two mutable pop locals are fresh under the frozen root entry.
They do not constrain the source heap or State, and arbitrary old caller values
are replaced by the actual source bindings.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual pop-local initialization.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def popBindingScope (scope : Scope) : Scope := bind (bind scope "popped" true (Val.nat .size 0)) "only_attributes" true (.bool false)
def popBindingsSource : List Surface.Stmt := [
  .binding true "popped" (some (.int .size)) (.num .size 0),.letMut "only_attributes" (.boolean false)]

theorem pop_bindings_source : ScanLine.Prefix fullLayouts fullProgram popBindingsSource scope .normal (popBindingScope scope) :=
  ScanLine.Prefix.binding (ExprPath.num (k := .size) (n := 0) (by decide))
    (Prefix.letMut (ExprPath.boolean (b := false)) Prefix.nil)

theorem pop_bindings_ready (source : LineSource a c scope l state count depth code bad) :
    PopSource a c (popBindingScope scope) l state count depth code bad 0 false := by
  have effect : S6.ScanLine.LocalEffect ["popped","only_attributes"] scope (popBindingScope scope) :=
    (S6.ScanLine.LocalEffect.bind (by simp)).trans (S6.ScanLine.LocalEffect.bind (by simp))
  have view := source.view.local effect (by decide) (by decide) (by decide) (by
    intro name member; simp [parameterNames] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp)
  have line : LineSource a c (popBindingScope scope) l state count depth code bad :=
    ⟨view,source.line.after (RootRest.local effect (by simp [rootWorkingNames])),
      (effect.machineRead (by decide)).trans source.savedCount,(effect.machineRead (by decide)).trans source.savedDepthRead,
      (effect.machineRead (by decide)).trans source.refusal,(effect.machineRead (by decide)).trans source.badCol,
      effect.allowed (by decide) source.writableRefusal,effect.allowed (by decide) source.writableBad⟩
  refine ⟨line,?_,?_,?_,?_⟩
  · exact (read_bind_other (s := bind scope "popped" true (Val.nat .size 0)) (name := "only_attributes")
      (mutable_ := true) (value := .bool false) (by decide)).trans
      (read_bind_scalar (source.view.params.locals "popped" (by decide)))
  · exact read_bind_bool (source.view.params.locals "only_attributes" (by decide))
  · exact writable_bind_other (writable_bind_mutable (source.view.params.locals "popped" (by decide))) (by decide)
  · exact writable_bind_mutable (source.view.params.locals "only_attributes" (by decide))

#print axioms pop_bindings_ready
end S6.LexSpans
