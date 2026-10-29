import S6.LexSpans.LineSource
import Validator.Showcase.LexerCore.RootIndentScan.PopLoop

/-!
[inferred] Pop preparation and bodies preserve every State cell and all bytes,
while count is supplied by the actual checked output read. This retains the
root resources without pretending count belongs to the readonly footprint.
-- @ref LLP 0002.003.001#8-the-s6-pilot — changing-count pop resource correspondence.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open Hoare.CoreRules RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem current_pop_read (current : Current a c state count)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : ReadEffect popProtected c.frame c.state t.state)
    (countRead : t.frame.read t.state "count@5214" = .ok (u64 nextCount)) :
    Current a t state nextCount := by
  have stateInputs : Inputs t (state.values "s@5117") :=
    read_inputs effect frame current.2.2.2.2.1.append.1
      (by simp [LexState.values,popProtected,tabProtected,LexState.names])
  have parameters : Inputs c [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] := by
    intro pair member
    exact current.2.2.2.2.1 pair (List.mem_append_right _ (List.mem_cons_of_mem _ member))
  have afterParameters := read_inputs effect frame parameters (by simp [popProtected,tabProtected])
  have memory : t.state.mem = c.state.mem := effect.1.2.1
  have initialized : t.state.initialized = c.state.initialized := effect.1.2.2.1
  have allInputs : Inputs t (state.values "s@5117" ++ [("count@5214",u64 nextCount),
      ("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) := by
    apply stateInputs.join
    intro pair member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact countRead
    · exact afterParameters ("n@4773",u64 a.n) (by simp)
    · exact afterParameters ("tok_cap@4807",u64 a.tokenCapacity) (by simp)
  refine ⟨?_,ScanSplit.Quoted.read_live current.2.1 frame callers effect,callers.trans current.2.2.1,
    current.2.2.2.1,allInputs,?_,?_⟩
  · exact ⟨context_of_same_bytes current.1.1 frame effect.1.2.1 effect.1.2.2.1,
      by simpa only [frame] using current.1.2⟩
  · simpa only [TokenPrefix,Initialized,memory,initialized] using current.2.2.2.2.2.1
  · simpa only [RefusalPrefix,Initialized,memory,initialized] using current.2.2.2.2.2.2

theorem pop_consumed (view : RootView a c scope state count)
    (frame : t.frame = c.frame) (effect : ReadEffect popProtected c.frame c.state t.state) :
    Inputs t [("consumed@5293",u64 a.n)] :=
  read_inputs effect frame view.irConsumed (by simp [popProtected,tabProtected])

theorem LineSource.pop_prepare (source : LineSource a c scope l state count depth code bad)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : ReadEffect popProtected c.frame c.state t.state)
    (countRead : t.frame.read t.state "count@5214" = .ok (u64 count)) :
    LineSource a t scope l state count depth code bad :=
  source.at_ir (current_pop_read source.view.ir frame callers effect countRead) (pop_consumed source.view frame effect)
    ⟨effect.1.2.1.trans source.view.heap.1,effect.1.2.2.1.trans source.view.heap.2⟩

#print axioms current_pop_read
end S6.LexSpans
