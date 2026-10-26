import S4Shape.V2.Prep.RootScanCheckpoint
import S4Shape.V2.Prep.EpochAdmission

-- @ref LLP 0002.003#118-s4-the-route — reduce root scan admission to provenance of S3's post-indentation LineContext; the actual resets, preparation and EntryPair are constructed.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 65536
set_option maxHeartbeats 4000000

/-- Locate the actual clean post-indentation source state and its existing S3
ledger. No target state, prepared call, ScanReady or scan execution is assumed. -/
def RootScanOrigins : Prop :=
  ∀ (a : EntryInput) (entry c : Config) count, RootPre a entry →
    Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c →
    c.frame = entry.frame → c.callers = entry.callers →
    ∀ dst args site rest, c.todo = .stmt (.call dst "scan_line" args site) :: rest →
      ∃ (point : Config) (l : Line) (s : LexState) (count savedDepth prefixCount : Nat) (suffix : List Task),
        Steps lexerS3 prefixCount {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} point ∧
        point.frame = entry.frame ∧ LineContext a point l s count savedDepth ∧
        IndentStack a point a.scratch count l.pos ∧ Balances s l.header.count count l.pos ∧
        Inputs point [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧
        point.todo = afterIndentTasks suffix ∧ NoAllocationSourcePrefix point c

 theorem root_scan_source_row_of_origins (origins : RootScanOrigins) :
    SourceSiteRow LaserFragment.fn_935 RootPre "scan_line" ScanSiteFacts := by
  intro a entry c count pre reached same callers dst args site rest pending
  obtain ⟨point,l,s,count',savedDepth,prefixCount,suffix,prefix_,frame,ctx,stack,balance,inputs,todo,epoch⟩ :=
    origins a entry c count pre reached same callers dst args site rest pending
  exact scan_admission_on_source_epoch
    (root_scan_checkpoint pre prefix_ frame ctx stack balance inputs todo) epoch pending

 theorem root_prepared_rows_of_scan_origins
    (interface : SameInterface q) (lookups : PreparedLookups q)
    (trimmed : SourceSiteRow LaserFragment.fn_935 RootPre "trimmed_end" (SizeSiteFacts .trim LaserFragment.fn_935 []))
    (declaration : SourceSiteRow LaserFragment.fn_935 RootPre "declaration" (SizeSiteFacts .declaration LaserFragment.fn_935 []))
    (scan : RootScanOrigins)
    (emit : SourceSiteRow LaserFragment.fn_935 RootPre "emit" (fun a entry c => EmitSiteFacts .root a entry c (rootWrites a))) :
    PreparedSiteRows q LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) [] Lite.RootCall Lite.rootCallees (fun _ => True) :=
  root_prepared_rows_of_resources interface lookups ⟨trimmed,declaration,root_scan_source_row_of_origins scan,emit⟩

#print axioms root_scan_source_row_of_origins
#print axioms root_prepared_rows_of_scan_origins
end S4Shape.Callee
