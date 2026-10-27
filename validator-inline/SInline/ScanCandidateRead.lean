import SInline.ScanCandidateEffect
import SInline.HomeExtension.ReadPath
import S4Shape.V2.ScanJoint.ReadCandidate

-- @ref LLP 0002.003#118-s4-the-route — join an already checked numeric or quoted read-only interior to the common inline commit.
namespace SInline.ScanCandidateRead
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2
open ScanProgress (Sync Path)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem candidate (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (live : LiveFrame inlineScan v)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (sync : Sync o f (PrivateProjection.config shapeScan.locals.length entry.state v) b.logical.current b.logical.cursor)
    (pathF : Path lexerS3 o.af f t) (pathV : Path inlineProgram o.av v u)
    (readF : CoreRules.ReadEffect readonly f.frame f.state t.state)
    (readV : CoreRules.ReadEffect readonly v.frame v.state u.state)
    (names : ∀ name ∈ Scan.scanReadonly, name ∈ readonly)
    (readsF : Inputs t (ScanSplit.Commit.extras next b.logical.cursor o.finish kind (b.logical.cursor-o.initial.base+1)))
    (readsV : Inputs u (ScanSplit.Commit.extras next b.logical.cursor o.finish kind (b.logical.cursor-o.initial.base+1)))
    (advance : b.logical.cursor < next) (bound : next ≤ o.finish) (kb : kind ≤ 41)
    (todoF : t.todo = ScanJoint.Identifier.commitRest false o b.logical)
    (todoV : u.todo = ScanNondash.commitRest o entry b) :
    ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o f v c.logical.frozen c.actual := by
   have formals (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ readonly :=
     names name (Scan.scan_readonly ▸ member)
   have effectF := effect_of_read sync.frozenLive pathF.frame pathF.callers
     (ScanProgress.Decimal.restrict_read readF formals)
   have effectV := effect_of_read live pathV.frame pathV.callers
     (ScanProgress.Decimal.restrict_read readV (by
       intro name member
       apply formals name
       rwa [scan_params,ScanProgress.params_eq] at member))
   have inv := ScanDecimal.invariant_after_read sync.frozenInv pathF.frame readF names
     (Nat.le_of_lt advance) bound (readsF ("i@1393",u64 next) (by simp [ScanSplit.Commit.extras]))
   obtain ⟨c,atF,atV⟩ := ScanCandidateEffect.candidate o entry b r live cumulative sync effectF effectV inv
     readsF readsV advance bound kb todoF todoV
   exact ⟨c,atF ▸ atV ▸ ⟨pathF,pathV,HomeExtension.read_bytes readV⟩⟩

#print axioms candidate
end SInline.ScanCandidateRead
