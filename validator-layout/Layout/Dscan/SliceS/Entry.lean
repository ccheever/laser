import Layout.Dscan.Slices
import SClean.PoolEntry

/-! [inferred] The fixed-region equality in Pairing determines every ordinary
source descriptor and entry scalar. Only the image and threshold pool move.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — relate the actual source entries before replaying their common IR.
-/
namespace Layout.Dscan.SliceS
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure OrdinaryEqual (a b : EntryInput) : Prop where
  source : a.source = b.source
  tokens : a.tokens = b.tokens
  refusals : a.refusals = b.refusals
  scratch : a.scratch = b.scratch
  frames : a.frames = b.frames
  n : a.n = b.n
  capacity : a.tokenCapacity = b.tokenCapacity

theorem ordinary_equal {a b : EntryInput}
    (same : SPromote.ShiftedRegions.fixedRegions lexerS3 a =
      SPromote.ShiftedRegions.fixedRegions lexerS3 b) : OrdinaryEqual a b := by
  have row0 := congrArg (fun rows : List Region => rows[0]?) same
  have row1 := congrArg (fun rows : List Region => rows[1]?) same
  have row2 := congrArg (fun rows : List Region => rows[2]?) same
  have row3 := congrArg (fun rows : List Region => rows[3]?) same
  have row5 := congrArg (fun rows : List Region => rows[5]?) same
  simp only [SPromote.ShiftedRegions.fixedRegions,
    List.getElem?_cons_zero,List.getElem?_cons_succ] at row0 row1 row2 row3 row5
  have source := congrArg Region.base (Option.some.inj row0)
  have tokens := congrArg Region.base (Option.some.inj row1)
  have refusals := congrArg Region.base (Option.some.inj row2)
  have scratch := congrArg Region.base (Option.some.inj row3)
  have frames := congrArg Region.base (Option.some.inj row5)
  have length := congrArg Region.bytes (Option.some.inj row0)
  have capacity := congrArg Region.bytes (Option.some.inj row1)
  refine ⟨source,tokens,refusals,scratch,frames,?_,?_⟩
  · change a.n+lexerS3.entry.paddingBytes = b.n+lexerS3.entry.paddingBytes at length
    omega
  · change a.tokenCapacity*16 = b.tokenCapacity*16 at capacity
    omega

theorem paired_pools {c : Candidate} {e : Entry c} (p : Pairing e)
    (checked : check c = true) :
    poolRegions lexerS3 p.a = [⟨"$threshold",.constant,p.policy.oldPool,309,1,false⟩] ∧
    poolRegions lexerS3 e.a = [⟨"$threshold",.constant,p.policy.newPool,309,1,false⟩] := by
  have oldCode : c.map.oldCodeWords = 4423 := by
    simp only [check,Bool.and_eq_true,beq_iff_eq] at checked
    exact checked.1.1.1
  constructor
  · unfold poolRegions
    rw [p.artifact.pools,p.oldPool]
    rfl
  · unfold poolRegions
    rw [e.artifact.pools,p.newPool]
    change lexerS3.constants.filterMap (fun pool =>
      ((oldImage.toArtifact.poolOffsets.map (fun off =>
        (⟨off.name,e.a.imageBase+BitVec.ofNat 64
          (4*c.map.newCodeWords+(off.offset-4*c.map.oldCodeWords))⟩ : PoolPlacement))).find?
          (·.name == pool.name)).map (fun place =>
            (⟨pool.name,.constant,place.base,pool.bytes.length,pool.alignment,false⟩ : Region))) = _
    rw [oldCode]
    rfl

theorem public_fixed (a : EntryInput) (address : Addr)
    (visible : SClean.RegionMemory.Public lexerS3 a address) : FixedByte a address := by
  obtain ⟨region,member,nonconstant,inside⟩ := visible
  rw [SPromote.ShiftedRegions.split] at member
  rcases List.mem_append.mp member with fixed | special
  · exact ⟨region,fixed,inside⟩
  · rcases List.mem_cons.mp special with rfl | pool
    · exact False.elim (nonconstant rfl)
    · exact False.elim (nonconstant (SClean.InitialGhost.pool_constant lexerS3 a region pool))

theorem source_bytes {c : Candidate} {e : Entry c} (p : Pairing e)
    (address : Addr) (fixed : FixedByte p.a address) : p.memory address = e.memory address := by
  obtain ⟨region,member,inside⟩ := fixed
  have oldMember : region ∈ entryRegions lexerS3 p.a := by
    rw [SPromote.ShiftedRegions.split]
    exact List.mem_append_left _ member
  have newMember : region ∈ entryRegions lexerS3 e.a := by
    rw [SPromote.ShiftedRegions.split,←p.fixed]
    exact List.mem_append_left _ member
  exact (p.machine.1 region oldMember address inside).symm.trans
    ((p.bytes address ⟨region,member,inside⟩).trans
      (e.machine.1 region newMember address inside))

theorem entry_buffers {c : Candidate} {e : Entry c} (p : Pairing e)
    (checked : check c = true) :
    (entryBuffers lexerS3 p.a).map (SClean.PoolExpressions.buffer (fun _ => p.policy.newPool)) =
      entryBuffers lexerS3 e.a := by
  have ordinary := ordinary_equal p.fixed
  obtain ⟨sourcePools,targetPools⟩ := paired_pools p checked
  simp only [entryBuffers,sourcePools,targetPools,List.map_append,List.map_cons,List.map_nil,
    SClean.PoolExpressions.buffer,ordinary.source,ordinary.tokens,ordinary.refusals,
    ordinary.scratch,ordinary.frames,ordinary.n,ordinary.capacity]
  rfl

theorem entry_config {c : Candidate} {e : Entry c} (p : Pairing e)
    (checked : check c = true) :
    SClean.PoolConfig.config (fun _ => p.policy.newPool) e.memory
      (entryInitialized lexerS3 e.a) [] (Lexer.RootSplit.Init.config p.a p.memory) =
      Lexer.RootSplit.Init.config e.a e.memory := by
  have ordinary := ordinary_equal p.fixed
  unfold Lexer.RootSplit.Init.config Lexer.RootSplit.Init.frame SClean.PoolConfig.config
    SClean.PoolExpressions.frame
  rw [entry_buffers p checked]
  simp only [Lexer.RootSplit.Init.state,SClean.PoolFrames.heap,ordinary.n,ordinary.capacity,
    List.map_nil]

end Layout.Dscan.SliceS
