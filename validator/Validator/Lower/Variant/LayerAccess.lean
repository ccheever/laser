import Validator.Lower.Footprints

/-!
[inferred] A literal region extends read authority; write authority stays the
output record. Instruction fetch remains governed by Fetches, independently.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — explicit literal data accesses.
-/
namespace Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 1000000

def AllowedWith (a : Showcase.Spec.Args) (pool : Region) (e : Access) : Prop :=
  ∀ k, k < e.bytes →
    if e.load then (sourceRegion a).Contains (e.addr+BitVec.ofNat 64 k) ∨
      pool.Contains (e.addr+BitVec.ofNat 64 k)
    else (outputRegion a).Contains (e.addr+BitVec.ofNat 64 k)

def SafePathWith (a : Showcase.Spec.Args) (pool : Region) : List Arm64.Instr → Arm64.State → Prop
  | [],_ => True
  | i::xs,s => (∀ e ∈ accesses i s, AllowedWith a pool e) ∧ SafePathWith a pool xs (Arm64.exec i s)

@[simp] theorem safeWith_append (a : Showcase.Spec.Args) (pool : Region)
    (xs ys : List Arm64.Instr) (s : Arm64.State) :
    SafePathWith a pool (xs++ys) s ↔ SafePathWith a pool xs s ∧ SafePathWith a pool ys (execList xs s) := by
  induction xs generalizing s with
  | nil => simp [SafePathWith]
  | cons i xs ih => simp [SafePathWith,ih,and_assoc]

theorem safe_lift (a : Showcase.Spec.Args) (pool : Region) (xs : List Arm64.Instr) (s : Arm64.State)
    (h : SafePath a xs s) : SafePathWith a pool xs s := by
  induction xs generalizing s with
  | nil => trivial
  | cons i xs ih =>
    refine ⟨?_,ih _ h.2⟩
    intro e he k hk
    have hh := h.1 e he k hk
    cases hd : e.load <;> simp_all [Allowed,AllowedWith]

theorem trace_safeWith (a : Showcase.Spec.Args) (pool : Region)
    (p : Showcase.Stmt) (hp : loopFree p = true) (s : Arm64.State)
    (h : Footprints a p (view s)) : SafePathWith a pool (trace p s) s :=
  safe_lift a pool _ s (trace_safe a p hp s h)

def MemorySafeRunWith (a : Showcase.Spec.Args) (pool : Region)
    (s : Arm64.State) (n : Nat) (u : Arm64.State) : Prop :=
  ∃ events, runTrace n s = some (u,events) ∧ ∀ e ∈ events, AllowedWith a pool e

theorem safe_runTraceWith (a : Showcase.Spec.Args) (pool : Region)
    (xs : List Arm64.Instr) (s : Arm64.State)
    (hf : Fetches xs s) (hs : SafePathWith a pool xs s) :
    MemorySafeRunWith a pool s xs.length (execList xs s) := by
  induction xs generalizing s with
  | nil => exact ⟨[],rfl,by simp⟩
  | cons i xs ih =>
    obtain ⟨events,he,hgood⟩ := ih (Arm64.exec i s) hf.2 hs.2
    refine ⟨accesses i s ++ events,?_,?_⟩
    · simp [runTrace,stepTrace,hf.1,he]
    · intro e hm
      rcases List.mem_append.mp hm with hleft | hright
      · exact hs.1 e hleft
      · exact hgood e hright

#print axioms safe_lift
#print axioms safe_runTraceWith
end Validator.Lower
