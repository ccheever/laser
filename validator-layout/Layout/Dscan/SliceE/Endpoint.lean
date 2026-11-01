import Layout.Dscan.Slices
import SPromote.ObservationInput
import SPromote.ProtectedMemory

/-! [inferred] Transport the old completion's observation and complete ABI
through the frozen terminal relation, including output ghosts and opaque LR.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve the same checked observation and original caller snapshot.
-/
namespace Layout.Dscan.SliceE
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem same_observation_input {c : Candidate} {e : Entry c} (p : Pairing e) :
    SPromote.ObservationInput.Same p.a e.a := by
  constructor
  · have h := congrArg (fun rs : List Region => (rs[1]?).map Region.base) p.fixed
    simpa [SPromote.ShiftedRegions.fixedRegions] using h
  · have h := congrArg (fun rs : List Region => (rs[2]?).map Region.base) p.fixed
    simpa [SPromote.ShiftedRegions.fixedRegions] using h
  · have h := congrArg (fun rs : List Region => (rs[1]?).map Region.bytes) p.fixed
    simp only [SPromote.ShiftedRegions.fixedRegions, List.getElem?_cons_succ,
      List.getElem?_cons_zero, Option.map_some, Option.some.injEq] at h
    omega
  · have h := congrArg (fun rs : List Region => (rs[0]?).map Region.bytes) p.fixed
    simp only [SPromote.ShiftedRegions.fixedRegions, List.getElem?_cons_zero,
      Option.map_some, Option.some.injEq] at h
    omega

