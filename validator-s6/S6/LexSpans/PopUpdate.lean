import S6.LexSpans.PopSource

/-!
[inferred] The paired pop update retains every source root outside its three
actual assignments. Count changes in both machines; all eight State fields,
saved values, source coordinates, and complete heap/init remain paired.
-- @ref LLP 0002.003.001#8-the-s6-pilot — pop body source/IR resource update.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open Hoare.CoreRules RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem PopSource.read_ir (source : PopSource a c scope l state count depth code bad popped flag)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : ReadEffect popProtected c.frame c.state t.state)
    (countRead : t.frame.read t.state "count@5214" = .ok (u64 count)) :
    PopSource a t scope l state count depth code bad popped flag :=
  ⟨source.line.pop_prepare frame callers effect countRead,source.poppedRead,source.flagRead,source.writablePopped,source.writableFlag⟩

theorem PopSource.advance (source : PopSource a c scope l state count depth code bad popped flag)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (effect : ReadEffect popProtected c.frame c.state t.state)
    (updated : Inputs t [("count@5214",u64 (count-1)),("popped@7117",u64 (popped+1)),
      ("only_attributes@7150",.bool (levelAttribute a c (count-1)))]) :
    PopSource a t (popBodyScope scope count popped (levelAttribute a c (count-1))) l state (count-1)
      depth code bad (popped+1) (levelAttribute a c (count-1)) := by
  let nextFlag := levelAttribute a c (count-1)
  let final := popBodyScope scope count popped nextFlag
  have changed : S6.ScanLine.LocalEffect ["only_attributes","count","popped"] scope final := pop_body_effect
  have current := current_pop_read source.line.view.ir frame callers effect
    (updated ("count@5214",u64 (count-1)) (by simp))
  have consumed := pop_consumed source.line.view frame effect
  have heap : Joint.Entry.heap t final :=
    ⟨(effect.1.2.1.trans source.line.view.heap.1).trans (congrArg State.mem changed.heap).symm,
      (effect.1.2.2.1.trans source.line.view.heap.2).trans (congrArg State.initialized changed.heap).symm⟩
  obtain ⟨actual,read,agree⟩ := source.line.view.fields
  obtain ⟨typed,typedRead,plain⟩ := source.line.view.schema
  have fields : Joint.FieldEntry.state final state := ⟨actual,(changed.machineRead (by decide)).trans read,agree⟩
  have schema : Schema.StateOK final := ⟨typed,(changed.machineRead (by decide)).trans typedRead,plain⟩
  have params := source.line.view.params.local changed (by
    intro name member
    simp [parameterNames] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp)
  have countRead : machineRead final.context final.loans "count" = .ok (Val.nat .size (count-1)) :=
    (read_put_other (s := popCountScope scope count nextFlag) (name := "popped") (other := "count")
      (value := Val.nat .size (popped+1)) (by decide)).trans
      (read_put_scalar (s := popFlagScope scope nextFlag) (name := "count") (raw := .bits .w64 (BitVec.ofNat 64 (count-1)))
        (kind := .size) (Bool.or_eq_false_iff.mp source.line.view.writableCount).2)
  have view : RootView a t final state (count-1) :=
    ⟨current,params,fields,schema,consumed,countRead,(changed.machineRead (by decide)).trans source.line.view.consumed,
      source.line.view.writableState,source.line.view.writableCount,source.line.view.writableConsumed,heap⟩
  have roots : RootRest scope final := RootRest.local changed (by simp [rootWorkingNames])
  have line : LineSource a t final l state (count-1) depth code bad :=
    ⟨view,source.line.line.after roots,(changed.machineRead (by decide)).trans source.line.savedCount,
      (changed.machineRead (by decide)).trans source.line.savedDepthRead,(changed.machineRead (by decide)).trans source.line.refusal,
      (changed.machineRead (by decide)).trans source.line.badCol,source.line.writableRefusal,source.line.writableBad⟩
  have poppedRead : machineRead final.context final.loans "popped" = .ok (Val.nat .size (popped+1)) :=
    read_put_scalar (s := popCountScope scope count nextFlag) (Bool.or_eq_false_iff.mp source.writablePopped).2
  have flagRead : machineRead final.context final.loans "only_attributes" = .ok (.bool nextFlag) :=
    (read_put_other (s := popCountScope scope count nextFlag) (name := "popped") (other := "only_attributes")
      (value := Val.nat .size (popped+1)) (by decide)).trans
      ((read_put_other (s := popFlagScope scope nextFlag) (name := "count") (other := "only_attributes")
        (value := Val.nat .size (count-1)) (by decide)).trans
        (read_put_bool (s := scope) (name := "only_attributes") (b := nextFlag) (Bool.or_eq_false_iff.mp source.writableFlag).2))
  exact ⟨line,poppedRead,flagRead,source.writablePopped,source.writableFlag⟩

#print axioms PopSource.advance
end S6.LexSpans
