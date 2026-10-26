import S4Shape.V2.Prep.ScanEmitCheckpoint
import S4Shape.V2.Prep.EpochAdmission

-- @ref LLP 0002.003#118-s4-the-route — reduce the scan emit resource row to provenance of S3's existing pre-commit Candidate, without any target preparation or callee precondition hypothesis.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {a : EntryInput} {entry c origin point : Config} {initial current : LexState}
  {start finish available cursor next kind depth : Nat}

 theorem scan_emit_source_from_candidate
    (entryReady : ScanReady a entry initial start finish available)
    (entryInputs : Inputs entry (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]))
    (candidate : Candidate a origin point initial current start finish cursor next available kind depth)
    (todo : point.todo = commitTasks (marker finish cursor (.stmt (.ret [.lit (u32 0)]) :: entry.todo)))
    (prefix_ : NoAllocationSourcePrefix point c)
    (pending : c.todo = .stmt (.call dst "emit" args site) :: rest) :
    EmitSiteFacts .scan a entry c (scanWritesFor a entry) := by
  obtain ⟨p,path,frame,allocation,facts⟩ := scan_emit_checkpoint entry entryReady entryInputs candidate todo
  exact emit_admission_on_source_epoch ⟨p,path.count,path.steps,frame,allocation,facts⟩ prefix_ pending

/-- Only an actual source pre-commit state, its S3 Candidate and an unchanged
allocator prefix remain to be located. The original entry contract is retained;
there is no target, prepared EntryPair, emit contract or completed run premise. -/
def ScanEmitOrigins : Prop :=
  ∀ (a : EntryInput) (entry c : Config) count, ScanPre a entry →
    Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c →
    c.frame = entry.frame → c.callers = entry.callers →
    ∀ dst args site rest, c.todo = .stmt (.call dst "emit" args site) :: rest →
      ∃ (initial current : LexState) (start finish available cursor next kind depth : Nat) (origin point : Config) (prefixCount : Nat),
        ScanReady a entry initial start finish available ∧
        Inputs entry (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]) ∧
        Steps lexerS3 prefixCount {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} point ∧
        point.frame = entry.frame ∧
        Candidate a origin point initial current start finish cursor next available kind depth ∧
        point.todo = commitTasks (marker finish cursor (.stmt (.ret [.lit (u32 0)]) :: entry.todo)) ∧
        NoAllocationSourcePrefix point c

 theorem scan_emit_source_row (origins : ScanEmitOrigins) :
    SourceSiteRow LaserFragment.fn_934 ScanPre "emit"
      (fun a entry c => EmitSiteFacts .scan a entry c (scanWritesFor a entry)) := by
  intro a entry c count pre reached same callers dst args site rest pending
  obtain ⟨initial,current,start,finish,available,cursor,next,kind,depth,origin,point,prefixCount,
    ready,inputs,prefix_,frame,candidate,todo,epoch⟩ := origins a entry c count pre reached same callers dst args site rest pending
  exact scan_emit_source_from_candidate ready inputs candidate todo epoch pending

#print axioms scan_emit_source_from_candidate
#print axioms scan_emit_source_row
end S4Shape.Callee
