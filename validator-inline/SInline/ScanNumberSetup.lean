import SInline.ScanDecimalCallPoint
import S4Shape.V2.ScanJoint.SitesFrozenCalls
import S4Shape.V2.ScanJoint.SitesTargetCalls

-- @ref LLP 0002.003#118-s4-the-route — prepare the unchanged number helper from both real scanner frames, including initialized input, threshold pool and NumberSlice admission.
namespace SInline.ScanNumberSetup
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
open S4Shape.V2
open ScanJoint
open ScanJoint.Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem frozen_setup (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanDecimalEntry.Point o entry b) (np : ScanDecimalPoint.Point o entry b q)
    (cp : ScanDecimalCallPoint.Point np) :
    ∃ base, NumberPre o.af base ∧ Nonempty (CallSetup lexerS3 LaserFragment.fn_938 cp.frozen base) ∧
      Inputs base [("begin@4894",u64 b.logical.cursor),("end@4907",u64 np.next)] := by
  let site := Scan.numberSite
  let parent := {cp.frozen with todo := Decimal.callRest false o b.logical}
  let base := {numberCallee o.af parent site.destination b.logical.cursor np.next with todo := []}
  have live := cp.frozenLive
  have rank : 1 < callRank cp.frozen.frame.function := by rw [live.function]; decide
  have ranks : ∀ saved ∈ cp.frozen.callers, 1 < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by decide) (live.callers saved member)
  obtain ⟨bd,binding,type⟩ := Hoare.binding_of_decl live.shape
    (show LaserFragment.fn_934.locals.find? (·.name == site.destination) = some ⟨site.destination,.bool,site.destination⟩ from rfl)
  let setup : CallSetup lexerS3 LaserFragment.fn_938 cp.frozen base :=
    ⟨[site.destination],"number_overflows",[.buffer "b",.value (.local site.firstArgument),.value (.local site.lastArgument)],
      site.site,Decimal.callRest false o b.logical,cp.frozenTodo,rfl,
      number_call_prepared o.af parent site.destination site.firstArgument site.lastArgument b.logical.cursor np.next
        binding (congrArg Local.ty type) (cp.frozenArgs ("$callArgument204",u64 b.logical.cursor) (by simp)) (cp.frozenArgs ("$callArgument205",u64 np.next) (by simp)) cp.invariant.1
        (fun b member => (live.bounds b member).1) rank ranks⟩
  have ready : FrameReady LaserFragment.fn_938 base := number_ready o.af parent site.destination b.logical.cursor np.next live.fresh rank ranks
  have pre : NumberPre o.af base :=
    ⟨b.logical.cursor,np.next,⟨rfl,ready⟩,number_source (dst := site.destination) cp.invariant.1,
      number_pool (dst := site.destination) cp.invariant.1 cp.invariant.2.2.1,cp.number,number_inputs o.af parent site.destination b.logical.cursor np.next⟩
  exact ⟨base,pre,⟨setup⟩,number_inputs o.af parent site.destination b.logical.cursor np.next⟩

 theorem actual_setup (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanDecimalEntry.Point o entry b) (np : ScanDecimalPoint.Point o entry b q)
    (cp : ScanDecimalCallPoint.Point np) :
    ∃ base, FrameReady LaserFragment.fn_938 base ∧ Nonempty (CallSetup inlineProgram LaserFragment.fn_938 cp.actual base) ∧
      Inputs base [("begin@4894",u64 b.logical.cursor),("end@4907",u64 np.next)] ∧
      base.frame.buffer "b" = .ok ⟨"b","b",.source,o.av.source,o.av.n+64,"u8",false⟩ := by
  let site := Scan.numberSite
  let parent := {cp.actual with todo := ScanDecimalCallPoint.targetRest o entry b}
  let base := {numberCallee o.av parent site.destination b.logical.cursor np.next with todo := []}
  have live := cp.actualLive
  have rank : 1 < callRank cp.actual.frame.function := by rw [live.function]; decide
  have ranks : ∀ saved ∈ cp.actual.callers, 1 < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans (by decide) (live.callers saved member)
  obtain ⟨bd,binding,type⟩ := Hoare.binding_of_decl live.shape
    (show inlineScan.locals.find? (·.name == site.destination) = some ⟨site.destination,.bool,site.destination⟩ from rfl)
  have buffer : cp.actual.frame.buffer "b" = .ok ⟨"b","b",.source,o.av.source,o.av.n+64,"u8",false⟩ := by
    rw [cp.actualEffect.1]
    exact q.sync.variant_source
  have names : distinct (cp.actual.frame.buffers.map (·.name)) = true := by
    rw [cp.actualEffect.1]
    change distinct ((PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state q.actual).frame.buffers.map (·.name)) = true
    rw [q.sync.variantFrame]
    exact o.entries.variantBufferDistinct
  let setup : CallSetup inlineProgram LaserFragment.fn_938 cp.actual base :=
    ⟨[site.destination],"number_overflows",[.buffer "b",.value (.local "begin@1610"),.value (.local "i@1393")],
      site.site,ScanDecimalCallPoint.targetRest o entry b,cp.actualTodo,rfl,
      number_prepare_from_buffer inlineProgram (by rfl) o.av parent site.destination "begin@1610" "i@1393" b.logical.cursor np.next
        binding (congrArg Local.ty type) (cp.actualArgs ("begin@1610",u64 b.logical.cursor) (by simp))
        (cp.actualArgs ("i@1393",u64 np.next) (by simp)) buffer names
        (fun b member => (live.bounds b member).1) rank ranks⟩
  exact ⟨base,number_ready o.av parent site.destination b.logical.cursor np.next live.fresh rank ranks,⟨setup⟩,
    number_inputs o.av parent site.destination b.logical.cursor np.next,rfl⟩

#print axioms frozen_setup
#print axioms actual_setup
end SInline.ScanNumberSetup
