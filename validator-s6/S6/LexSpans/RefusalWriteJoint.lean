import S6.LexSpans.RefusalSource
import S6.LexSpans.RefusalExact
import S6.LexSpans.RestorePair

/-!
[inferred] The three refusal stores agree byte-for-byte before nref advances.
The old initialized prefix remains available while the newly written record
is carried by Written for the following checked increment.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired refusal-record append.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Recovery
open Hoare
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem refusal_prefix_mono (prefix_ : RefusalPrefix a c upper) (lower : count ≤ upper) : RefusalPrefix a c count := by
  refine ⟨by have := prefix_.1; omega,?_,?_⟩
  · intro j hj
    exact prefix_.2.1 j (by omega)
  · intro i hi
    exact prefix_.2.2 i (by omega)

theorem written_current (written : Written a c state count depth next code bad) : Current a c (depthState state depth) count :=
  ⟨written.buffers,written.live,written.callers,written.bounded,current_reads (fun nv member => written.reads nv (List.mem_cons_of_mem _ member)),written.tokens,
    refusal_prefix_mono written.refs (by simp [depthState])⟩

theorem refusal_write_source_joint (ready : DepthReady a c state l.header.count depth l.next code bad)
    (source : LineSource a c scope l (depthState state depth) l.header.count depth code bad)
    (todo : c.todo = .stmt idPart::.stmt otherFields::rest) (index : state.nref<20)
    (codeBounds : 1≤code ∧ code≤7) (lineBounds : 1≤state.line ∧ state.line≤a.n) (colBounds : 1≤bad ∧ bad≤a.n+1)
    (idReads : Inputs c (("$index287",u64 state.nref)::commonEnv a (depthState state depth) l.header.count l.header.count depth l.next code bad)) :
    ∃ t, Path a c t ∧ Written a t state l.header.count depth l.next code bad ∧
      t.todo = .stmt incPart::.stmt (.seq setRef stopPart)::rest ∧
      LineSource a t (refusalFieldsScope a scope state.nref code state.line bad) l (depthState state depth) l.header.count depth code bad ∧
      ScanLine.Prefix fullLayouts fullProgram [refusalIdSource,refusalLineSource,refusalColSource] scope .normal
        (refusalFieldsScope a scope state.nref code state.line bad) := by
  obtain ⟨t,path,written,todo,memory,initialized⟩ := write_fields_exact ready todo index codeBounds lineBounds colBounds idReads
  have shared := refusal_fields_shared (a := a) (i := state.nref) (code := code) (line := state.line) (bad := bad) source.view.heap
  have heap : Joint.Entry.heap t (refusalFieldsScope a scope state.nref code state.line bad) :=
    ⟨memory.trans shared.1,initialized.trans shared.2⟩
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro nv member; cases List.mem_singleton.mp member
    exact written.reads ("consumed@5293",u64 a.n) (by simp [commonEnv])
  have view : RootView a t (refusalFieldsScope a scope state.nref code state.line bad) (depthState state depth) l.header.count :=
    ⟨written_current written,source.view.params.store.store.store,state_store (state_store (state_store source.view.fields)),
      schema_store (schema_store (schema_store source.view.schema)),consumed,source.view.countRead,source.view.consumed,
      source.view.writableState,source.view.writableCount,source.view.writableConsumed,heap⟩
  have after : LineSource a t (refusalFieldsScope a scope state.nref code state.line bad) l (depthState state depth) l.header.count depth code bad :=
    ⟨view,source.line.after (fun _ _ => rfl),source.savedCount,source.savedDepthRead,source.refusal,source.badCol,source.writableRefusal,source.writableBad⟩
  exact ⟨t,path,written,todo,after,(by simpa only [depthState] using refusal_fields_source source index)⟩

#print axioms refusal_write_source_joint
end S6.LexSpans
