import SInline.ScanColorInvalid
import S4Shape.V2.ScanJoint.ColorAcceptTotal

-- @ref LLP 0002.003#118-s4-the-route — exhaust the finite color-count cases using the unchanged acceptance certificates and shared source bytes.
namespace SInline.ScanColorSelect
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2 ScanJoint ScanJoint.Quoted ScanJoint.Quoted.Color
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
 theorem run (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanQuotedEntry.Point o entry b startF startV .color (arm false .color) (arm true .color)) (cp : ScanColorPoint.Point q) :
    ∃ selected, Nonempty (ScanColorAccept.Point cp selected) := by
  by_cases valid : ValidCount cp.count
  · have limit := q.sync.finish_bound
    have upper := cp.upper
    have nbound : o.af.n ≤ 16777214 := q.sync.frozenInv.1.1.1.1
    have equalN := o.same.2.2.2.2.1
    have memF : cp.frozen.state.mem = q.frozen.state.mem := funext (fun a => (cp.frozenEffect.2.2.2.2.1 a (by simp)).1)
    have memV : cp.actual.state.mem = q.actual.state.mem := funext (fun a => (cp.actualEffect.2.2.2.2.1 a (by simp)).1)
    have bytes : byteAt o.af cp.frozen.state.mem cp.next = byteAt o.av cp.actual.state.mem cp.next := by
      rw [memF,memV]
      exact q.sync.byte_eq cp.next (by omega)
    obtain ⟨selected,outF,outV,runF,runV,testF,testV⟩ := accept_certificates o.af o.av
      cp.frozen.state.mem cp.actual.state.mem b.logical.cursor cp.next o.finish cp.count
      (by omega) (by omega) (by omega) bytes valid
    exact ⟨selected,ScanColorAccept.run o entry b q cp runF runV testF testV⟩
  · exact ⟨true,ScanColorInvalid.run o entry b q cp valid⟩
#print axioms run
end SInline.ScanColorSelect
