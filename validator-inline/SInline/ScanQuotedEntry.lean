import S4Shape.V2.ScanJoint.QuotedCode
import SInline.ScanNondash

-- @ref LLP 0002.003#118-s4-the-route — derive all three actual inline quoted-arm entries from proved source loads and selectors.
namespace SInline.ScanQuotedEntry
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress (Sync)
open S4Shape.V2
open S4Shape.V2.ScanJoint.Quoted
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

structure Point (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (startF startV : Config) (flavor : Flavor) (codeF codeV : Stmt) where
  frozen : Config
  actual : Config
  path : ScanRelation.PairedPath o startF startV frozen actual
  sync : Sync o frozen (PrivateProjection.config shapeScan.locals.length entry.state actual) b.logical.current b.logical.cursor
  live : LiveFrame inlineScan actual
  effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable
  frozenReads : Inputs frozen (carry (BitVec.ofNat 8 flavor.byte) b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  actualReads : Inputs actual (carry (BitVec.ofNat 8 flavor.byte) b.logical.cursor o.finish (b.logical.cursor-b.logical.current.base+1))
  frozenTodo : frozen.todo = .stmt codeF :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical
  actualTodo : actual.todo = .stmt (ScanCode.rewrite codeV) :: ScanNondash.commitRest o entry b

theorem choose
    (originFrame : o.variant = Projection.config shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (q : Point o entry b startF startV flavor (.ite prepF testF yesF noF) (.ite prepV testV yesV noV))
    (certF : ∃ out, Symbolic.exec LaserFragment.fn_934.locals routeKeep noLengths [("c@1484",u8 flavor.byte)] prepF =
      .ok (out,none) ∧ Symbolic.eval out noLengths testF = .ok (.bool flag))
    (certV : ∃ out, Symbolic.exec shapeScan.locals routeKeep noLengths [("c@1484",u8 flavor.byte)] prepV =
      .ok (out,none) ∧ Symbolic.eval out noLengths testV = .ok (.bool flag)) :
    Nonempty (Point o entry b startF startV flavor (if flag then yesF else noF) (if flag then yesV else noV)) := by
  have inputF : Inputs q.frozen [("c@1484",u8 flavor.byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact q.frozenReads _ (by simp [carry,u8])
  have inputV : Inputs q.actual [("c@1484",u8 flavor.byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact q.actualReads _ (by simp [carry,u8])
  obtain ⟨outF,execF,checkF⟩ := certF
  obtain ⟨outV,execV,checkV⟩ := certV
  obtain ⟨f,v,path,sync,live,effect,_,_,todoF,todoV,keepF,keepV⟩ := ScanSelect.pair o entry q.frozen q.actual
    originFrame entryLive q.live q.sync q.effect
    (fun _ h => List.mem_append_left _ h) (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    q.frozenTodo q.actualTodo
    (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV) checkF checkV
  exact ⟨⟨f,v,q.path.trans path,sync,live,effect,carry_preserved q.frozenReads keepF,carry_preserved q.actualReads keepV,todoF,todoV⟩⟩

theorem quoted_entry (o : ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b) (flavor : Flavor)
    (white : spaceByte (byteAt o.af b.logical.frozen.state.mem b.logical.cursor) = false)
    (byteEq : byteAt o.af b.logical.frozen.state.mem b.logical.cursor = flavor.byte) :
    Nonempty (Point o entry b r.logical.frozen r.actual flavor (arm false flavor) (arm true flavor)) := by
  let byte := BitVec.ofNat 8 flavor.byte
  have same : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) = byte := by
    apply BitVec.eq_of_toNat_eq
    change byteAt o.af b.logical.frozen.state.mem b.logical.cursor = byte.toNat
    rw [byteEq]
    cases flavor <;> rfl
  have slash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) ≠ 47 := by
    rw [same]; cases flavor <;> decide
  have dash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) ≠ 45 := by
    rw [same]; cases flavor <;> decide
  obtain ⟨initial,prefix_⟩ := ScanEntry.nonslash o entry originFrame entryLive b r white slash
  obtain ⟨p,routed⟩ := ScanNondash.route o entry originFrame entryLive b initial dash
  have flag : ScanSplit.IdentPunct.identifierFlag byte b.logical.cursor b.logical.cursor = false := by
    cases flavor <;> simp [byte,Flavor.byte,ScanSplit.IdentPunct.identifierFlag,letterByte]
  have start : Point o entry b r.logical.frozen r.actual flavor (nonIdentifier false) (nonIdentifier true) :=
    ⟨p.frozen,p.actual,prefix_.trans routed,p.sync,p.live,p.effect,by simpa only [same] using p.frozenReads,
      by simpa only [same] using p.actualReads,
      by simpa only [same,flag,Bool.false_eq_true,ite_false] using p.frozenTodo,
      by simpa only [same,flag,Bool.false_eq_true,ite_false] using p.actualTodo⟩
  have digit : digitByte byte.toNat = false := by cases flavor <;> rfl
  rw [digit_shape false,digit_shape true] at start
  obtain ⟨q⟩ := choose originFrame entryLive start
    (digit_false_certificate false byte digit) (digit_false_certificate true byte digit)
  change Point o entry b r.logical.frozen r.actual flavor (afterDigit false) (afterDigit true) at q
  cases flavor with
  | stringLiteral =>
    rw [quote_shape false,quote_shape true] at q
    exact choose originFrame entryLive q (quote_true_certificate false) (quote_true_certificate true)
  | template =>
    rw [quote_shape false,quote_shape true] at q
    obtain ⟨t⟩ := choose originFrame entryLive q
      (quote_false_certificate false 96 (by decide)) (quote_false_certificate true 96 (by decide))
    change Point o entry b r.logical.frozen r.actual .template (afterQuote false) (afterQuote true) at t
    rw [template_shape false,template_shape true] at t
    exact choose originFrame entryLive t
      (template_true_certificate false) (template_true_certificate true)
  | color =>
    rw [quote_shape false,quote_shape true] at q
    obtain ⟨t⟩ := choose originFrame entryLive q
      (quote_false_certificate false 35 (by decide)) (quote_false_certificate true 35 (by decide))
    change Point o entry b r.logical.frozen r.actual .color (afterQuote false) (afterQuote true) at t
    rw [template_shape false,template_shape true] at t
    obtain ⟨c⟩ := choose originFrame entryLive t
      (template_false_certificate false 35 (by decide)) (template_false_certificate true 35 (by decide))
    change Point o entry b r.logical.frozen r.actual .color (afterTemplate false) (afterTemplate true) at c
    rw [color_shape false,color_shape true] at c
    exact choose originFrame entryLive c (color_true_certificate false) (color_true_certificate true)

#print axioms quoted_entry
end SInline.ScanQuotedEntry
