import SInline.ScanNondash
import S4Shape.V2.ScanJoint.DecimalEntry

-- @ref LLP 0002.003#118-s4-the-route — derive actual decimal-arm admission from the proved load and selectors, without an assumed target prefix.
namespace SInline.ScanDecimalEntry
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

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
  frozenTodo : frozen.todo = .stmt ScanDecimal.arm :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical
  actualTodo : actual.todo = .stmt (ScanCode.rewrite S4Shape.V2.ScanProgress.Decimal.arm) :: ScanNondash.commitRest o entry b

theorem enter (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (selected : S4Shape.V2.ScanProgress.Decimal (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
      (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1))) :
    ∃ q : Point o entry b, ScanRelation.PairedPath o r.logical.frozen r.actual q.frozen q.actual := by
  let byte := b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)
  have digit : digitByte byte.toNat = true := selected.2.2
  have bounds : 48 ≤ byte.toNat ∧ byte.toNat ≤ 57 := by simpa [digitByte] using digit
  have slash : byte ≠ 47 := by intro same; simp [same] at bounds
  have dash : byte ≠ 45 := by intro same; simp [same] at bounds
  obtain ⟨e,prefix_⟩ := ScanEntry.nonslash o entry originFrame entryLive b r selected.1 slash
  obtain ⟨p,routed⟩ := ScanNondash.route o entry originFrame entryLive b e dash
  have flag : ScanSplit.IdentPunct.identifierFlag byte b.logical.cursor b.logical.cursor = false := by
    simp [ScanSplit.IdentPunct.identifierFlag,letterByte]
    omega
  have inputF : Inputs p.frozen [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact p.frozenReads _ (by simp [carry,byte])
  have inputV : Inputs p.actual [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact p.actualReads _ (by simp [carry,byte])
  obtain ⟨outF,execF,testF⟩ := S4Shape.V2.ScanJoint.Decimal.digit_true_certificate false byte digit
  obtain ⟨outV,execV,testV⟩ := S4Shape.V2.ScanJoint.Decimal.digit_true_certificate true byte digit
  have todoF := p.frozenTodo
  have todoV := p.actualTodo
  change p.frozen.todo = .stmt (if ScanSplit.IdentPunct.identifierFlag byte b.logical.cursor b.logical.cursor then _ else _) :: _ at todoF
  change p.actual.todo = .stmt (ScanCode.rewrite (if ScanSplit.IdentPunct.identifierFlag byte b.logical.cursor b.logical.cursor then _ else _)) :: _ at todoV
  simp only [flag,Bool.false_eq_true,ite_false] at todoF todoV
  rw [digit_shape] at todoF todoV
  obtain ⟨f,v,path,sync,live,effect,_,_,todoT,todoU,keepF,keepV⟩ := ScanSelect.pair o entry p.frozen p.actual
    originFrame entryLive p.live p.sync p.effect (fun _ h => List.mem_append_left _ h)
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV) todoF todoV
    (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV) testF testV
  exact ⟨⟨f,v,sync,live,effect,carry_preserved p.frozenReads keepF,carry_preserved p.actualReads keepV,todoT,todoU⟩,
    prefix_.trans (routed.trans path)⟩

#print axioms enter
end SInline.ScanDecimalEntry
