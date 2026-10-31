import SDscan.Split.Line.BaselineShared
import SDscan.Split.Line.IndirectProvenance

/-! [inferred] The remaining prefix-correspondence obligation is explicit.
All predecessor byte domains and protected-store facts are proved separately.
This module supplies a conditional whole-row theorem, not Line.proof.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — isolate the unproved bridge across the three preceding NEON substitutions.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def BaselineReadOrigin (old : SShape.Run) (width : Nat) (address : Addr) : Prop :=
  ∃ headCode instruction tail size rt rn mode,
    old.shaped = headCode++instruction::tail ∧ instruction = .memory true size rt rn mode ∧
    size.bytes = width ∧ rt.toNat ≠ 30 ∧
    address = (Arm64.address (Word.execute headCode old.target).machine rn mode).1

def BaselineStoreOrigin (old : SShape.Run) (width : Nat) (address : Addr) : Prop :=
  ∃ headCode instruction tail size rt rn mode,
    old.shaped = headCode++instruction::tail ∧ instruction = .memory false size rt rn mode ∧
    size.bytes = width ∧ rn ≠ 6 ∧
    address = (Arm64.address (Word.execute headCode old.target).machine rn mode).1

def SourceReadOrigin (run : Run 3) (width : Nat) (address : Addr) : Prop :=
  ∃ offset, address = run.a.source+BitVec.ofNat 64 offset ∧ offset+width ≤ run.a.n+64

structure BaselineBridge (run : Run 3) (trace : SourceTrace run) (old : SShape.Run) : Prop where
  reads : ∀ size rt rn mode rest source,
    History run trace (.memory true size rt rn mode::rest) source → rn ≠ 6 →
      BaselineReadOrigin old size.bytes (Arm64.address source.machine rn mode).1 ∨
        SourceReadOrigin run size.bytes (Arm64.address source.machine rn mode).1
  stores : ∀ size rt rn mode rest source,
    History run trace (.memory false size rt rn mode::rest) source → rn ≠ 6 →
      BaselineStoreOrigin old size.bytes (Arm64.address source.machine rn mode).1

theorem baseline_read_shared (run : Run 3) (old : SShape.Run) (input : old.a = run.a)
    (width : Nat) (address : Addr) (origin : BaselineReadOrigin old width address) :
    ∀ byte, byte < width → SharedByte run (address+BitVec.ofNat 64 byte) := by
  obtain ⟨headCode,instruction,tail,size,rt,rn,mode,split,actual,bytes,ordinary,equal⟩ := origin
  intro byte small
  have domain := Baseline.read_prefix old headCode instruction tail split true size rt rn mode actual ordinary byte (by omega)
  rw [←equal,input] at domain
  exact Baseline.domain_shared run _ domain

theorem source_read_shared (run : Run 3) (width : Nat) (address : Addr)
    (origin : SourceReadOrigin run width address) :
    ∀ byte, byte < width → SharedByte run (address+BitVec.ofNat 64 byte) := by
  obtain ⟨offset,equal,bound⟩ := origin
  intro byte small
  rw [equal,BitVec.add_assoc,←BitVec.ofNat_add]
  exact shared_source run (offset+byte) (by omega)

theorem baseline_store_outside (run : Run 3) (old : SShape.Run) (input : old.a = run.a)
    (width : Nat) (address : Addr) (origin : BaselineStoreOrigin old width address) :
    SPromote.Scope.Outside run.a.frames protectedSlots address width := by
  obtain ⟨headCode,instruction,tail,size,rt,rn,mode,split,actual,bytes,nonframe,equal⟩ := origin
  have outside := Baseline.store_prefix old headCode instruction tail split size rt rn mode actual nonframe
  rw [←equal,input,bytes] at outside
  exact outside

theorem bridge_indirect_provenance (run : Run 3) (trace : SourceTrace run) (old : SShape.Run)
    (input : old.a = run.a) (bridge : BaselineBridge run trace old) : IndirectProvenance run trace := by
  constructor
  · intro size rt rn mode rest source history nonframe
    rcases bridge.reads size rt rn mode rest source history nonframe with scalar | source
    · exact baseline_read_shared run old input _ _ scalar
    · exact source_read_shared run _ _ source
  · intro size rt rn mode rest source history nonframe
    exact baseline_store_outside run old input _ _ (bridge.stores size rt rn mode rest source history nonframe)

theorem proof_of_baseline_bridge
    (bridge : ∀ (run : Run 3) (trace : SourceTrace run), ∃ old : SShape.Run,
      old.a = run.a ∧ old.target = Baseline.scalar run ∧ BaselineBridge run trace old) : LineRow := by
  apply proof_of_indirect_provenance
  intro run trace
  obtain ⟨old,input,_target,matched⟩ := bridge run trace
  exact bridge_indirect_provenance run trace old input matched

#print axioms bridge_indirect_provenance
#print axioms proof_of_baseline_bridge
end SDscan.Split.Line
