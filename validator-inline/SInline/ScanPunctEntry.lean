import SInline.ScanNondash
import S4Shape.V2.ScanJoint.PunctEntryCode

-- @ref LLP 0002.003#118-s4-the-route — execute all four actual punctuation selectors using the existing V2 certificates and preserve the inline caller continuation.
namespace SInline.ScanPunctEntry
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure Point (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (p : ScanNondash.Point o entry b) where
  frozen : Config
  actual : Config
  path : ScanRelation.PairedPath o p.frozen p.actual frozen actual
  sync : Sync o frozen (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state actual)
    b.logical.current b.logical.cursor
  live : LiveFrame inlineScan actual
  effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable
  frozenReads : Inputs frozen (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
    b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  actualReads : Inputs actual (carry (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor))
    b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  frozenTodo : frozen.todo = .stmt (punctBody false) :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical
  actualTodo : actual.todo = .stmt (ScanCode.rewrite (punctBody true)) :: ScanNondash.commitRest o entry b

theorem enter (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry)
    (p : ScanNondash.Point o entry b)
    (selected : S4Shape.V2.ScanProgress.Identifier (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
      (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1)))
    (flag : ScanSplit.IdentPunct.identifierFlag
      (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) b.logical.cursor b.logical.cursor = false) :
    Nonempty (Point o entry b p) := by
  let byte := b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)
  have protects : ∀ name ∈ Scan.scanKeep, name ∈ routeKeep := fun _ h => List.mem_append_left _ h
  have inputF : Inputs p.frozen [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact p.frozenReads ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  have inputV : Inputs p.actual [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact p.actualReads ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  obtain ⟨envF,execF,testF⟩ := digit_false_certificate false byte selected.2.2.1
  obtain ⟨envV,execV,testV⟩ := digit_false_certificate true byte selected.2.2.1
  obtain ⟨f1,v1,p1,s1,l1,e1,_,_,todoF,todoV,keepF,keepV⟩ := ScanSelect.pair o entry p.frozen p.actual originFrame entryLive p.live p.sync p.effect protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    (by have h : p.frozen.todo = Task.stmt (nonIdentifier false) :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical := by simpa only [flag,Bool.false_eq_true,ite_false] using p.frozenTodo
        rw [digit_shape] at h; exact h)
    (by have h : p.actual.todo = Task.stmt (ScanCode.rewrite (nonIdentifier true)) :: ScanNondash.commitRest o entry b := by simpa only [flag,Bool.false_eq_true,ite_false] using p.actualTodo
        rw [digit_shape] at h; exact h)
    (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV) testF testV
  have carryF := carry_preserved p.frozenReads keepF
  have carryV := carry_preserved p.actualReads keepV
  have inputF : Inputs f1 [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact carryF ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  have inputV : Inputs v1 [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact carryV ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  obtain ⟨envF,execF,testF⟩ := quote_false_certificate false byte selected.2.2.2.1
  obtain ⟨envV,execV,testV⟩ := quote_false_certificate true byte selected.2.2.2.1
  obtain ⟨f2,v2,p2,s2,l2,e2,_,_,todoF,todoV,keepF,keepV⟩ := ScanSelect.pair o entry f1 v1 originFrame entryLive l1 s1 e1 protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    (by change f1.todo = .stmt (afterDigit false) :: _ at todoF; rw [quote_shape] at todoF; exact todoF)
    (by change v1.todo = .stmt (ScanCode.rewrite (afterDigit true)) :: _ at todoV; rw [quote_shape] at todoV; exact todoV)
    (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV) testF testV
  have carryF := carry_preserved carryF keepF
  have carryV := carry_preserved carryV keepV
  have inputF : Inputs f2 [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact carryF ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  have inputV : Inputs v2 [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact carryV ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  obtain ⟨envF,execF,testF⟩ := template_false_certificate false byte selected.2.2.2.2.1
  obtain ⟨envV,execV,testV⟩ := template_false_certificate true byte selected.2.2.2.2.1
  obtain ⟨f3,v3,p3,s3,l3,e3,_,_,todoF,todoV,keepF,keepV⟩ := ScanSelect.pair o entry f2 v2 originFrame entryLive l2 s2 e2 protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    (by change f2.todo = .stmt (afterQuote false) :: _ at todoF; rw [template_shape] at todoF; exact todoF)
    (by change v2.todo = .stmt (ScanCode.rewrite (afterQuote true)) :: _ at todoV; rw [template_shape] at todoV; exact todoV)
    (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV) testF testV
  have carryF := carry_preserved carryF keepF
  have carryV := carry_preserved carryV keepV
  have inputF : Inputs f3 [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact carryF ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  have inputV : Inputs v3 [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact carryV ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  obtain ⟨envF,execF,testF⟩ := color_false_certificate false byte selected.2.2.2.2.2
  obtain ⟨envV,execV,testV⟩ := color_false_certificate true byte selected.2.2.2.2.2
  obtain ⟨f,v,p4,s4,l4,e4,_,_,todoF,todoV,keepF,keepV⟩ := ScanSelect.pair o entry f3 v3 originFrame entryLive l3 s3 e3 protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    (by change f3.todo = .stmt (afterTemplate false) :: _ at todoF; rw [color_shape] at todoF; exact todoF)
    (by change v3.todo = .stmt (ScanCode.rewrite (afterTemplate true)) :: _ at todoV; rw [color_shape] at todoV; exact todoV)
    (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV) testF testV
  exact ⟨⟨f,v,p1.trans (p2.trans (p3.trans p4)),s4,l4,e4,
    carry_preserved carryF keepF,carry_preserved carryV keepV,todoF,todoV⟩⟩

#print axioms enter
end SInline.ScanPunctEntry
