import SInline.ScanDecimalPoint
import SInline.ScanCandidateRead
import SInline.ScanPure
import S4Shape.V2.ScanJoint.DecimalNoExponent

-- @ref LLP 0002.003#118-s4-the-route — join the checked non-exponent numeric execution and finite kind tail to the actual inline candidate.
namespace SInline.ScanDecimalNoExponent
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2
open S4Shape.V2.ScanJoint
open S4Shape.V2.ScanJoint.Decimal
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem no_exponent (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (r : ScanLoaded.Point o entry b) (q : ScanDecimalEntry.Point o entry b) (np : ScanDecimalPoint.Point o entry b q) (accepted : np.exponent = false) :
    ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o q.frozen q.actual c.logical.frozen c.actual := by
  have effectF := effect_of_read q.sync.frozenLive np.path.frozen.frame np.path.frozen.callers
    (ScanProgress.Decimal.restrict_read np.frozenRead (by intro name member; exact List.mem_append_left _ (Scan.scan_readonly ▸ member)))
  have effectV := effect_of_read q.live np.path.variant.frame np.path.variant.callers
    (ScanProgress.Decimal.restrict_read np.actualRead (by intro name member; rw [scan_params,ScanProgress.params_eq] at member; exact List.mem_append_left _ (Scan.scan_readonly ▸ member)))
  have liveF := Split.live_after q.sync.frozenLive effectF
  have liveV := Split.live_after q.live effectV
  obtain ⟨outF,execF⟩ := no_exponent_certificate false
  obtain ⟨outV,execV⟩ := no_exponent_certificate true
  obtain ⟨f,pathF,afterF,frameF,localF,_,todoF⟩ := control_path
    (p := lexerS3) (a := o.af) liveF
    (Simple.agrees_of_inputs (by simpa only [accepted] using np.frozenExponent)) np.frozenTodo execF
  obtain ⟨v,pathV,afterV,frameV,localV,_,todoV⟩ := ScanPure.path
    (a := o.av) liveV
    (Simple.agrees_of_inputs (by simpa only [accepted] using np.actualExponent)) (by change np.actual.todo = .stmt (ScanCode.rewrite ScanProgress.Decimal.overflow) :: _; rw [ScanDecimalNumber.overflow_unchanged]; exact np.actualTodo) execV
  obtain ⟨outF,execF,kindF⟩ := kind_certificate false
  obtain ⟨outV,execV,kindV⟩ := kind_certificate true
  obtain ⟨t,kindPathF,_,kindFrameF,kindLocalF,agreeF,todoT⟩ := control_path
    (p := lexerS3) (a := o.af) afterF (Simple.agrees_of_inputs (by intro nv member; cases member)) todoF execF
  obtain ⟨u,kindPathV,_,kindFrameV,kindLocalV,agreeV,todoU⟩ := ScanPure.path
    (a := o.av) afterV (Simple.agrees_of_inputs (by intro nv member; cases member)) (by change v.todo = .stmt (ScanCode.rewrite ScanProgress.Decimal.kind) :: _; rw [ScanDecimalNumber.kind_unchanged]; exact todoV) execV
  have totalLocalF : LocalEffect np.frozen.frame tailKeep np.frozen.state t.state :=
    localF.trans (by simpa only [frameF] using kindLocalF)
  have totalLocalV : LocalEffect np.actual.frame tailKeep np.actual.state u.state :=
    localV.trans (by simpa only [frameV] using kindLocalV)
  have totalPathF := pathF.trans kindPathF
  have totalPathV := pathV.trans kindPathV
  have knownF := ScanDecimal.preserved_inputs totalPathF.frame (ReadEffect.localUpdate totalLocalF)
    np.frozenKnown ScanDecimal.token_stable_names
  have knownV := ScanDecimal.preserved_inputs totalPathV.frame (ReadEffect.localUpdate totalLocalV)
    np.actualKnown ScanDecimal.token_stable_names
  have keep (name : Name) (member : name ∈ ScanProgress.Decimal.numberKeep) : name ∈ tailKeep := by
    rcases List.mem_append.mp member with member | member
    · exact List.mem_append_left _ (List.mem_append_left _ member)
    · rcases List.mem_singleton.mp member with rfl
      simp [tailKeep]
  have readF := np.frozenRead.trans
    (ReadEffect.localUpdate (by simpa only [np.path.frozen.frame] using totalLocalF.restrict keep))
  have readV := np.actualRead.trans
    (ReadEffect.localUpdate (by simpa only [np.path.variant.frame] using totalLocalV.restrict keep))
  exact ScanCandidateRead.candidate o entry b r q.live q.effect q.sync
    (np.path.frozen.trans totalPathF) (np.path.variant.trans totalPathV) readF readV
    (fun _ h => List.mem_append_left _ h)
    (extras_of_known knownF (agreeF _ _ kindF)) (extras_of_known knownV (agreeV _ _ kindV))
    np.advance np.bound (by decide) todoT todoU

#print axioms no_exponent
end SInline.ScanDecimalNoExponent
