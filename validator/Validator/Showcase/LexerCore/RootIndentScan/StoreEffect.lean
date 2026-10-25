import Validator.Showcase.LexerCore.RootIndentScan.Focus
import Validator.Showcase.LexerCore.RootIndentScan.LevelStack
import Validator.Showcase.LexerCore.RootIndentScan.MemoryTransport

/-!
[inferred] Track the two Level stores independently of local cells and recover
the root's complete effect from their proved byte footprint.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — scratch writes retain initialized caller resources.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem store_effect (a : EntryInput) (c t : Config) (model : State)
    (live : LiveFrame LaserFragment.fn_935 c) (callers : t.callers = c.callers)
    (rel : Hoare.StoreRelation c readonly t.frame t.state model)
    (protectedNames : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ readonly)
    (bytes : Hoare.ByteEffect writes c.state model) : Effect LaserFragment.fn_935 c t writes := by
  let virtual := {t with state := {t.state with mem := c.state.mem, initialized := c.state.initialized,accesses := c.state.accesses}}
  have localEffect : LocalEffect c.frame readonly c.state virtual.state := by
    simpa only [LocalEffect,Hoare.LocalEffect,virtual,rel.1] using rel.2.1
  have pureEffect := effect_of_local (after := virtual) live rel.1 callers
    (localEffect.restrict protectedNames)
  rcases pureEffect with ⟨frame,callers,next,fresh,_,_,cells,params,_⟩
  rcases bytes with ⟨outside,initialized,delta,access,covered⟩
  refine ⟨frame,callers,next,fresh,?_,?_,cells,params,delta,?_,covered⟩
  · intro addr notWritten
    simpa only [rel.2.2.1,rel.2.2.2.1] using outside addr notWritten
  · intro addr old
    rw [rel.2.2.2.1]
    exact initialized addr old
  · exact rel.2.2.2.2.trans access

theorem store_inputs (rel : Hoare.StoreRelation c readonly t.frame t.state model)
    (inputs : Inputs c xs) (protectedNames : ∀ nv ∈ xs, nv.1 ∈ readonly) : Inputs t xs := by
  intro nv member
  rw [rel.1]
  have preserved := rel.2.1.2.2.2.2.2 nv.1 (protectedNames nv member)
  change t.frame.read t.state nv.1 = t.frame.read c.state nv.1 at preserved
  simpa only [rel.1] using preserved.trans (by simpa only [rel.1] using inputs nv member)

theorem live_of_store (live : LiveFrame LaserFragment.fn_935 c)
    (rel : Hoare.StoreRelation c readonly t.frame t.state model)
    (callers : ∀ caller ∈ t.callers, callRank LaserFragment.fn_935.name < callRank caller.frame.function) :
    LiveFrame LaserFragment.fn_935 t := by
  have sameNext : t.state.nextCell = c.state.nextCell := rel.2.1.1
  refine ⟨by simpa only [rel.1] using live.function,by simpa only [rel.1] using live.results,
    by simpa only [rel.1] using live.shape,by simpa only [rel.1] using live.distinct,?_,
    by simpa only [rel.1] using live.roots,?_,callers⟩
  · intro b member
    simpa only [rel.1,sameNext] using live.bounds b (by simpa only [rel.1] using member)
  · intro cell bound
    rw [rel.2.1.2.2.2.2.1 cell (by
      intro b member
      have := (live.bounds b (by simpa only [rel.1] using member)).1
      omega)]
    exact live.fresh cell (by omega)

end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
