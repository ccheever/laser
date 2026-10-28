import S6.LexSpans.LineSource

/-!
[inferred] A source heap-only store retains every real line local and State
field; a checked IR memory model supplies the new all-address correspondence.
-- @ref LLP 0002.003.001#8-the-s6-pilot — whole-heap root store composition.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine
set_option backward.isDefEq.respectTransparency false

theorem LineSource.store (source : LineSource a c scope l state count depth code bad)
    (current : RootSplit.Current a t state count) (consumed : Inputs t [("consumed@5293",u64 a.n)])
    (heap : Joint.Entry.heap t (storeField scope addr field value)) :
    LineSource a t (storeField scope addr field value) l state count depth code bad := by
  refine ⟨⟨current,source.view.params.store,state_store source.view.fields,schema_store source.view.schema,
    consumed,source.view.countRead,source.view.consumed,source.view.writableState,source.view.writableCount,source.view.writableConsumed,heap⟩,
    source.line.after (fun _ _ => rfl),source.savedCount,source.savedDepthRead,source.refusal,source.badCol,source.writableRefusal,source.writableBad⟩

end S6.LexSpans
