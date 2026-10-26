import S4Shape.V2.ScanJoint.QuotedCode

-- @ref LLP 0002.003#118-s4-the-route — execute the shared prefix and actual three quoted selectors before assuming any arm replay.
namespace S4Shape.V2.ScanJoint.Quoted
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint)
open Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure Point (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (flavor : Flavor) (codeF codeV : Stmt) where
  frozen : Config
  variant : Config
  path : PairedPath o r.frozen r.variant frozen variant
  sync : Sync o frozen variant b.current b.cursor
  frozenReads : Inputs frozen (carry (BitVec.ofNat 8 flavor.byte) b.cursor o.finish (b.cursor-b.current.base+1))
  variantReads : Inputs variant (carry (BitVec.ofNat 8 flavor.byte) b.cursor o.finish (b.cursor-b.current.base+1))
  frozenTodo : frozen.todo = .stmt codeF :: commitRest false o b
  variantTodo : variant.todo = .stmt codeV :: commitRest true o b

theorem choose (q : Point o b r flavor (.ite prepF testF yesF noF) (.ite prepV testV yesV noV))
    (certF : ∃ out, Symbolic.exec LaserFragment.fn_934.locals routeKeep noLengths [("c@1484",u8 flavor.byte)] prepF =
      .ok (out,none) ∧ Symbolic.eval out noLengths testF = .ok (.bool flag))
    (certV : ∃ out, Symbolic.exec shapeScan.locals routeKeep noLengths [("c@1484",u8 flavor.byte)] prepV =
      .ok (out,none) ∧ Symbolic.eval out noLengths testV = .ok (.bool flag)) :
    Nonempty (Point o b r flavor (if flag then yesF else noF) (if flag then yesV else noV)) := by
  have inputF : Inputs q.frozen [("c@1484",u8 flavor.byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact q.frozenReads _ (by simp [carry,u8])
  have inputV : Inputs q.variant [("c@1484",u8 flavor.byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact q.variantReads _ (by simp [carry,u8])
  obtain ⟨outF,execF,checkF⟩ := certF
  obtain ⟨outV,execV,checkV⟩ := certV
  obtain ⟨f,v,path,sync,_,_,todoF,todoV,keepF,keepV⟩ := select_pair q.sync
    (fun _ h => List.mem_append_left _ h) (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    q.frozenTodo q.variantTodo execF execV checkF checkV
  exact ⟨⟨f,v,q.path.trans path,sync,carry_preserved q.frozenReads keepF,carry_preserved q.variantReads keepV,todoF,todoV⟩⟩

theorem quoted_entry (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (flavor : Flavor)
    (white : spaceByte (byteAt o.af b.frozen.state.mem b.cursor) = false)
    (byteEq : byteAt o.af b.frozen.state.mem b.cursor = flavor.byte) :
    Nonempty (Point o b r flavor (arm false flavor) (arm true flavor)) := by
  let byte := BitVec.ofNat 8 flavor.byte
  have same : b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) = byte := by
    apply BitVec.eq_of_toNat_eq
    change byteAt o.af b.frozen.state.mem b.cursor = byte.toNat
    rw [byteEq]
    cases flavor <;> rfl
  have slash : b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) ≠ 47 := by
    rw [same]; cases flavor <;> decide
  have dash : b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) ≠ 45 := by
    rw [same]; cases flavor <;> decide
  obtain ⟨entry⟩ := nonslash_entry o b r white slash
  obtain ⟨p,value⟩ := nondash_routing o b r entry dash
  have flag : ScanSplit.IdentPunct.identifierFlag byte p.vendor b.cursor = false := by
    rw [value]
    cases flavor <;> simp [byte,Flavor.byte,ScanSplit.IdentPunct.identifierFlag,letterByte]
  have start : Point o b r flavor (nonIdentifier false) (nonIdentifier true) :=
    ⟨p.frozen,p.variant,p.path,p.sync,by simpa only [same] using p.frozenReads,
      by simpa only [same] using p.variantReads,
      by simpa only [same,flag,Bool.false_eq_true,ite_false] using p.frozenTodo,
      by simpa only [same,flag,Bool.false_eq_true,ite_false] using p.variantTodo⟩
  have digit : digitByte byte.toNat = false := by cases flavor <;> rfl
  rw [digit_shape false,digit_shape true] at start
  obtain ⟨q⟩ := choose start
    (digit_false_certificate false byte digit) (digit_false_certificate true byte digit)
  change Point o b r flavor (afterDigit false) (afterDigit true) at q
  cases flavor with
  | stringLiteral =>
    rw [quote_shape false,quote_shape true] at q
    exact choose q (quote_true_certificate false) (quote_true_certificate true)
  | template =>
    rw [quote_shape false,quote_shape true] at q
    obtain ⟨t⟩ := choose q
      (quote_false_certificate false 96 (by decide)) (quote_false_certificate true 96 (by decide))
    change Point o b r .template (afterQuote false) (afterQuote true) at t
    rw [template_shape false,template_shape true] at t
    exact choose t
      (template_true_certificate false) (template_true_certificate true)
  | color =>
    rw [quote_shape false,quote_shape true] at q
    obtain ⟨t⟩ := choose q
      (quote_false_certificate false 35 (by decide)) (quote_false_certificate true 35 (by decide))
    change Point o b r .color (afterQuote false) (afterQuote true) at t
    rw [template_shape false,template_shape true] at t
    obtain ⟨c⟩ := choose t
      (template_false_certificate false 35 (by decide)) (template_false_certificate true 35 (by decide))
    change Point o b r .color (afterTemplate false) (afterTemplate true) at c
    rw [color_shape false,color_shape true] at c
    exact choose c (color_true_certificate false) (color_true_certificate true)

#print axioms quoted_entry
end S4Shape.V2.ScanJoint.Quoted
