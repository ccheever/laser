import S4Homes.R4.CompilerFacts
import S4Homes.R4.Runtime
import Validator.Lower.FragmentV1.Simulation.Boundary.EntryState

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/EntrySyntax.lean`; S3 source stays unchanged.
[inferred] S4 keeps S3's physical ingress recipes and entry-home lookups.
Only the nonparameter zeroing block is removed. The syntax witness has no
execution, initialization or source-completion premise.
-- @ref LLP 0002.003#118-s4-the-route — remove eager initialization at raw ingress.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false

structure Static (p : Program) (candidate : AllocationCandidate) (image : Image) : Prop where
  valid : p.validate = .ok ()
  allocationIdentity : image.allocation = candidate
  allocation : AllocationValid p image.allocation
  placement : ImagePlacement p image
  noLanes : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false

theorem static_of_compiled (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image) :
    Static p candidate image := by
  obtain ⟨valid, checked, allocation, placement⟩ := (placementSound nozeroWide).1 _ _ _ compiled
  refine ⟨valid, allocation, ?_, placement, (compiled_shape p candidate image compiled).2⟩
  rw [allocation]
  exact checkerSound nozeroWide _ _ checked

/-- S3 argument capture and descriptors, followed directly by parameter reloads. -/
def preparationCode {ctx : Certificate.Context} (homes : EntryHomes ctx) : List Arm64.Instr :=
  homes.ingressCode ++
    reload (reloadHomeSlots ctx.frame homes.logicalLength ++ reloadHomeSlots ctx.frame homes.tokenCapacity)

structure EntrySyntax (p : Program) (candidate : AllocationCandidate) (image : Image) where
  ctx : Certificate.Context
  homes : EntryHomes ctx
  program : ctx.program = p
  allocation : ctx.allocation = candidate
  root : p.function p.entry.function = .ok ctx.fn
  rootName : ctx.fn.name = p.entry.function
  frameMember : ctx.frame ∈ image.allocation.frames
  frameName : ctx.frame.function = ctx.fn.name
  frameFound : candidate.frames.find? (·.function == ctx.fn.name) = some ctx.frame
  types : staticFrame p ctx.fn = .ok ctx.types
  locations : ctx.locations = ctx.frame.homes.foldl (fun map home => map.insert home.name home) {}
  parameters : ctx.fn.params = [.buffer ⟨ctx.program.entry.source,"u8",false⟩,
    .value ctx.program.entry.logicalLength, .buffer ⟨ctx.program.entry.tokens,"Token",true⟩,
    .value ctx.program.entry.tokenCapacity, .buffer ⟨ctx.program.entry.refusals,"Refusal",true⟩,
    .buffer ⟨ctx.program.entry.levels,"Level",true⟩, .buffer ⟨ctx.program.entry.saved,"Level",true⟩]
  lengthType : homes.logicalLength.ty = .int .w64 .unsigned .size
  capacityType : homes.tokenCapacity.ty = .int .w64 .unsigned .size
  entryOffset : image.entryOffset = 0
  entryShape : EntryShape p
  instructions : ∃ rest, image.intentions = preparationCode homes ++ rest
  node : NodeBoundary
  nodeMember : node ∈ image.nodes
  nodeFunction : node.function = ctx.fn.name
  nodePath : node.path = []
  nodeSource : node.source = .statement ctx.fn.body
  nodeStart : node.code.startByte = 4*(preparationCode homes).length

#print axioms static_of_compiled
end Validator.Lower.FragmentV1.S4Homes.R4
