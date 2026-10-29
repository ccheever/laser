import S6.LexSpans.SourceHeader

/-!
[inferred] Pure source bindings and independent IR setup segments preserve the
same complete root view. These adapters carry no new execution assumptions.
-- @ref LLP 0002.003.001#8-the-s6-pilot — share scalar/root correspondence across stage assembly.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem RootView.bind_aux (view : RootView a c s state count)
    (fresh : name ∉ ["s","count","consumed"]) (param : name ∉ parameterNames) :
    RootView a c (bind s name mutable_ value) state count := by
  apply view.local (writes := [name]) (S6.ScanLine.LocalEffect.bind (by simp))
  · simp only [List.mem_singleton]
    exact fun same => fresh (by simp [←same])
  · simp only [List.mem_singleton]
    exact fun same => fresh (by simp [←same])
  · simp only [List.mem_singleton]
    exact fun same => fresh (by simp [←same])
  · intro other member
    simp only [List.mem_singleton]
    exact fun same => param (same ▸ member)

theorem RootView.pure_ir (view : RootView a c s state count)
    (current : RootSplit.Current a t state count) (consumed : Inputs t [("consumed@5293",u64 a.n)])
    (memory : t.state.mem = c.state.mem) (initialized : t.state.initialized = c.state.initialized) :
    RootView a t s state count :=
  view.at_ir current consumed ⟨memory.trans view.heap.1,initialized.trans view.heap.2⟩

end S6.LexSpans
