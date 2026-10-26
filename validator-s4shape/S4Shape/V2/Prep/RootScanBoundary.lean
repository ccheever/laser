import S4Shape.V2.Prep.SourceSyntax
import S4Shape.V2.Prep.ResourceRows
import Validator.Showcase.LexerCore.RootIndentScan.ScanTail
import Validator.Showcase.LexerCore.RootIndentScan.Descriptors

-- @ref LLP 0002.003#118-s4-the-route — extract the original scan admission directly from S3's post-indentation ScanBoundary.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384

def RootScanBoundaries : Prop :=
  SourceSiteRow LaserFragment.fn_935 RootPre "scan_line"
    (fun a _ c => ∃ l s count savedDepth, ScanBoundary a c l s count savedDepth)

 theorem scan_site_facts_of_boundary
    (pre : RootPre a entry)
    (reached : Steps lexerS3 countSteps {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (boundary : ScanBoundary a c l s count savedDepth)
    (pending : c.todo = .stmt (.call dst "scan_line" args site) :: rest) : ScanSiteFacts a entry c := by
  have readyEntry := root_pre_ready pre
  have shape := (source_flow_call_syntax readyEntry (root_oldActivation readyEntry) root_returns_certificate
    root_call_shape_certificate root_scoped_certificate reached same pending).1
  have canonical : c.todo = .stmt (scanStatement site) :: rest := by
    unfold rootCallShape at shape
    split at shape <;> simp_all [scanStatement,LexState.names]
  obtain ⟨accepted,tail,nonempty,restEq⟩ := root_source_policy pre reached same _ _ _ _ _ pending
  have ready := scan_ready a c l s l.header.count count boundary.facts boundary.current boundary.base
    (by have := boundary.depth; have := boundary.depthBound; omega) boundary.line boundary.nref
    boundary.seen boundary.first boundary.second boundary.balance
  refine ⟨s,l.pos,l.finish,l.finish-l.pos,site,rest,tail,ready,?_,?_,?_,?_,canonical,restEq,nonempty⟩
  · exact boundary.current.2.2.2.2.1.append.1
  · exact boundary.arguments ("bad_col@6782",u32 1) (by simp)
  · exact boundary.arguments ("$callArgument265",u64 l.finish) (by simp)
  · exact boundary.arguments ("$callArgument266",u64 l.pos) (by simp)

 theorem root_scan_source_row (boundaries : RootScanBoundaries) :
    SourceSiteRow LaserFragment.fn_935 RootPre "scan_line" ScanSiteFacts := by
  intro a entry c count pre reached same callers dst args site rest pending
  obtain ⟨l,s,count',savedDepth,boundary⟩ := boundaries a entry c count pre reached same callers dst args site rest pending
  exact scan_site_facts_of_boundary pre reached same boundary pending

#print axioms scan_site_facts_of_boundary
#print axioms root_scan_source_row
end S4Shape.Callee
