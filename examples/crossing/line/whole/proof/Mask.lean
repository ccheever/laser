-- @ref LLP 0049.019.005#prove-the-mask
-- @ref LLP 0049.019.005#reuse-facts-through-memory-edits
import Live
namespace Line.Mask
open ArmBlock Laser.Dispatch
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

-- Take the setup from the linked words. Independent instructions
-- may move. The semantic result, length and word coverage still bind.
def build : List Action :=
  (List.range' 12 5).filterMap fun pc => match fetch words pc with
    | some (.act a) => some a
    | _ => none

theorem pattern (e : Env) (s : State) :
    ∃ t, Runs words e 12 s 17 t ∧ t.v 31 = expected := by
  have code : matchesAt words 12 build = true := by decide +kernel
  have step : ∃ t, segment e 12 s build = some t ∧ t.v 31 = expected := by
    conv in build => cbv
    exact ⟨_,rfl,by simp [State.vec,State.set,State.low,W,expected]⟩
  obtain ⟨t,run,value⟩ := step
  have length : 12+build.length = 17 := by decide +kernel
  exact ⟨t,length ▸ compose code run,value⟩

theorem select (v : Vec) : v.lookup expected = ⟨0,0,W v.a,W v.a⟩ := by
  have reconstruct (n : Nat) :
      n%256 + 256*(n/256%256) + 65536*(n/65536%256) +
        16777216*(n/16777216%256) = W n := by unfold W; omega
  simp [Vec.lookup,Vec.byte,expected]
  all_goals exact reconstruct v.a

-- The four consumers are separate physical register assignments.
theorem useAt (e : Env) (s : State) (pc d : Nat)
    (code : fetch words pc = some (.act (.table d d 31)))
    (mask : s.v 31 = expected) (fresh : d ≠ 31) :
    ∃ t, Runs words e pc s (pc+1) t ∧ t.v 31 = expected ∧
      t.v d = ⟨0,0,W (s.v d).a,W (s.v d).a⟩ ∧
      ∀ i, i ≠ d → t.v i = s.v i := by
  refine ⟨s.vec d ((s.v d).lookup (s.v 31)), .step code rfl .same,?_,?_,?_⟩
  · simp [State.vec,Ne.symm fresh,mask]
  · simp [State.vec,mask,select]
  · intro i h
    simp [State.vec,h]

def shuffled (v : Vec) : Vec := ⟨0,0,W v.a,W v.a⟩
def Scattered (s t : State) :=
  t.v 31 = expected ∧ t.v 4 = shuffled (s.v 4) ∧ t.v 5 = shuffled (s.v 5) ∧
  t.v 6 = shuffled (s.v 6) ∧ t.v 7 = shuffled (s.v 7)

theorem scatter (e : Env) (s : State) (mask : s.v 31 = expected) :
    ∃ t, Runs words e 60 s 64 t ∧ Scattered s t := by
  obtain ⟨a,p,ha,va,ka⟩ := useAt e s 60 4 (by decide +kernel) mask (by decide)
  obtain ⟨b,q,hb,vb,kb⟩ := useAt e a 61 5 (by decide +kernel) ha (by decide)
  obtain ⟨c,r,hc,vc,kc⟩ := useAt e b 62 6 (by decide +kernel) hb (by decide)
  obtain ⟨d,u,hd,vd,kd⟩ := useAt e c 63 7 (by decide +kernel) hc (by decide)
  refine ⟨d,p.thenRun (q.thenRun (r.thenRun u)),hd,?_,?_,?_,?_⟩
  all_goals simp (disch := decide) [shuffled,va,vb,vc,vd,kd,kc,kb,ka]

-- The phase change after the loop is checked against all decoded edges.
-- No path assumption about any intervening PC or memory read.
def protects : Frame := ⟨fun _ => true, fun j => j != 31, true⟩
def region := Live.interval 17 87
theorem closed : Live.check words region protects = true := by decide +kernel
example : fetch words 86 = some (.branch .hs 24) := by decide +kernel

theorem afterEdits {e s w v} (mask : s.v 31 = expected)
    (run : Edit.Runs words e 17 s w 60 v) :
    ∃ u, Edit.Runs words (Edit.replay e w) 60 v [] 64 u ∧ Scattered v u := by
  have kept := (Live.through closed run).2 rfl rfl
  obtain ⟨u,steps,post⟩ := scatter (Edit.replay e w) v ((kept.2.1 31 rfl).trans mask)
  exact ⟨u,Edit.pureRun steps,post⟩

-- The exact edit log survives the composition. The mask can be used
-- after any number of visits through the same stores and backedge.
theorem reuse (e : Env) (s : State) :
    ∃ t, Edit.Runs words e 12 s [] 17 t ∧
      ∀ w v, Edit.Runs words e 17 t w 60 v →
        ∃ u, Edit.Runs words e 12 s w 64 u ∧ Scattered v u := by
  obtain ⟨t,run,h⟩ := pattern e s
  have start := Edit.pureRun run
  refine ⟨t,start,fun w v r => ?_⟩
  obtain ⟨u,steps,post⟩ := afterEdits h r
  have body := r.thenRun steps
  rw [List.append_nil] at body
  exact ⟨u,start.thenRun body,post⟩
#print axioms pattern
#print axioms scatter
#print axioms reuse
end Line.Mask
