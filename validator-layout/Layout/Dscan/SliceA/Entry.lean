import Layout.Dscan.Relation
import SClean.Fresh

/-! [inferred] Fresh placement preserves arbitrary callers, including callers
whose target image fits where the larger old image cannot fit.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep the universal entry quantifier at the canonical boundary.
-/
namespace Layout.Dscan.SliceA
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem old_count : oldImage.words.length = 6105 := SDscan.word_count 4

def input (a : EntryInput) (base : Nat) : EntryInput :=
  { a with
    imageBase := BitVec.ofNat 64 base
    imageBytes := 24420
    pools := oldImage.poolOffsets.map (fun off =>
      ⟨off.name,BitVec.ofNat 64 base+BitVec.ofNat 64 off.offset⟩) }

def raw (base : Nat) (target : MState) : Arm64.State :=
  { target.machine with
    pc := BitVec.ofNat 64 base
    mem := Overlay oldImage.toArtifact (BitVec.ofNat 64 base) target.machine.mem }

def state (a : EntryInput) (base : Nat) (target : MState) : MState :=
  lift lexerS3 (input a base) (raw base target)

structure Space (a : EntryInput) (base : Nat) (target : MState) : Prop where
  aligned : base%16 = 0
  bound : base+2^33 < 2^64
  separate : ∀ region ∈ SClean.Fresh.forbidden a (target.machine.x 30),
    base+2^33 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ base

theorem fresh {c : Candidate} (checked : check c = true) (e : Entry c) :
    ∃ base, Space e.a base e.initial := by
  suffices h : ∃ base, base%16 = 0 ∧ base+2^33 < 2^64 ∧
      ∀ region ∈ SClean.Fresh.forbidden e.a (e.initial.machine.x 30),
        base+2^33 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ base by
    obtain ⟨base,aligned,bound,separate⟩ := h
    exact ⟨base,aligned,bound,separate⟩
  apply SClean.Fresh.interval (SClean.Fresh.forbidden e.a (e.initial.machine.x 30))
    (SClean.Fresh.count _ _)
  have capacity := e.contract.2.2.1
  have size : e.a.n ≤ 16777214 := e.contract.1
  have extent : e.a.imageBytes < 2^32 := by
    rw [e.artifact.extent]
    have parts := checked
    simp only [check, structural, Bool.and_eq_true, beq_iff_eq, decide_eq_true_eq] at parts
    change 4*c.words.size < 2^32
    exact parts.1.2.1.1.1.1.1.2
  intro region member
  change region ∈ [_,_,_,_,_,_,_,_] at member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · change e.a.n+64 ≤ 2^57; omega
  · change e.a.tokenCapacity*16 ≤ 2^57; omega
  · change 240 ≤ 2^57; decide
  · change 92688 ≤ 2^57; decide
  · change 92688 ≤ 2^57; decide
  · change 25904 ≤ 2^57; decide
  · change e.a.imageBytes ≤ 2^57; omega
  · change 1 ≤ 2^57; decide

theorem base_value {a : EntryInput} {base : Nat} {target : MState}
    (space : Space a base target) : (BitVec.ofNat 64 base).toNat = base := by
  simp only [BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt (by have := space.bound; omega)

theorem nowrap {a : EntryInput} {base : Nat} {target : MState}
    (space : Space a base target) :
    (input a base).imageBase.toNat+4*oldImage.words.length ≤ 2^64 := by
  change (BitVec.ofNat 64 base).toNat+4*oldImage.words.length ≤ 2^64
  rw [base_value space,old_count]
  have := space.bound
  omega

theorem artifact {c : Candidate} (e : Entry c) (base : Nat)
    (space : Space e.a base e.initial) :
    ArtifactEntryFor lexerS3 oldImage.toArtifact (input e.a base) (state e.a base e.initial) := by
  have aligned : (input e.a base).imageBase.toNat%4 = 0 := by
    change (BitVec.ofNat 64 base).toNat%4 = 0
    rw [base_value space]
    have := space.aligned
    omega
  refine {
    compatible := SDscan.compatible 4
    extent := by change 24420 = 4*oldImage.words.length; rw [old_count]
    pools := rfl
    placed := overlay_placed oldImage.toArtifact (BitVec.ofNat 64 base) e.initial.machine.mem (nowrap space)
    aligned := aligned
    poolBaseAligned := ?_
    noWrap := ?_
    entryInCode := ?_
    pc := by change (BitVec.ofNat 64 base) = (BitVec.ofNat 64 base)+0; simp
    returnAligned := e.artifact.returnAligned
    returnOutside := ?_
    frameAligned := e.artifact.frameAligned
    frameNoWrap := e.artifact.frameNoWrap
    canonical := rfl }
  · intro pool member
    have alignments : lexerS3.constants.all (fun p => decide (p.alignment = 1)) = true := by decide +kernel
    have one := of_decide_eq_true (List.all_eq_true.mp alignments pool member)
    rw [one]
    exact Nat.mod_one _
  · have bound := nowrap space
    rw [old_count] at bound
    exact bound
  · change CodePC oldImage.words oldImage.codeBitmap (BitVec.ofNat 64 base) (BitVec.ofNat 64 base)
    refine ⟨aligned,⟨Nat.le_refl _,?_⟩,?_⟩
    · rw [old_count]; omega
    · simp only [Nat.sub_self,Nat.zero_div]
      rfl
  · have member : SClean.Fresh.hostRegion (e.initial.machine.x 30) ∈
        SClean.Fresh.forbidden e.a (e.initial.machine.x 30) := by simp [SClean.Fresh.forbidden]
    have disjoint := space.separate _ member
    intro inside
    change (BitVec.ofNat 64 base).toNat ≤ (e.initial.machine.x 30).toNat ∧
      (e.initial.machine.x 30).toNat < (BitVec.ofNat 64 base).toNat+4*oldImage.words.length at inside
    rw [base_value space,old_count] at inside
    change base+2^33 ≤ (e.initial.machine.x 30).toNat ∨ (e.initial.machine.x 30).toNat+1 ≤ base at disjoint
    omega

theorem machine {c : Candidate} (e : Entry c) (base : Nat) :
    MachineEntry lexerS3 oldImage.machine.mem oldImage.machine.initialized oldImage.machine.reg
      (input e.a base) (state e.a base e.initial).machine.mem (state e.a base e.initial) := by
  rcases e.machine with ⟨_,_,r0,r1,r2,r3,r4,r5,r6⟩
  exact ⟨by intros; rfl,rfl,r0,r1,r2,r3,r4,r5,r6⟩

theorem fixed_list (a : EntryInput) (base : Nat) :
    SPromote.ShiftedRegions.fixedRegions lexerS3 (input a base) =
      SPromote.ShiftedRegions.fixedRegions lexerS3 a := rfl

theorem preserve {a : EntryInput} {base : Nat} {target : MState}
    (space : Space a base target) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a)
    (address : Addr) (inside : region.Contains address) :
    (state a base target).machine.mem address = target.machine.mem address := by
  apply overlay_preserves oldImage.toArtifact (BitVec.ofNat 64 base) target.machine.mem region _ address inside
  have disjoint := space.separate region (List.mem_append_left _ member)
  rw [base_value space,old_count]
  omega

end Layout.Dscan.SliceA
