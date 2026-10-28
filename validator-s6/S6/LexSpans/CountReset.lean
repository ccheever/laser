import S6.LexSpans.RestorePair

/-!
[inferred] Recovery writes the actual saved_count value into count. Every
State field, permission and heap observation survives this local assignment.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual recovered count source local.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Recovery
set_option maxRecDepth 32768
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem LineSource.reset_count (source : LineSource a c scope l state old depth code bad)
    (current : Current a t state l.header.count) (consumed : Inputs t [("consumed@5293",u64 a.n)])
    (heap : Joint.Entry.heap t scope) :
    LineSource a t (put scope "count" (Val.nat .size l.header.count)) l state l.header.count depth code bad := by
  let final := put scope "count" (Val.nat .size l.header.count)
  have changed : S6.ScanLine.LocalEffect ["count"] scope final := S6.ScanLine.LocalEffect.put (by simp)
  obtain ⟨actual,read,agree⟩ := source.view.fields
  obtain ⟨typed,typedRead,plain⟩ := source.view.schema
  have fields : Joint.FieldEntry.state final state := ⟨actual,(changed.machineRead (by decide)).trans read,agree⟩
  have schema : Schema.StateOK final := ⟨typed,(changed.machineRead (by decide)).trans typedRead,plain⟩
  have params := source.view.params.local changed (by
    intro name member; simp [parameterNames] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp)
  have view : RootView a t final state l.header.count :=
    ⟨current,params,fields,schema,consumed,read_put_scalar (Bool.or_eq_false_iff.mp source.view.writableCount).2,
      (changed.machineRead (by decide)).trans source.view.consumed,source.view.writableState,source.view.writableCount,source.view.writableConsumed,heap⟩
  exact ⟨view,source.line.after (RootRest.local changed (by simp [rootWorkingNames])),
    (changed.machineRead (by decide)).trans source.savedCount,(changed.machineRead (by decide)).trans source.savedDepthRead,
    (changed.machineRead (by decide)).trans source.refusal,(changed.machineRead (by decide)).trans source.badCol,
    source.writableRefusal,source.writableBad⟩

theorem LineSource.recovery_local (source : LineSource a c scope l state l.header.count depth code bad)
    (ready : Ready a t state l.header.count depth l.next code bad)
    (effect : Hoare.CoreRules.LocalEffect c.frame readonly c.state t.state) :
    LineSource a t scope l state l.header.count depth code bad :=
  source.at_ir (recovery_current ready) (recovery_consumed ready)
    ⟨effect.2.1.trans source.view.heap.1,effect.2.2.1.trans source.view.heap.2⟩

end S6.LexSpans
