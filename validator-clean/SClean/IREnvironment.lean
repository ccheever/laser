import SClean.IRLaneRows

/-! [inferred] Package the actual entry metadata used throughout IR replay.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep immutable caller facts distinct from mutable heap invariants.
-/
namespace SClean.IREnvironment
open Validator Showcase.FragmentV1 Lower.FragmentV1

abbrev Origins (a : EntryInput) (c : Config) : Prop :=
  BufferDescriptors.ConfigShapes (fun descriptor => ∃ original ∈ entryBuffers lexerS3 a, descriptor = BufferDescriptors.shape original) c

structure Facts (a b : EntryInput) (sourcePool targetPool : Addr) (sourceMemory targetMemory : Mem) : Prop where
  program : ProgramContract lexerS3
  sourceContract : InputContract lexerS3 a sourceMemory
  targetContract : InputContract lexerS3 b targetMemory
  same : SPromote.ShiftedRegions.fixedRegions lexerS3 a = SPromote.ShiftedRegions.fixedRegions lexerS3 b
  sourcePools : poolRegions lexerS3 a = [⟨"$threshold",.constant,sourcePool,309,1,false⟩]
  targetPools : poolRegions lexerS3 b = [⟨"$threshold",.constant,targetPool,309,1,false⟩]

end SClean.IREnvironment
