import ZContract

/-!
[inferred] (orchestrator) S3 changes only the unused private-frame extent.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — frozen IR, explicit private frames.
-/
namespace Validator.Showcase.FragmentV1

/-- The sole adaptation of the frozen constructor tree. -/
def withFrameBytes (p : Program) (bytes : Nat) : Program :=
  { p with entry := { p.entry with frameBytes := bytes } }

def lexerS3 : Program := withFrameBytes LaserFragment.program 25904

@[simp] theorem checkStmt_withFrameBytes (p : Program) (bytes : Nat)
    (f : Frame) (depth : Nat) (stmt : Stmt) :
    checkStmt (withFrameBytes p bytes) f depth stmt = checkStmt p f depth stmt := by
  induction stmt generalizing depth <;> simp only [checkStmt, *] <;> rfl

@[simp] theorem checkDAG_withFrameBytes (p : Program) (bytes fuel : Nat)
    (path : List Name) (name : Name) :
    checkDAG (withFrameBytes p bytes) fuel path name = checkDAG p fuel path name := by
  induction fuel generalizing path name with
  | zero => rfl
  | succ fuel ih => simp only [checkDAG, ih]; rfl

@[simp] theorem validate_withFrameBytes (p : Program) (bytes : Nat) :
    (withFrameBytes p bytes).validate = p.validate := by
  simp only [Program.validate, checkStmt_withFrameBytes, checkDAG_withFrameBytes]
  rfl

@[simp] theorem step_withFrameBytes (p : Program) (bytes : Nat) (c : Config) :
    step (withFrameBytes p bytes) c = step p c := by rfl

@[simp] theorem run_withFrameBytes (p : Program) (bytes fuel : Nat) (c : Config) :
    run (withFrameBytes p bytes) fuel c = run p fuel c := by
  induction fuel generalizing c with
  | zero => rfl
  | succ fuel ih => simp only [run, step_withFrameBytes]; split <;> simp_all

theorem programContract_withFrameBytes (p : Program) (bytes : Nat)
    (h : ProgramContract p) : ProgramContract (withFrameBytes p bytes) := by
  exact ⟨(validate_withFrameBytes p bytes).trans h.1, h.2⟩

theorem lexerS3_programContract : ProgramContract lexerS3 :=
  programContract_withFrameBytes _ _ LaserFragment.program_contract

@[simp] theorem lexerS3_validate : lexerS3.validate = LaserFragment.program.validate :=
  validate_withFrameBytes _ _
@[simp] theorem lexerS3_step (c : Config) : step lexerS3 c = step LaserFragment.program c :=
  step_withFrameBytes _ _ _
@[simp] theorem lexerS3_run (fuel : Nat) (c : Config) :
    run lexerS3 fuel c = run LaserFragment.program fuel c := run_withFrameBytes _ _ _ _

theorem lexerS3_frozen_fields :
    lexerS3.functions = LaserFragment.program.functions ∧
    lexerS3.layouts = LaserFragment.program.layouts ∧
    lexerS3.constants = LaserFragment.program.constants ∧
    lexerS3.provenance = LaserFragment.program.provenance ∧
    lexerS3.entry = { LaserFragment.program.entry with frameBytes := 25904 } :=
  ⟨rfl, rfl, rfl, rfl, rfl⟩

/-- Only the private frame member changes, at its original position. -/
theorem entryRegions_withFrameBytes (p : Program) (bytes : Nat) (a : EntryInput) :
    entryRegions (withFrameBytes p bytes) a = (entryRegions p a).take 5 ++
      privateFrameRegion (withFrameBytes p bytes) a :: (entryRegions p a).drop 6 := by
  rfl

theorem privateFrameRegion_noWrap (h : InputContract p a m) :
    (privateFrameRegion p a).NoWrap :=
  (h.2.2.2.2.2.2.1 _ (privateFrameRegion_mem p a)).1

