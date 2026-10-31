import SDscan.Split.Bridge.SliceO.TerminalCoordinates

/-! [inferred] The last RET carries the exit demand and retained output
ghosts. Private homes have no terminal demand.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — terminal memory includes output initialization.
-/
namespace SDscan.Split.Bridge.SliceO
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem output_retained (old : SShape.Run) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 old.a)
    (role : region.role ≠ .frames) (address : Addr) (inside : region.Contains address) :
    ReplayRetained old.a address := by
  refine ⟨Or.inl ⟨region,member,inside⟩,?_⟩
  have entryMember : region ∈ entryRegions lexerS3 old.a := by
    rw [SPromote.ShiftedRegions.split]
    exact List.mem_append_left _ member
  have separate := privateFrameRegion_disjoint old.contract entryMember role
  intro offset offsetMember byte byteBound same
  have valid := replay_homes_valid offset offsetMember
  have nowrap : old.a.frames.toNat+25904 ≤ 2^64 := old.entry.frameNoWrap
  have numeric := Lower.add_toNat old.a.frames (offset+byte) (by omega)
  have atFrame : (privateFrameRegion lexerS3 old.a).Contains address := by
    unfold Region.Contains
    rw [same,numeric]
    change old.a.frames.toNat ≤ old.a.frames.toNat+(offset+byte) ∧
      old.a.frames.toNat+(offset+byte) < old.a.frames.toNat+25904
    omega
  rcases separate with first | second <;> unfold Region.Contains at inside atFrame <;> omega

theorem tokens_retained (old : SShape.Run) (byte : Nat) (bound : byte < 16*old.a.tokenCapacity) :
    ReplayRetained old.a (old.a.tokens+BitVec.ofNat 64 byte) := by
  let region : Region := ⟨lexerS3.entry.tokens,.tokens,old.a.tokens,old.a.tokenCapacity*16,4,true⟩
  have member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 old.a := by
    simp [region,SPromote.ShiftedRegions.fixedRegions]
  have entryMember : region ∈ entryRegions lexerS3 old.a := by
    rw [SPromote.ShiftedRegions.split]
    exact List.mem_append_left _ member
  exact output_retained old region member (by change BufferRole.tokens ≠ .frames; decide) _
    (Hoare.CoreRules.region_offset_contains region (old.contract.2.2.2.2.2.2.1 region entryMember).1 byte
      (by dsimp [region]; omega))

theorem refusals_retained (old : SShape.Run) (byte : Nat) (bound : byte < 240) :
    ReplayRetained old.a (old.a.refusals+BitVec.ofNat 64 byte) := by
  let region : Region := ⟨lexerS3.entry.refusals,.refusals,old.a.refusals,240,4,true⟩
  have member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 old.a := by
    simp [region,SPromote.ShiftedRegions.fixedRegions]
  have entryMember : region ∈ entryRegions lexerS3 old.a := by
    rw [SPromote.ShiftedRegions.split]
    exact List.mem_append_left _ member
  exact output_retained old region member (by change BufferRole.refusals ≠ .frames; decide) _
    (Hoare.CoreRules.region_offset_contains region (old.contract.2.2.2.2.2.2.1 region entryMember).1 byte bound)

theorem exit_home_absent (offset : Nat) : ¬ ReplayHomeLive replayExit offset := by
  intro needed
  change replayExit.testBit (64+replayData.homes.findIdx (· == offset)) = true at needed
  rw [replayExit,keyBits_bit] at needed
  have member := List.contains_iff_mem.mp needed
  simp only [List.mem_append,List.mem_map,List.mem_range] at member
  rcases member with fixed | ⟨i,hi,equal⟩
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at fixed
    rcases fixed with h | h | h | h | h <;> omega
  · omega

structure TerminalResult (c : IdentifierContext) (number : Nat) (instruction : Instr)
    (source target : FragmentV1Machine.State) : Prop where
  decoded : Arm64.decode (target.machine.mem.readLE target.machine.pc 4) = some instruction
  inCode : CodePC (after 1).words (after 1).codeBitmap target.entry.input.imageBase target.machine.pc
  safe : ∀ event ∈ Lower.accesses instruction target.machine, AccessAllowed target event
  runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) (Word.exec instruction target)
  pc : (Word.exec instruction source).machine.pc = (Word.exec instruction target).machine.pc
  final : IdentifierExit c (Word.exec instruction target)

theorem terminal_step (c : IdentifierContext) (slots : List Nat) (head : List Instr) (instruction : Instr)
    (split : c.old.shaped = head++[instruction]) (number : Nat) (bound : number < 4669)
    (facts : ReplayFacts number)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (boundary : OriginReplayBoundary c.old number (Word.execute head c.old.target))
    (target : FragmentV1Machine.State) (related : IdentifierRelated c slots head target)
    (live : ReplayLive (replayRow number).live (Word.execute head c.old.target).machine target.machine)
    (memory : ReplayMemory c.old.a (replayRow number).live (Word.execute head c.old.target) target) :
    TerminalResult c number instruction (Word.execute head c.old.target) target := by
  obtain ⟨actualReturn,context⟩ := last_is_return c.old head instruction split number boundary
  subst instruction
  have current := origin_replay_current c.old head [] (.branchReg 30 true) split number boundary
  have actual := current.2.2.1.symm
  have empty : (replayRow number).next = [] := by
    have edges := facts.edges
    rw [replayNext,ite_eq_right helper,ite_eq_right inlineSite,actual,context,List.reverse_nil] at edges
    exact List.map_eq_nil_iff.mp edges
  have exitLive := replay_return_exit_live number bound facts empty helper inlineSite actual _ target.machine live
  have exitMemory : ReplayMemory c.old.a replayExit
      (Word.exec (.branchReg 30 true) (Word.execute head c.old.target)) (Word.exec (.branchReg 30 true) target) :=
    replay_memory_nonstoring c.old.a (replayRow number).live replayExit _ target [.branchReg 30 true] [.branchReg 30 true]
      memory (by intro candidate member; rw [List.mem_singleton.mp member]; rfl)
      (by intro candidate member; rw [List.mem_singleton.mp member]; rfl) (by intro offset _ needed; exact False.elim (exit_home_absent offset needed))
  have finalEq : Word.execute c.old.shaped c.old.target = Word.exec (.branchReg 30 true) (Word.execute head c.old.target) := by
    rw [split,Word.execute_append]
    rfl
  have scope := replay_regular_scope number bound helper inlineSite
  have pc : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*(replayRow number).index) := by
    rw [←related.pc,current.2.2.2,input_base c slots head target related]
  have fetched := replay_regular_fetch (replayRow number).index facts.indexBound scope.1 scope.2 target related.runtime pc
  rw [actual] at fetched
  have safe : ∀ event ∈ Lower.accesses (.branchReg 30 true) target.machine, AccessAllowed target event := by
    intro event member
    contradiction
  have nextPC := replay_pc_agree (.branchReg 30 true) _ rfl _ target.machine
    (replay_static_inputs number facts _ _ helper inlineSite actual rfl rfl _ target.machine live) related.stack related.pc
  refine ⟨fetched.1,fetched.2,safe,related.runtime.after _ safe,nextPC,?_⟩
  refine ⟨?_,?_,?_,?_⟩
  · rw [finalEq]
    exact exitLive
  · rw [finalEq]
    exact exitMemory
  · intro byte byteBound
    rw [finalEq]
    exact exitMemory.retained _ (tokens_retained c.old byte byteBound)
  · intro byte byteBound
    rw [finalEq]
    exact exitMemory.retained _ (refusals_retained c.old byte byteBound)

end SDscan.Split.Bridge.SliceO
