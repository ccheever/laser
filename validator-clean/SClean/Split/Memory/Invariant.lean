import SClean.Split.Projection
import SClean.MachineMemory

/-!+[inferred] Track the caller's visible bytes and initialization flags. Dead
private payloads and relocated image bytes are outside this domain.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve complete caller buffers, including unobserved tails.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev Visible := MachineMemory.Visible
abbrev EqualOn := MachineMemory.EqualOn

def tokenRegion (a : EntryInput) : Region :=
  ⟨lexerS3.entry.tokens,.tokens,a.tokens,a.tokenCapacity*16,4,true⟩

def refusalRegion (a : EntryInput) : Region :=
  ⟨lexerS3.entry.refusals,.refusals,a.refusals,240,4,true⟩

theorem token_member (a : EntryInput) :
    tokenRegion a ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := by
  simp [tokenRegion,SPromote.ShiftedRegions.fixedRegions]

theorem refusal_member (a : EntryInput) :
    refusalRegion a ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := by
  simp [refusalRegion,SPromote.ShiftedRegions.fixedRegions]

theorem token_visible (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (i : Nat) (bound : i < 16*a.tokenCapacity) :
    Visible a (a.tokens+BitVec.ofNat 64 i) := by
  have nowrap := (contract.2.2.2.2.2.2.1 _
    (ReferenceContract.fixed_member a _ (token_member a))).1
  refine ⟨tokenRegion a,token_member a,by change BufferRole.tokens ≠ .frames; decide,?_⟩
  apply RegionMemory.region_range (tokenRegion a) a.tokens (a.tokenCapacity*16) nowrap
    (Nat.le_refl _) (Nat.le_refl _)
  omega

theorem refusal_visible (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (i : Nat) (bound : i < 240) :
    Visible a (a.refusals+BitVec.ofNat 64 i) := by
  have nowrap := (contract.2.2.2.2.2.2.1 _
    (ReferenceContract.fixed_member a _ (refusal_member a))).1
  exact ⟨refusalRegion a,refusal_member a,by change BufferRole.refusals ≠ .frames; decide,
    RegionMemory.region_range (refusalRegion a) a.refusals 240 nowrap
      (Nat.le_refl _) (Nat.le_refl _) i bound⟩

theorem output_of_visible (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (source target : FragmentV1Machine.State)
    (related : EqualOn (Visible a) source target) : OutputMemory a source target := by
  exact ⟨fun i bound => related _ (token_visible a memory contract i bound),
    fun i bound => related _ (refusal_visible a memory contract i bound)⟩

theorem initial (run : Run) :
    EqualOn (Visible run.a) (ReferenceEntry.state run.a run.base run.target) run.target :=
  MachineMemory.visible_entry run.a run.base run.memory run.target
    run.contract run.machine run.entry run.space

theorem initial_output (run : Run) :
    OutputMemory run.a (ReferenceEntry.state run.a run.base run.target) run.target :=
  output_of_visible run.a run.memory run.contract _ _ (initial run)

theorem visible_outside_frame (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (address : Addr) (visible : Visible a address) :
    ¬ (a.frames.toNat ≤ address.toNat ∧ address.toNat < a.frames.toNat+25904) := by
  obtain ⟨region,member,role,inside⟩ := visible
  have separate := privateFrameRegion_disjoint contract
    (ReferenceContract.fixed_member a region member) role
  change a.frames.toNat+25904 ≤ region.base.toNat ∨
    region.base.toNat+region.bytes ≤ a.frames.toNat at separate
  change region.base.toNat ≤ address.toNat ∧
    address.toNat < region.base.toNat+region.bytes at inside
  omega

theorem frame_nowrap (run : Run) : run.a.frames.toNat+25904 ≤ 2^64 :=
  (run.contract.2.2.2.2.2.2.1 _ (privateFrameRegion_mem lexerS3 run.a)).1

#print axioms initial_output
end SClean.Split.Memory
