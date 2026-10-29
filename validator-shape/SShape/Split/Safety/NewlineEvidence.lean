import SShape.Split.Safety.NewlineLoads

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — cut actual monitored source prefixes and compose the checked target loads.
namespace SShape.Split.Safety.Newline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem evidence_of_prefix (run : Run) (source : FragmentV1Machine.State) (code suffix : List Instr)
    (split : code = oldGuard++[descriptorLoad,oldByteLoad]++suffix)
    (safe : Word.Safe code source) (monitor : Monitor.Path run.a code source) : LoadEvidence run source := by
  rw [split,Word.safe_append,Word.safe_append] at safe
  rw [split,Monitor.path_append,Monitor.path_append] at monitor
  have safeLoads := safe.1.2
  have monitoredLoads := monitor.1.2
  refine ⟨safeLoads.1,?_,monitoredLoads.1,?_⟩
  · simpa only [old_before_split,Word.execute_append,Word.execute] using safeLoads.2.1
  · simpa only [old_before_split,Word.execute_append,Word.execute] using monitoredLoads.2.1

theorem target_safe (run : Run) (source target : FragmentV1Machine.State) (code suffix : List Instr)
    (split : code = newGuard++[descriptorLoad,newByteLoad]++suffix)
    (quietSuffix : suffix.all quiet = true) (loads : LoadsAgree run source target) : Word.Safe code target := by
  rw [split,Word.safe_append,Word.safe_append]
  refine ⟨⟨quiet_safe newGuard target guard_pure.2,?_⟩,quiet_safe _ _ quietSuffix⟩
  refine ⟨loads.descriptorSafe,?_,trivial⟩
  simpa only [new_before_split,Word.execute_append,Word.execute] using loads.byteSafe

end SShape.Split.Safety.Newline
