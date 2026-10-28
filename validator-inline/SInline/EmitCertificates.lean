import SInline.EmitSites

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual emit sites discharge declaration, alias and non-escape facts by kernel checks.
namespace SInline.Sites
open Validator Showcase.FragmentV1
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def emit00Certificate : EmitCertificate emit00 where
  expansion := emit00Plan
  sourceStatement := rfl
  stateMap := by intro s; rfl
  ntokName := rfl
  planned := emit00_plan
  expanded := emit00_expansion
  sourceBody := rfl
  noResults := rfl
  buffers := Plan.buffer_identity emit00Plan (by decide +kernel)
  injective := emit00_names
  types := by decide +kernel
  snapshotLength := rfl
  snapshotOrder := rfl
  snapshotUnique := emit00_snapshots_unique
  snapshotFresh := emit00_snapshots_fresh
  stateSeparate := by decide +kernel
  protectedSeparate := by decide +kernel
  writable := by
    apply Plan.writable emit00Plan emitProtected (protectedCaller emit00 emit00Plan)
    · decide +kernel
    · intro value member
      apply distinct_take emit00Plan.privatePrefix value 5 (by decide +kernel)
      have checked : ∀ value ∈ protectedCaller emit00 emit00Plan,
          value.toList.take 5 ≠ emit00Plan.privatePrefix.toList.take 5 := by decide +kernel
      exact checked value member

def emit01Certificate : EmitCertificate emit01 where
  expansion := emit01Plan
  sourceStatement := rfl
  stateMap := by intro s; rfl
  ntokName := rfl
  planned := emit01_plan
  expanded := emit01_expansion
  sourceBody := rfl
  noResults := rfl
  buffers := Plan.buffer_identity emit01Plan (by decide +kernel)
  injective := emit01_names
  types := by decide +kernel
  snapshotLength := rfl
  snapshotOrder := rfl
  snapshotUnique := emit01_snapshots_unique
  snapshotFresh := emit01_snapshots_fresh
  stateSeparate := by decide +kernel
  protectedSeparate := by decide +kernel
  writable := by
    apply Plan.writable emit01Plan emitProtected (protectedCaller emit01 emit01Plan)
    · decide +kernel
    · intro value member
      apply distinct_take emit01Plan.privatePrefix value 5 (by decide +kernel)
      have checked : ∀ value ∈ protectedCaller emit01 emit01Plan,
          value.toList.take 5 ≠ emit01Plan.privatePrefix.toList.take 5 := by decide +kernel
      exact checked value member

def emit02Certificate : EmitCertificate emit02 where
  expansion := emit02Plan
  sourceStatement := rfl
  stateMap := by intro s; rfl
  ntokName := rfl
  planned := emit02_plan
  expanded := emit02_expansion
  sourceBody := rfl
  noResults := rfl
  buffers := Plan.buffer_identity emit02Plan (by decide +kernel)
  injective := emit02_names
  types := by decide +kernel
  snapshotLength := rfl
  snapshotOrder := rfl
  snapshotUnique := emit02_snapshots_unique
  snapshotFresh := emit02_snapshots_fresh
  stateSeparate := by decide +kernel
  protectedSeparate := by decide +kernel
  writable := by
    apply Plan.writable emit02Plan emitProtected (protectedCaller emit02 emit02Plan)
    · decide +kernel
    · intro value member
      apply distinct_take emit02Plan.privatePrefix value 5 (by decide +kernel)
      have checked : ∀ value ∈ protectedCaller emit02 emit02Plan,
          value.toList.take 5 ≠ emit02Plan.privatePrefix.toList.take 5 := by decide +kernel
      exact checked value member

def emit03Certificate : EmitCertificate emit03 where
  expansion := emit03Plan
  sourceStatement := rfl
  stateMap := by intro s; rfl
  ntokName := rfl
  planned := emit03_plan
  expanded := emit03_expansion
  sourceBody := rfl
  noResults := rfl
  buffers := Plan.buffer_identity emit03Plan (by decide +kernel)
  injective := emit03_names
  types := by decide +kernel
  snapshotLength := rfl
  snapshotOrder := rfl
  snapshotUnique := emit03_snapshots_unique
  snapshotFresh := emit03_snapshots_fresh
  stateSeparate := by decide +kernel
  protectedSeparate := by decide +kernel
  writable := by
    apply Plan.writable emit03Plan emitProtected (protectedCaller emit03 emit03Plan)
    · decide +kernel
    · intro value member
      apply distinct_take emit03Plan.privatePrefix value 5 (by decide +kernel)
      have checked : ∀ value ∈ protectedCaller emit03 emit03Plan,
          value.toList.take 5 ≠ emit03Plan.privatePrefix.toList.take 5 := by decide +kernel
      exact checked value member

