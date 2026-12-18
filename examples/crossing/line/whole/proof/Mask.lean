-- @ref LLP 0049.019.005#prove-the-mask
import Frame
import Image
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

def build : List Action :=
  [.mov 1 256, .keepWord 1 true 0x0302, .mov 4 18446744073709551615,
   .dup 31 1, .insertDouble 31 4 false]

theorem pattern (e : Env) (s : State) :
    ∃ t, Runs words e 12 s 17 t ∧ t.v 31 = expected := by
  have code : matchesAt words 12 build = true := by decide +kernel
  have step : ∃ t, segment e 12 s build = some t ∧ t.v 31 = expected :=
    ⟨_,rfl,by simp [State.vec,State.set,State.low,W,expected]⟩
  obtain ⟨t,run,value⟩ := step
  exact ⟨t,compose code run,value⟩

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

-- Keep only register state. The intervening loads may observe arbitrary
-- memory at each step. Pair stores advance the PC without writing any
-- register. This projection cannot establish access safety or termination.
def protects : Frame := ⟨fun _ => true, fun j => j != 31, true⟩
def inside (pc : Nat) := pc ∈ List.range' 17 70

theorem closed : (List.range' 17 70).all
    (fun pc => protects.allow (fetch words pc)) = true := by decide +kernel
example : fetch words 86 = some (.branch .hs 24) := by decide +kernel

inductive Walk : Nat → State → Nat → State → Prop where
  | same : Walk pc s pc s
  | step : inside pc → fetch words pc = some op →
      next e pc s op = some (k,t) → Walk k t last u → Walk pc s last u
  | store : inside pc → (fetch words pc = some (.pairStore d b a off) ∨
      fetch words pc = some (.pairStoreW d b a off)) →
      Walk (pc+1) s last u → Walk pc s last u

theorem preserved (h : Walk pc s last t) : t.v 31 = s.v 31 := by
  induction h with
  | same => rfl
  | step mem f n _ ih =>
    have ok := List.all_eq_true.mp closed _ mem
    rw [f] at ok
    exact ih.trans ((Frame.permittedStep ok n).2.1 31 rfl)
  | store _ _ _ ih => exact ih

-- Any visit to the four lookups from the initialization, including
-- after arbitrarily many trips around the backedge at word 86.
theorem reuse (e : Env) (s : State) :
    ∃ t, Runs words e 12 s 17 t ∧
      ∀ v, Walk 17 t 60 v → ∃ u, Runs words e 60 v 64 u ∧ Scattered v u := by
  obtain ⟨t,run,h⟩ := pattern e s
  exact ⟨t,run,fun v walk => scatter e v ((preserved walk).trans h)⟩
#print axioms pattern
#print axioms scatter
#print axioms reuse
end Line.Mask
