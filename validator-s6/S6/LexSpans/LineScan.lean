import S6.LexSpans.ScanTail
import S6.LexSpans.LineSource

/-!
[inferred] Package the real scan tail's complete source locals for the next
root stage. The code and bad column are the actual copied-out u32 values.
-- @ref LLP 0002.003.001#8-the-s6-pilot — shared post-scan source boundary.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open Hoare.CoreRules RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false

theorem scan_line_source_joint (normal : Joint.Normal scanLineFn scanLine ScanLineEntry)
    (boundary : ScanBoundary a c l state count depth)
    (source : LineSource a c scope l state count depth 0 1)
    (todo : c.todo = recoveryTasks l.header.s.base a.n) :
    ∃ t after code bad final, Checked lexerS3 a (scanTail scanSite) c .normal [] t ∧
      Path a {c with todo := .stmt (scanTail scanSite)::c.todo} t ∧
      ScannedReady a t l after count depth code bad ∧ LineSource a t final l after count depth code bad ∧
      ScanLine.Prefix fullLayouts fullProgram [scanSourceAssignment] scope .normal final := by
  obtain ⟨t,after,code,bad,final,checked,path,scanned,view,body,line,savedCount,savedDepth,refusal,badCol,refusalWritable,badWritable⟩ :=
    scan_tail_joint a normal c l state count depth scanSite boundary source.view source.line source.savedCount source.savedDepthRead
      source.badCol source.writableRefusal source.writableBad todo
  have base : after.base = state.base := scanned.2.2.2.2.1.trans boundary.base.symm
  have finalLine : LineLocals final l.pos l.finish l.next l.tab (l.pos-after.base) := by simpa only [base] using line
  exact ⟨t,after,code,bad,final,checked,path,scanned,
    ⟨view,finalLine,savedCount,savedDepth,refusal,badCol,refusalWritable,badWritable⟩,body⟩

#print axioms scan_line_source_joint
end S6.LexSpans