/-- [inferred] Every non-frame fixed byte is kept: the admitted frame is
disjoint from its region, and each saved-link byte lies inside that frame. -/
theorem kept_nonframe (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (region : Region)
    (fixed : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a)
    (nonframe : region.role ≠ .frames) (address : Addr)
    (inside : region.Contains address) : KeptByte a address := by
  refine ⟨⟨region, fixed, inside⟩, ?_⟩
  have member : region ∈ entryRegions lexerS3 a := by
    rw [SPromote.ShiftedRegions.split]
    exact List.mem_append_left _ fixed
  have separate := privateFrameRegion_disjoint contract member nonframe
  have nowrap := (contract.2.2.2.2.2.2.1 _ (privateFrameRegion_mem lexerS3 a)).1
  intro offset link
  rintro ⟨byte, small, equal⟩
  have bound := (SPromote.ProtectedMemory.link_bounds offset link).2
  have frameByte := Hoare.CoreRules.region_offset_contains
    (privateFrameRegion lexerS3 a) nowrap (offset+byte) (by
      change offset+byte < 25904
      omega)
  have coordinate : a.frames+BitVec.ofNat 64 (offset+byte) = address := by
    simpa only [BitVec.ofNat_add, BitVec.add_assoc] using equal.symm
  change (privateFrameRegion lexerS3 a).Contains
    (a.frames+BitVec.ofNat 64 (offset+byte)) at frameByte
  rw [coordinate] at frameByte
  simp only [Region.Disjoint, Region.Contains] at separate inside frameByte
  omega

theorem token_kept (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (i : Nat)
    (bound : i < 16*a.tokenCapacity) : KeptByte a (a.tokens+BitVec.ofNat 64 i) := by
  let region : Region := ⟨lexerS3.entry.tokens, .tokens, a.tokens, a.tokenCapacity*16, 4, true⟩
  have fixed : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := by
    simp [region, SPromote.ShiftedRegions.fixedRegions]
  have member : region ∈ entryRegions lexerS3 a := by
    rw [SPromote.ShiftedRegions.split]
    exact List.mem_append_left _ fixed
  apply kept_nonframe a memory contract region fixed (by change BufferRole.tokens ≠ .frames; decide)
  exact Hoare.CoreRules.region_offset_contains region
    (contract.2.2.2.2.2.2.1 region member).1 i (by change i < a.tokenCapacity*16; omega)

theorem refusal_kept (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (i : Nat)
    (bound : i < 240) : KeptByte a (a.refusals+BitVec.ofNat 64 i) := by
  let region : Region := ⟨lexerS3.entry.refusals, .refusals, a.refusals, 240, 4, true⟩
  have fixed : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a := by
    simp [region, SPromote.ShiftedRegions.fixedRegions]
  have member : region ∈ entryRegions lexerS3 a := by
    rw [SPromote.ShiftedRegions.split]
    exact List.mem_append_left _ fixed
  apply kept_nonframe a memory contract region fixed (by change BufferRole.refusals ≠ .frames; decide)
  exact Hoare.CoreRules.region_offset_contains region
    (contract.2.2.2.2.2.2.1 region member).1 i bound

/-- [inferred] An internal BL continuation cannot equal the admitted external
return: every checked old block ends strictly inside the complete old image. -/
theorem resume_external {c : Candidate} {e : Entry c} (p : Pairing e)
    (checked : check c = true) (target : Addr)
    (related : p.resume (p.initial.machine.x 30) target) :
    target = p.initial.machine.x 30 := by
  rcases related with external | ⟨b, member, off, _decoded, old, _new⟩
  · exact external.2
  · have checks := checked
    simp only [check, Bool.and_eq_true, beq_iff_eq] at checks
    have oldCode : c.map.oldCodeWords = 4423 := checks.1.1.1
    have structural := checks.1.2
    simp only [Dscan.structural, Bool.and_eq_true] at structural
    have partition : partitions c.map = true := structural.1.1.1.1.2
    have upper := (chain_bounds _ _ _ _ _ (partitions_facts c.map partition).1 b member).2
    have positive := (partitions_facts c.map partition).2.1 b member
    have length : oldImage.words.length = 6105 := SDscan.word_count 4
    have small : 4*(b.oldStart+b.words-1+1) < 4*oldImage.words.length := by
      rw [length]
      omega
    have nowrap := p.artifact.noWrap
    rw [p.artifact.extent] at nowrap
    apply False.elim
    apply p.artifact.returnOutside
    rw [old]
    unfold InsideImage
    rw [AddressUse.coordinate_toNat p.a.imageBase _ (by omega)]
    omega

theorem endpoint : EndpointSlice := by
  intro c checked e p run typing target related
  have registers (r : Fin 31)
      (needed : r.val ∈ [0,1,2,18] ∨ 19 ≤ r.val ∧ r.val ≤ 29) :
      run.final.machine.x r = target.machine.x r := by
    have typed := typing.terminal.2 r needed
    simpa only [typed, value] using related.state.regs r
  have tokenBytes : ∀ i, i < 16*p.a.tokenCapacity →
      run.final.machine.mem (p.a.tokens+BitVec.ofNat 64 i) =
        target.machine.mem (p.a.tokens+BitVec.ofNat 64 i) ∧
      run.final.initialized (p.a.tokens+BitVec.ofNat 64 i) =
        target.initialized (p.a.tokens+BitVec.ofNat 64 i) := by
    intro i bound
    have kept := token_kept p.a p.memory p.contract i bound
    exact ⟨related.state.mem.1 _ (by rw [p.keep]; exact kept), related.ghosts _ kept.1⟩
  have refusalBytes : ∀ i, i < 240 →
      run.final.machine.mem (p.a.refusals+BitVec.ofNat 64 i) =
        target.machine.mem (p.a.refusals+BitVec.ofNat 64 i) ∧
      run.final.initialized (p.a.refusals+BitVec.ofNat 64 i) =
        target.initialized (p.a.refusals+BitVec.ofNat 64 i) := by
    intro i bound
    have kept := refusal_kept p.a p.memory p.contract i bound
    exact ⟨related.state.mem.1 _ (by rw [p.keep]; exact kept), related.ghosts _ kept.1⟩
  constructor
  · change observeChecked e.a target.machine.mem target.initialized
      (target.machine.x 0).toNat (target.machine.x 1).toNat
      (target.machine.x 2).toNat = some run.observation
    rw [←registers 0 (by decide), ←registers 1 (by decide), ←registers 2 (by decide)]
    rw [←SPromote.ObservationInput.checked p.a e.a (same_observation_input p)]
    exact SPromote.Observation.checked p.a run.final target tokenBytes refusalBytes
      _ _ _ run.observation run.observed
  · have link := related.state.read_kind 30 (by decide)
    rw [typing.terminal.1] at link
    change p.resume (run.final.machine.x 30) (target.machine.x 30) at link
    have restored : run.final.machine.x 30 = p.initial.machine.x 30 := run.link
    rw [restored] at link
    have targetLink := resume_external p checked _ link
    have snapshot : e.initial.entry.machine = e.initial.machine := by
      rw [e.artifact.canonical]
      rfl
    rw [snapshot]
    refine ⟨related.state.sp.symm.trans (run.abi.1.trans p.sp),
      targetLink.trans (congrFun p.gp 30),
      (registers 18 (by decide)).symm.trans (run.abi.2.2.1.trans (congrFun p.gp 18)), ?_, ?_⟩
    · intro r lower upper
      exact (registers r (Or.inr ⟨lower, upper⟩)).symm.trans
        ((run.abi.2.2.2.1 r lower upper).trans (congrFun p.gp r))
    · intro r lower upper
      exact (congrFun related.state.vectors r).symm.trans
        ((run.abi.2.2.2.2 r lower upper).trans (congrFun p.vectors r))

end Layout.Dscan.SliceE
