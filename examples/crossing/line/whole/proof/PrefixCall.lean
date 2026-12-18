-- @ref LLP 0049.019.005#decision-experiment
-- A local theorem for the actual seven-word prefix helper at any PC.
-- Only the two uses below know their register assignments.
import ArmBlock
import Image
namespace Line.Inline
open ArmBlock Laser.Dispatch
set_option maxHeartbeats 1500000
set_option maxRecDepth 4096

structure Map where
  start : Nat
  prior : Nat
  a : Nat
  b : Nat
  c : Nat
  d : Nat

def Map.code (m : Map) : List Action :=
  let plus := fun d a b => Action.add true d a (.lsl b 0)
  [plus m.start m.start m.prior, plus m.b m.a m.b, plus m.d m.c m.d,
   plus m.a m.start m.a, plus m.b m.start m.b, plus m.c m.b m.c, plus m.d m.b m.d]

def Map.live (m : Map) := [m.start,m.prior,m.a,m.b,m.c,m.d]
def Map.part (m : Map) (s : State) := s.r m.start + s.r m.prior
def Map.total (m : Map) (s : State) :=
  m.part s + s.r m.a + s.r m.b + s.r m.c + s.r m.d

structure Post (m : Map) (s t : State) : Prop where
  start : t.r m.start = X (m.part s)
  a : t.r m.a = X (m.part s + s.r m.a)
  b : t.r m.b = X (m.part s + s.r m.a + s.r m.b)
  c : t.r m.c = X (m.part s + s.r m.a + s.r m.b + s.r m.c)
  d : t.r m.d = X (m.total s)
  kept : ∀ j, j ∉ [m.start,m.a,m.b,m.c,m.d] → t.r j = s.r j
  vector : t.v = s.v
  flags : t.f = s.f
  slot : t.result = s.result

@[simp] theorem same (s : State) (d n : Nat) : (s.set d n).r d = n := by simp [State.set]
@[simp] theorem other (s : State) (d n j : Nat) (h : j ≠ d) :
    (s.set d n).r j = s.r j := by simp [State.set,h]

theorem prefixAt (ws : ArmBlock.Words) (pc : Nat) (m : Map) (e : Env) (s : State)
    (code : matchesAt ws pc m.code = true) (fresh : m.live.Nodup) :
    ∃ t, Runs ws e pc s (pc+7) t ∧ Post m s t := by
  simp [Map.live,List.nodup_cons] at fresh
  have run : ∃ t, segment e pc s m.code = some t := by
    simp [Map.code,segment,exec]
  obtain ⟨t,h⟩ := run
  refine ⟨t,compose code h,?_⟩
  simp (disch := omega) [Map.code,segment,exec,Operand.get,clip] at h
  subst t
  constructor
  all_goals try rfl
  all_goals try (intro j other; simp at other)
  all_goals simp (disch := omega) [Map.part,Map.total,X,Nat.add_mod_mod,Nat.mod_add_mod,Nat.add_assoc]


-- The two invocations use distinct register assignments. The preceding
-- endpoint must be the first invocation's output at the second call.
def first : Map := ⟨1,8,9,10,11,12⟩
def second (prior : Nat) : Map := ⟨4,prior,13,14,15,16⟩

def Valid (p : Nat) := matchesAt words 40 first.code = true ∧
  matchesAt words 47 (second p).code = true ∧ (second p).live.Nodup
def sum (s : State) (n : Nat) :=
  s.r 4 + n + s.r 13 + s.r 14 + s.r 15 + s.r 16

theorem pair (e s p) (code : Valid p) :
    ∃ t u, Runs words e 40 s 54 u ∧ Post first s t ∧
      Post (second p) t u ∧ u.r 16 = X (sum s (t.r p)) := by
  obtain ⟨t,run,h⟩ := prefixAt words 40 first e s code.1 (by decide +kernel)
  obtain ⟨u,last,k⟩ := prefixAt words 47 (second p) e t code.2.1 code.2.2
  refine ⟨t,u,run.thenRun last,h,k,?_⟩
  have final := k.d
  simp only [second,Map.total,Map.part] at final
  rw [final,h.kept 4 (by decide), h.kept 13 (by decide),h.kept 14 (by decide),
      h.kept 15 (by decide),h.kept 16 (by decide)]
  rfl

-- Read the second source register of ADD from the image. Valid checks
-- the entire encoding sequence against the claimed logical operation.
def actual := rm (atPc words 47)
theorem linked : Valid actual := by
  unfold Valid
  decide +kernel

def ones : State :=
  ⟨fun i => if i = 1 ∨ i = 4 then 8 else if i ≥ 9 then 1 else 0,
    fun _ => ⟨0,0,0,0⟩,⟨false,false⟩,none⟩

theorem endpoint (e : Env) (s : State) (handoff : actual = first.d) :
    ∃ u, Runs words e 40 s 54 u ∧ u.r 16 = X (sum s (first.total s)) := by
  obtain ⟨t,u,r,h,_,ans⟩ := pair e s actual linked
  exact ⟨u,r,by rw [ans,handoff,h.d]; unfold sum X; omega⟩

-- Even maximal u32 inputs and a maximal u32 initial cursor fit X.
theorem exactSum (e : Env) (s : State) (handoff : actual = first.d)
    (bound : sum s (first.total s) ≤ 25 * 4294967295) :
    ∃ u, Runs words e 40 s 54 u ∧ u.r 16 = sum s (first.total s) := by
  obtain ⟨u,r,a⟩ := endpoint e s handoff
  exact ⟨u,r,a.trans (Nat.mod_eq_of_lt (by omega))⟩
#print axioms exactSum
end Line.Inline