/-- Extending a private region preserves existing permissions. Nonwrap is
the only additional extent obligation; disjointness comes from InputContract.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport the frozen contract to private frames.
-/
theorem accessAllowed_withFrameBytes (p : Program) (bytes : Nat)
    (bound : p.entry.frameBytes ≤ bytes)
    (frameValid : (privateFrameRegion (withFrameBytes p bytes) a).NoWrap)
    (h : AccessAllowed p a s e) : AccessAllowed (withFrameBytes p bytes) a s e := by
  obtain ⟨r, hr, name, role, nowrap, lower, upper, permission⟩ := h
  by_cases frame : r = privateFrameRegion p a
  · subst r
    refine ⟨privateFrameRegion (withFrameBytes p bytes) a,
      privateFrameRegion_mem _ _, name, role, frameValid, lower, ?_, permission⟩
    change e.addr.toNat + e.bytes ≤ a.frames.toNat + bytes
    change e.addr.toNat + e.bytes ≤ a.frames.toNat + p.entry.frameBytes at upper
    omega
  · have member : r ∈ entryRegions (withFrameBytes p bytes) a := by
      change r ∈ (entryRegions p a).take 5 ++
        privateFrameRegion p a :: (entryRegions p a).drop 6 at hr
      rw [entryRegions_withFrameBytes]
      simp only [List.mem_append, List.mem_cons] at hr ⊢
      rcases hr with hp | hf | ht
      · exact Or.inl hp
      · exact False.elim (frame hf)
      · exact Or.inr (Or.inr ht)
    exact ⟨r, member, name, role, nowrap, lower, upper, permission⟩

theorem safeTransition_withFrameBytes (p : Program) (bytes : Nat)
    (bound : p.entry.frameBytes ≤ bytes)
    (frameValid : (privateFrameRegion (withFrameBytes p bytes) a).NoWrap)
    (h : SafeTransition p a s t) : SafeTransition (withFrameBytes p bytes) a s t := by
  rcases h with same | ⟨e, trace, allowed⟩
  · exact Or.inl same
  · exact Or.inr ⟨e, trace, accessAllowed_withFrameBytes p bytes bound frameValid allowed⟩

theorem accessSafe_withFrameBytes (p : Program) (bytes : Nat)
    (bound : p.entry.frameBytes ≤ bytes)
    (frameValid : (privateFrameRegion (withFrameBytes p bytes) a).NoWrap)
    (h : AccessSafe p a fuel c) : AccessSafe (withFrameBytes p bytes) a fuel c := by
  induction fuel generalizing c with
  | zero => trivial
  | succ fuel ih =>
    simp only [AccessSafe, step_withFrameBytes]
    cases hs : step p c with
    | next t =>
      simp only [AccessSafe, hs] at h
      exact ⟨safeTransition_withFrameBytes p bytes bound frameValid h.1, ih h.2⟩
    | halt out t =>
      simp only [AccessSafe, hs] at h
      exact safeTransition_withFrameBytes p bytes bound frameValid h

/-- The private region is writable in both programs, so the immutable byte
obligation is identical even though the private extents differ. -/
theorem immutablePreserved_withFrameBytes (p : Program) (bytes : Nat)
    (h : ImmutablePreserved p a before after) :
    ImmutablePreserved (withFrameBytes p bytes) a before after := by
  intro r hr readonly addr inside
  rw [entryRegions_withFrameBytes] at hr
  simp only [List.mem_append, List.mem_cons] at hr
  have member : r ∈ entryRegions p a := by
    change r ∈ (entryRegions p a).take 5 ++
      privateFrameRegion p a :: (entryRegions p a).drop 6
    simp only [List.mem_append, List.mem_cons]
    rcases hr with hp | hf | ht
    · exact Or.inl hp
    · subst r
      contradiction
    · exact Or.inr (Or.inr ht)
  exact h r member readonly addr inside

#print axioms lexerS3_programContract
#print axioms lexerS3_run
#print axioms accessSafe_withFrameBytes
#print axioms immutablePreserved_withFrameBytes
end Validator.Showcase.FragmentV1
