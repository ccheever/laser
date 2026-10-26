import S4Shape.V2.ScanJoint.DecimalTailCode
import S4Shape.V2.ScanJoint.ReadCandidate

-- @ref LLP 0002.003#118-s4-the-route — discharge the complete non-exponent decimal tail through the shared emit and loop back edge.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint Header)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem extras_of_known (known : Inputs f (ScanDecimal.tokenEnv begin next finish base))
    (kind : f.frame.read f.state "kind@1773" = .ok (u32 code)) :
    Inputs f (ScanSplit.Commit.extras next begin finish code (begin-base+1)) := by
  intro nv member
  simp only [ScanSplit.Commit.extras,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl
  all_goals first
    | exact kind
    | exact known _ (by simp [ScanDecimal.tokenEnv,ScanDecimal.numberEnv])

def TailResult (o : ScanProgress.Origin) (b : BodyPoint o) (f v : Config) : Prop :=
  (∃ t u, PairedPath o f v t u ∧ Finished o t u) ∨
    ∃ h : Header o, PairedPath o f v h.frozen h.variant ∧ b.cursor < h.cursor

theorem no_exponent (emit : EmitRefines) (emits : EmitCalls)
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : EntryPoint o b r) (np : NumberPoint o b r entry) (accepted : np.exponent = false) :
    TailResult o b np.frozen np.variant := by
  have liveF := Split.live_after entry.sync.frozenLive np.replay.frozenEffect
  have liveV := Split.live_after entry.sync.variantLive np.replay.variantEffect
  obtain ⟨outF,execF⟩ := no_exponent_certificate false
  obtain ⟨outV,execV⟩ := no_exponent_certificate true
  obtain ⟨f,pathF,afterF,frameF,localF,_,todoF⟩ := control_path
    (p := lexerS3) (a := o.af) liveF
    (Simple.agrees_of_inputs (by simpa only [accepted] using np.frozenExponent)) np.replay.frozenTodo execF
  obtain ⟨v,pathV,afterV,frameV,localV,_,todoV⟩ := control_path
    (p := shapeProgram) (a := o.av) liveV
    (Simple.agrees_of_inputs (by simpa only [accepted] using np.variantExponent)) np.replay.variantTodo execV
  obtain ⟨outF,execF,kindF⟩ := kind_certificate false
  obtain ⟨outV,execV,kindV⟩ := kind_certificate true
  obtain ⟨t,kindPathF,_,kindFrameF,kindLocalF,agreeF,todoT⟩ := control_path
    (p := lexerS3) (a := o.af) afterF (Simple.agrees_of_inputs (by intro nv member; cases member)) todoF execF
  obtain ⟨u,kindPathV,_,kindFrameV,kindLocalV,agreeV,todoU⟩ := control_path
    (p := shapeProgram) (a := o.av) afterV (Simple.agrees_of_inputs (by intro nv member; cases member)) todoV execV
  have totalLocalF : LocalEffect np.frozen.frame tailKeep np.frozen.state t.state :=
    localF.trans (by simpa only [frameF] using kindLocalF)
  have totalLocalV : LocalEffect np.variant.frame tailKeep np.variant.state u.state :=
    localV.trans (by simpa only [frameV] using kindLocalV)
  have totalPathF := pathF.trans kindPathF
  have totalPathV := pathV.trans kindPathV
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ tailKeep := by
    apply List.mem_append_left
    apply List.mem_append_left
    rwa [Scan.scan_readonly] at member
  have effectF := effect_of_local liveF totalPathF.frame totalPathF.callers (totalLocalF.restrict names)
  have effectV := effect_of_local liveV totalPathV.frame totalPathV.callers
    (totalLocalV.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have tail := paired_read totalPathF totalPathV effectF effectV
  have knownF := ScanDecimal.preserved_inputs totalPathF.frame (ReadEffect.localUpdate totalLocalF)
    np.frozenKnown ScanDecimal.token_stable_names
  have knownV := ScanDecimal.preserved_inputs totalPathV.frame (ReadEffect.localUpdate totalLocalV)
    np.variantKnown ScanDecimal.token_stable_names
  have keep (name : Name) (member : name ∈ ScanProgress.Decimal.numberKeep) : name ∈ tailKeep := by
    rcases List.mem_append.mp member with member | member
    · exact List.mem_append_left _ (List.mem_append_left _ member)
    · rcases List.mem_singleton.mp member with rfl
      simp [tailKeep]
  have readF := np.frozenRead.trans
    (ReadEffect.localUpdate (by simpa only [np.replay.frozenEffect.1] using totalLocalF.restrict keep))
  have readV := np.variantRead.trans
    (ReadEffect.localUpdate (by simpa only [np.replay.variantEffect.1] using totalLocalV.restrict keep))
  obtain ⟨candidate,_,atF,atV⟩ := candidate_of_read o b r
    (entry.sync.with_todo (.stmt ScanDecimal.arm :: entry.frozen.todo)
      (.stmt ScanProgress.Decimal.arm :: entry.variant.todo))
    (np.path.frozen.trans totalPathF) (np.path.variant.trans totalPathV) readF readV
    (fun _ h => List.mem_append_left _ h)
    (extras_of_known knownF (agreeF _ _ kindF)) (extras_of_known knownV (agreeV _ _ kindV))
    np.advance np.bound (by decide)
    (todoT.trans entry.frozenTodo) (todoU.trans entry.variantTodo)
  obtain ⟨h,committed,larger⟩ := commit_pair emit emits o b r candidate
  rw [atF,atV] at committed
  exact Or.inr ⟨h,tail.trans committed,larger⟩

#print axioms no_exponent
end S4Shape.V2.ScanJoint.Decimal
