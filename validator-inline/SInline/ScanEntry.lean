import SInline.ScanFront
import SInline.ScanColumn

-- @ref LLP 0002.003#118-s4-the-route — finish actual begin/column initialization before the scanner's vendor and token selectors.
namespace SInline.ScanEntry
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

def rest (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) : List Task :=
  .stmt (ScanCode.rewrite (code true "RLBRLR")) :: .stmt (ScanCode.rewrite (code true "RLBRR")) ::
    ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)

structure Point (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) where
  frozen : Config
  actual : Config
  sync : Sync o frozen (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state actual)
    b.logical.current b.logical.cursor
  live : LiveFrame inlineScan actual
  effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable
  frozenReads : Inputs frozen (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
    b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  actualReads : Inputs actual (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
    b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  frozenTodo : frozen.todo = .stmt (vendor false) :: vendorRest false o b.logical
  actualTodo : actual.todo = .stmt (ScanCode.rewrite (vendor true)) :: rest o entry b

theorem from_front (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (p : ScanFront.Point o entry b) :
    ∃ q : Point o entry b, ScanRelation.PairedPath o p.frozen p.actual q.frozen q.actual := by
  have argsF : Inputs p.frozen (Scan.Column.inputEnv b.logical.cursor b.logical.current.base) := by
    intro nv member
    simp only [Scan.Column.inputEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl
    · exact p.frozenReads _ (by simp [frontReads])
    · exact p.frozenReads _ (by simp [frontReads])
  have argsV : Inputs p.actual (S4Shape.V2.ScanValues.Column.inputEnv b.logical.cursor b.logical.current.base) := by
    intro nv member
    simp only [S4Shape.V2.ScanValues.Column.inputEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl
    · exact p.actualReads _ (by simp [frontReads])
    · exact p.actualReads _ (by simp [frontReads,frontInput])
  obtain ⟨t,u,column,after,live,effect,badF,badV,carryF,carryV,todoT,todoU⟩ :=
    ScanColumn.column_pair o entry p.frozen p.actual originFrame entryLive p.live p.sync p.effect argsF argsV
      p.frozenTodo p.actualTodo
  have readsF : Inputs t (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
      b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)) := by
    intro nv member
    simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact (carryF "c@1484" (by simp)).trans (p.frozenReads ("c@1484",.bits .w8 (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))) (by simp [frontReads,frontInput]))
    · exact (carryF "begin@1610" (by simp)).trans (p.frozenReads ("begin@1610",u64 b.logical.cursor) (by simp [frontReads]))
    · exact after.endRead _ (by simp)
    · exact badF _ (by simp)
  have readsV : Inputs u (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
      b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1)) := by
    intro nv member
    simp only [carry,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact (carryV "c@1484" (by simp)).trans (p.actualReads ("c@1484",.bits .w8 (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))) (by simp [frontReads,frontInput]))
    · exact (carryV "begin@1610" (by simp)).trans (p.actualReads ("begin@1610",u64 b.logical.cursor) (by simp [frontReads]))
    · have law := after.header_inputs ("end@1289",u64 o.finish) (by simp)
      exact (PrivateProjection.named_read S4Shape.V2.shapeScan inlineScan u entry.state scan_original_locals
        live.shape live.distinct "end@1289" (by decide +kernel)).symm.trans law
    · exact badV _ (by simp)
  let f1 := {t with todo := (.stmt (code false "RLBRL") :: .stmt (code false "RLBRR") ::
    ScanSplit.marker o.finish b.logical.cursor (frozenTail o))}
  let v1 := {u with todo := (.stmt (ScanCode.rewrite (code true "RLBRL")) ::
    .stmt (ScanCode.rewrite (code true "RLBRR")) :: ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry))}
  have firstF : Path lexerS3 o.af t f1 := Path.todoStep lexerS3 o.af t (by
    have next := step_seq lexerS3 {t with todo := (ScanSplit.marker o.finish b.logical.cursor (frozenTail o))}
      (code false "RLBRL") (code false "RLBRR")
    change step lexerS3 {t with todo := (.stmt Scan.bodyRightTail ::
      ScanSplit.marker o.finish b.logical.cursor (frozenTail o))} = _ at next
    rwa [Split.restore_todo todoT] at next)
  have firstV : Path inlineProgram o.av u v1 := Path.todoStep inlineProgram o.av u (by
    have next := step_seq inlineProgram
      {u with todo := (ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry))}
      (ScanCode.rewrite (code true "RLBRL")) (ScanCode.rewrite (code true "RLBRR"))
    change step inlineProgram {u with todo := (.stmt (ScanCode.rewrite rightTail) ::
      ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry))} = _ at next
    rwa [Split.restore_todo todoU] at next)
  let f2 := {t with todo := (.stmt (vendor false) :: vendorRest false o b.logical)}
  let v2 := {u with todo := (.stmt (ScanCode.rewrite (vendor true)) :: rest o entry b)}
  have secondF : Path lexerS3 o.af f1 f2 := Path.todoStep lexerS3 o.af f1
    (step_seq lexerS3 {t with todo := (.stmt (code false "RLBRR") ::
      ScanSplit.marker o.finish b.logical.cursor (frozenTail o))} (vendor false) (code false "RLBRLR"))
  have secondV : Path inlineProgram o.av v1 v2 := Path.todoStep inlineProgram o.av v1
    (step_seq inlineProgram {u with todo := (.stmt (ScanCode.rewrite (code true "RLBRR")) ::
      ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry))}
      (ScanCode.rewrite (vendor true)) (ScanCode.rewrite (code true "RLBRLR")))
  let q : Point o entry b := ⟨f2,v2,after.with_todo _ _,Split.live_todo live _,effect,readsF,readsV,rfl,rfl⟩
  exact ⟨q,column.trans ⟨firstF.trans secondF,firstV.trans secondV,Hoare.ByteEffect.refl _ _⟩⟩

theorem nonslash (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (white : spaceByte (byteAt o.af b.logical.frozen.state.mem b.logical.cursor) = false)
    (slash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) ≠ 47) :
    ∃ q : Point o entry b, ScanRelation.PairedPath o r.logical.frozen r.actual q.frozen q.actual := by
  obtain ⟨p,prefix_⟩ := ScanFront.nonslash o entry originFrame entryLive b r white slash
  obtain ⟨q,path⟩ := from_front o entry originFrame entryLive b p
  exact ⟨q,prefix_.trans path⟩

#print axioms nonslash
end SInline.ScanEntry
