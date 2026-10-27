import SInline.BorrowedNested

-- @ref LLP 0002.003#118-s4-the-route — restore actual root callers after refining an isolated borrowed helper; execution transport needs no caller-cell map.
namespace SInline.BorrowedEntries
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape
open S4Shape.Callee
open S4Shape.V2.RootJoint.CallsReadTransport
open S4Shape.V2.RootJoint.CallsNestedCallers
variable {q : Program}
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure BorrowedSetup (q : Program) (fn vn : Function) (P : EntryInput → Config → Prop) (a : EntryInput) (c d : Config) where
  source : Config
  target : Config
  frozen : CallSetup lexerS3 fn c source
  variant : CallSetup q vn d target
  readySource : FrameReady fn source
  readyTarget : FrameReady vn target
  entry : Invocation q fn vn P
  sourceInput : entry.af = a
  targetInput : entry.av = a
  sourceEntry : entry.frozen = withCallers [] source
  targetEntry : entry.variant = withCallers [] target

theorem borrowed_runs {writes : EntryInput → Config → Addr → Prop} {mutable : List Name} (setup : BorrowedSetup q fn vn P a c d)
    (refines : S4Shape.Callee.FunctionRefines q fn vn P writes mutable)
    (noRoot : NoRootCalls q)
    (scopeF : c.callers = []) (scopeV : d.callers = [])
    (rootF : c.frame.function = "lex_spans") (rootV : d.frame.function = "lex_spans")
    (lookupF : lexerS3.function fn.name = .ok fn) (lookupV : q.function vn.name = .ok vn) :
    ∃ values t u n k,
      Segment lexerS3 fn.body setup.source .returned values t n ∧
      Segment q vn.body setup.target .returned values u k ∧
      AccessSafe lexerS3 a n {setup.source with todo := .stmt fn.body :: setup.source.todo} ∧
      AccessSafe q a k {setup.target with todo := .stmt vn.body :: setup.target.todo} ∧
      ImmutablePreserved lexerS3 a setup.source.state.mem t.state.mem ∧
      ImmutablePreserved q a setup.target.state.mem u.state.mem ∧
      Effect fn setup.source t (writes a setup.entry.frozen) mutable ∧
      Effect vn setup.target u (writes a setup.entry.frozen) mutable ∧ PublicEqual (Public a) t u ∧
      (∀ cell, setup.entry.entries.cells.owns cell → t.state.cells cell = u.state.cells (setup.entry.entries.cells.rename cell)) := by
  have eqF : appendCallers setup.source.callers setup.entry.frozen = setup.source := by
    rw [setup.sourceEntry]; cases setup.source; rfl
  have eqV : appendCallers setup.target.callers setup.entry.variant = setup.target := by
    rw [setup.targetEntry]; cases setup.target; rfl
  obtain ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,effectF,effectV,memory,cells⟩ :=
    nested_runs refines setup.entry (by rw [setup.sourceEntry]; rfl) (by rw [setup.targetEntry]; rfl)
      (by rw [setup.sourceEntry]; exact setup.frozen.empty) (by rw [setup.targetEntry]; exact setup.variant.empty)
      lookupF lookupV (bodies_of_no_root_calls frozen_no_root_calls (root_saved_names setup.frozen scopeF rootF))
      (bodies_of_no_root_calls noRoot (root_saved_names setup.variant scopeV rootV))
  rw [eqF] at runF effectF
  rw [eqV] at runV effectV
  refine ⟨values,t,u,n,k,runF,runV,?_,?_,?_,?_,?_,?_,?_,cells⟩
  · simpa only [setup.sourceInput,setup.sourceEntry,appendCallers,withCallers,List.nil_append] using safeF
  · simpa only [setup.targetInput,setup.targetEntry,appendCallers,withCallers,List.nil_append] using safeV
  · simpa only [setup.sourceInput,setup.sourceEntry,withCallers] using immutableF
  · simpa only [setup.targetInput,setup.targetEntry,withCallers] using immutableV
  · simpa only [setup.sourceInput] using effectF
  · simpa only [setup.sourceInput] using effectV
  · simpa only [setup.sourceInput] using memory

#print axioms borrowed_runs
end SInline.BorrowedEntries