def emit04Certificate : EmitCertificate emit04 where
  expansion := emit04Plan
  sourceStatement := rfl
  stateMap := by intro s; rfl
  ntokName := rfl
  planned := emit04_plan
  expanded := emit04_expansion
  sourceBody := rfl
  noResults := rfl
  buffers := Plan.buffer_identity emit04Plan (by decide +kernel)
  injective := emit04_names
  types := by decide +kernel
  snapshotLength := rfl
  snapshotOrder := rfl
  snapshotUnique := emit04_snapshots_unique
  snapshotFresh := emit04_snapshots_fresh
  stateSeparate := by decide +kernel
  protectedSeparate := by decide +kernel
  writable := by
    apply Plan.writable emit04Plan emitProtected (protectedCaller emit04 emit04Plan)
    · decide +kernel
    · intro value member
      apply distinct_take emit04Plan.privatePrefix value 5 (by decide +kernel)
      have checked : ∀ value ∈ protectedCaller emit04 emit04Plan,
          value.toList.take 5 ≠ emit04Plan.privatePrefix.toList.take 5 := by decide +kernel
      exact checked value member

def emit05Certificate : EmitCertificate emit05 where
  expansion := emit05Plan
  sourceStatement := rfl
  stateMap := by intro s; rfl
  ntokName := rfl
  planned := emit05_plan
  expanded := emit05_expansion
  sourceBody := rfl
  noResults := rfl
  buffers := Plan.buffer_identity emit05Plan (by decide +kernel)
  injective := emit05_names
  types := by decide +kernel
  snapshotLength := rfl
  snapshotOrder := rfl
  snapshotUnique := emit05_snapshots_unique
  snapshotFresh := emit05_snapshots_fresh
  stateSeparate := by decide +kernel
  protectedSeparate := by decide +kernel
  writable := by
    apply Plan.writable emit05Plan emitProtected (protectedCaller emit05 emit05Plan)
    · decide +kernel
    · intro value member
      apply distinct_take emit05Plan.privatePrefix value 5 (by decide +kernel)
      have checked : ∀ value ∈ protectedCaller emit05 emit05Plan,
          value.toList.take 5 ≠ emit05Plan.privatePrefix.toList.take 5 := by decide +kernel
      exact checked value member

def emit06Certificate : EmitCertificate emit06 where
  expansion := emit06Plan
  sourceStatement := rfl
  stateMap := by intro s; rfl
  ntokName := rfl
  planned := emit06_plan
  expanded := emit06_expansion
  sourceBody := rfl
  noResults := rfl
  buffers := Plan.buffer_identity emit06Plan (by decide +kernel)
  injective := emit06_names
  types := by decide +kernel
  snapshotLength := rfl
  snapshotOrder := rfl
  snapshotUnique := emit06_snapshots_unique
  snapshotFresh := emit06_snapshots_fresh
  stateSeparate := by decide +kernel
  protectedSeparate := by decide +kernel
  writable := by
    apply Plan.writable emit06Plan emitProtected (protectedCaller emit06 emit06Plan)
    · decide +kernel
    · intro value member
      apply distinct_take emit06Plan.privatePrefix value 5 (by decide +kernel)
      have checked : ∀ value ∈ protectedCaller emit06 emit06Plan,
          value.toList.take 5 ≠ emit06Plan.privatePrefix.toList.take 5 := by decide +kernel
      exact checked value member

theorem all_emit_certified : ∀ site ∈ emitSites, Nonempty (EmitCertificate site) := by
  intro site member
  change site ∈ [emit00,emit01,emit02,emit03,emit04,emit05,emit06] at member
  simp only [List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact ⟨emit00Certificate⟩
  · exact ⟨emit01Certificate⟩
  · exact ⟨emit02Certificate⟩
  · exact ⟨emit03Certificate⟩
  · exact ⟨emit04Certificate⟩
  · exact ⟨emit05Certificate⟩
  · exact ⟨emit06Certificate⟩

#print axioms all_emit_certified
end SInline.Sites
