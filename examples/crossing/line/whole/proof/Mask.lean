-- @ref LLP 0049.019.005#prove-the-mask
-- @ref LLP 0049.019.005#reuse-facts-through-memory-edits
-- @ref LLP 0049.019.005#first-eligible-visit
import Live
namespace Line.Mask
open ArmBlock Laser.Dispatch Laser.Portable
set_option maxHeartbeats 1500000
set_option maxRecDepth 4096

-- Check both shift bits. In particular MOVN X with shifts 32 and
-- 48 cannot use the one-bit immediate selector of MOVK W.
example : [0x92800020,0x92a00020,0x92c00020,0x92e00020].map (decode 0) =
    [0xfffffffffffffffe,0xfffffffffffeffff,0xfffffffeffffffff,0xfffeffffffffffff].map
      (fun n => some (.act (.mov 0 n))) := by decide +kernel
example : decode 0 0x72c00020 = none := by decide +kernel

-- Bytes 0xff are out of range. The other two lanes read bytes
-- 0, 1, 2 and 3 of a single little-endian 16-byte table.
def expected : Vec := ⟨4294967295,4294967295,0x03020100,0x03020100⟩

def setup := location machineLabels "Lpattern"
def header := location machineLabels "Lbig"
def useMask := location machineLabels "Lscatter"
def after := location machineLabels "Ladded"
def limit := location machineLabels "Lsmall"

-- Each supplied boundary is a hint. Demand nonempty, ordered spans,
-- the actual backedge, and coverage of every table indexed by v31.
def sites (ws : ArmBlock.Words) :=
  (List.range ws.length).filter fun pc => match fetch ws pc with
    | some (.act (.table _ _ 31)) => true
    | _ => false

def Located := setup < header ∧ header < useMask ∧ useMask < after ∧ after < limit ∧
    sites words = List.range' useMask (after-useMask) ∧ after-useMask = 4 ∧
    fetch words (limit-1) = some (.branch .hs header)

-- The phase change after the loop is checked against all decoded edges.
-- No path assumption about any intervening PC or memory read.
def protects : Frame := ⟨fun _ => true, fun j => j != 31, true⟩
def region := Live.interval header limit
theorem closed : Live.check words region protects = true := by decide +kernel
theorem layout : Located := by unfold Located; decide +kernel

-- Independent actions may move. matchesAt and the exact endpoint
-- exclude unaccounted words, including control-flow instructions.
def span (first last : Nat) : List Action :=
  (List.range' first (last-first)).filterMap fun pc => match fetch words pc with
    | some (.act a) => some a
    | _ => none

def build := span setup header
def lookups := span useMask after

theorem setupCode : matchesAt words setup build = true := by decide +kernel
theorem setupLength : setup+build.length = header := by decide +kernel

theorem pattern (e : Env) (s : State) :
    ∃ t, Runs words e setup s header t ∧ t.v 31 = expected ∧ segment e setup s build = some t := by
  have step : ∃ t, segment e setup s build = some t ∧ t.v 31 = expected := by
    conv in build => cbv
    exact ⟨_,rfl,by simp [State.vec,State.set,State.low,W,expected]⟩
  obtain ⟨t,run,value⟩ := step
  exact ⟨t,setupLength ▸ compose setupCode run,value,run⟩

theorem select (v : Vec) : v.lookup expected = ⟨0,0,W v.a,W v.a⟩ := by
  have reconstruct (n : Nat) :
      n%256 + 256*(n/256%256) + 65536*(n/65536%256) +
        16777216*(n/16777216%256) = W n := by unfold W; omega
  simp [Vec.lookup,Vec.byte,expected]
  all_goals exact reconstruct v.a

def shuffled (v : Vec) : Vec := ⟨0,0,W v.a,W v.a⟩
def Scattered (s t : State) :=
  t.v 31 = expected ∧ t.v 4 = shuffled (s.v 4) ∧ t.v 5 = shuffled (s.v 5) ∧
  t.v 6 = shuffled (s.v 6) ∧ t.v 7 = shuffled (s.v 7)

theorem code : matchesAt words useMask lookups = true := by decide +kernel
theorem length : useMask+lookups.length = after := by decide +kernel

theorem scatter (e : Env) (s : State) (mask : s.v 31 = expected) :
    ∃ t, Runs words e useMask s after t ∧ Scattered s t ∧
        segment e useMask s lookups = some t := by
  have step : ∃ t, segment e useMask s lookups = some t ∧ Scattered s t := by
    conv in lookups => cbv
    exact ⟨_,rfl,by simp [Scattered,State.vec,mask,select,shuffled]⟩
  obtain ⟨t,run,post⟩ := step
  exact ⟨t,length ▸ compose code run,post,run⟩

theorem afterEdits {e s w v} (mask : s.v 31 = expected)
    (run : Edit.Runs words e header s w useMask v) :
    ∃ u, Edit.Runs words (Edit.replay e w) useMask v [] after u ∧ Scattered v u ∧
      segment (Edit.replay e w) useMask v lookups = some u := by
  have kept := (Live.through closed run).2 (by decide +kernel) (by decide +kernel)
  obtain ⟨u,steps,post⟩ := scatter (Edit.replay e w) v ((kept.2.1 31 rfl).trans mask)
  exact ⟨u,Edit.pureRun steps,post⟩

-- The exact edit log survives the composition. The mask can be used
-- after any number of visits through the same stores and backedge.
theorem reuse (e : Env) (s : State) :
    ∃ t, Edit.Runs words e setup s [] header t ∧
      ∀ w v, Edit.Runs words e header t w useMask v →
        ∃ u, Edit.Runs words e setup s w after u ∧ Scattered v u := by
  obtain ⟨t,run,h,_⟩ := pattern e s
  have start := Edit.pureRun run
  refine ⟨t,start,fun w v r => ?_⟩
  obtain ⟨u,steps,post,_⟩ := afterEdits h r
  have body := r.thenRun steps
  rw [List.append_nil] at body
  exact ⟨u,start.thenRun body,post⟩
#print axioms pattern
#print axioms scatter
#print axioms reuse
end Line.Mask
