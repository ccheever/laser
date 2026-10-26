import S4Shape.V2.ScanJoint.PunctEntryCode

-- @ref LLP 0002.003#118-s4-the-route — retain the actual paired prefix to the punctuation body and name only the remaining body sub-row.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint Header)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure PunctPoint (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (p : RoutedPoint o b r) where
  frozen : Config
  variant : Config
  path : PairedPath o p.frozen p.variant frozen variant
  sync : Sync o frozen variant b.current b.cursor
  frozenReads : Inputs frozen (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  variantReads : Inputs variant (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  frozenTodo : frozen.todo = .stmt (punctBody false) :: commitRest false o b
  variantTodo : variant.todo = .stmt (punctBody true) :: commitRest true o b

theorem punct_entry (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r)
    (selected : ScanProgress.Identifier (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1)))
    (flag : ScanSplit.IdentPunct.identifierFlag
      (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) p.vendor b.cursor = false) :
    Nonempty (PunctPoint o b r p) := by
  let byte := b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)
  have protects : ∀ name ∈ Scan.scanKeep, name ∈ routeKeep := fun _ h => List.mem_append_left _ h
  have inputF : Inputs p.frozen [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact p.frozenReads ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  have inputV : Inputs p.variant [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact p.variantReads ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  obtain ⟨envF,execF,testF⟩ := digit_false_certificate false byte selected.2.2.1
  obtain ⟨envV,execV,testV⟩ := digit_false_certificate true byte selected.2.2.1
  obtain ⟨f1,v1,p1,s1,_,_,todoF,todoV,keepF,keepV⟩ := select_pair p.sync protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    (by have h : p.frozen.todo = Task.stmt (nonIdentifier false) :: commitRest false o b := by simpa only [flag,Bool.false_eq_true,ite_false] using p.frozenTodo
        rw [digit_shape] at h; exact h)
    (by have h : p.variant.todo = Task.stmt (nonIdentifier true) :: commitRest true o b := by simpa only [flag,Bool.false_eq_true,ite_false] using p.variantTodo
        rw [digit_shape] at h; exact h)
    execF execV testF testV
  have carryF := carry_preserved p.frozenReads keepF
  have carryV := carry_preserved p.variantReads keepV
  have inputF : Inputs f1 [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact carryF ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  have inputV : Inputs v1 [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact carryV ("c@1484",.bits .w8 byte) (by simp [carry,byte])
  obtain ⟨envF,execF,testF⟩ := quote_false_certificate false byte selected.2.2.2.1
  obtain ⟨envV,execV,testV⟩ := quote_false_certificate true byte selected.2.2.2.1
  obtain ⟨f2,v2,p2,s2,_,_,todoF,todoV,keepF,keepV⟩ := select_pair s1 protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    (by change f1.todo = .stmt (afterDigit false) :: _ at todoF; rw [quote_shape] at todoF; exact todoF)
    (by change v1.todo = .stmt (afterDigit true) :: _ at todoV; rw [quote_shape] at todoV; exact todoV)
    execF execV testF testV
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
  obtain ⟨f3,v3,p3,s3,_,_,todoF,todoV,keepF,keepV⟩ := select_pair s2 protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    (by change f2.todo = .stmt (afterQuote false) :: _ at todoF; rw [template_shape] at todoF; exact todoF)
    (by change v2.todo = .stmt (afterQuote true) :: _ at todoV; rw [template_shape] at todoV; exact todoV)
    execF execV testF testV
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
  obtain ⟨f,v,p4,s4,_,_,todoF,todoV,keepF,keepV⟩ := select_pair s3 protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    (by change f3.todo = .stmt (afterTemplate false) :: _ at todoF; rw [color_shape] at todoF; exact todoF)
    (by change v3.todo = .stmt (afterTemplate true) :: _ at todoV; rw [color_shape] at todoV; exact todoV)
    execF execV testF testV
  exact ⟨⟨f,v,p1.trans (p2.trans (p3.trans p4)),s4,
    carry_preserved carryF keepF,carry_preserved carryV keepV,todoF,todoV⟩⟩

def PunctBody : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r)
      (q : PunctPoint o b r p),
    (∃ f v, PairedPath o q.frozen q.variant f v ∧ Finished o f v) ∨
      ∃ h : Header o, PairedPath o q.frozen q.variant h.frozen h.variant ∧ b.cursor < h.cursor

theorem punctuation_of_body (body : PunctBody) : Punctuation := by
  intro o b r p selected flag
  obtain ⟨q⟩ := punct_entry o b r p selected flag
  rcases body o b r p q with ⟨f,v,path,finish⟩ | ⟨h,path,larger⟩
  · exact Or.inl ⟨f,v,q.path.trans path,finish⟩
  · exact Or.inr ⟨h,q.path.trans path,larger⟩

#print axioms punct_entry
#print axioms punctuation_of_body
end S4Shape.V2.ScanJoint.Identifier
