import SInline.ScanLoaded
import SInline.ScanControl
import S4Shape.V2.ScanJoint.IdentifierEntry

-- @ref LLP 0002.003#118-s4-the-route — execute the common nonslash token prefix using V2's literal scalar certificates.
namespace SInline.ScanFront
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

def restF (o : S4Shape.V2.ScanProgress.Origin) (b : ScanBody.Point o entry) :=
  .stmt Scan.bodyLeftTail :: .stmt Scan.bodyRightTail :: ScanSplit.marker o.finish b.logical.cursor (frozenTail o)
def restV (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) :=
  .stmt (ScanCode.rewrite leftTail) :: .stmt (ScanCode.rewrite rightTail) ::
    ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)

structure Point (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) where
  frozen : Config
  actual : Config
  sync : Sync o frozen (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state actual)
    b.logical.current b.logical.cursor
  live : LiveFrame inlineScan actual
  effect : Effect inlineScan entry actual (scanWrites o.af o.initial o.start o.finish) scanMutable
  frozenReads : Inputs frozen (frontReads false
    (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) b.logical.cursor b.logical.current.base)
  actualReads : Inputs actual (frontReads true
    (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) b.logical.cursor b.logical.current.base)
  frozenTodo : frozen.todo = restF o b
  actualTodo : actual.todo = restV o entry b

theorem nonslash (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (white : spaceByte (byteAt o.af b.logical.frozen.state.mem b.logical.cursor) = false)
    (slash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) ≠ 47) :
    ∃ p : Point o entry b,
      ScanRelation.PairedPath o r.logical.frozen r.actual p.frozen p.actual := by
  let byte := b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)
  have inputsF : Inputs r.logical.frozen (frontInput byte b.logical.cursor b.logical.current.base) := by
    intro nv member
    simp only [frontInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact r.logical.frozenByte _ (by simp [byte])
    · exact frozen_state_inputs r.logical.sync _ (by simp)
    · exact frozen_state_inputs r.logical.sync _ (by simp [LexState.values])
  have inputsV : Inputs r.actual (frontInput byte b.logical.cursor b.logical.current.base) := by
    intro nv member
    apply ScanLoaded.reads r nv.1 nv.2
    simp only [frontInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact r.logical.variantByte _ (by simp [byte])
    · exact variant_state_inputs r.logical.sync _ (by simp)
    · exact variant_state_inputs r.logical.sync _ (by simp [LexState.values])
  obtain ⟨outF,execF,readsF⟩ := front_certificate false byte b.logical.cursor b.logical.current.base white slash
  obtain ⟨outV,execV,readsV⟩ := front_certificate true byte b.logical.cursor b.logical.current.base white slash
  have sync : Sync o r.logical.frozen
      (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state r.actual)
      b.logical.current b.logical.cursor := by
    have law := r.logical.sync.with_todo r.logical.frozen.todo r.actual.todo
    rw [r.projected] at law
    exact law
  obtain ⟨t,u,path,after,live,effect,agreeF,agreeV,todoF,todoV,_,_⟩ := ScanControl.pair o entry
    r.logical.frozen r.actual originFrame entryLive r.live sync r.effect
    (by intro name member; exact List.mem_append_left _ member)
    (Simple.agrees_of_inputs inputsF) (Simple.agrees_of_inputs inputsV)
    r.logical.frozenTodo r.actualTodo execF execV
  exact ⟨⟨t,u,after,live,effect,inputs_of_agrees agreeF readsF,
    inputs_of_agrees agreeV readsV,todoF,todoV⟩,path⟩

#print axioms nonslash
end SInline.ScanFront
