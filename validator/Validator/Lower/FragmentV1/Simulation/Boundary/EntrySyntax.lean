import Validator.Lower.FragmentV1.Simulation.Boundary.ResolvedEntry

/-!
[inferred] Static entry evidence extracted from the shared certificate. It
contains only allocation, builder, instruction-prefix and node facts. Raw
entry execution and StateRel remain separate obligations.
-- @ref LLP 0002.003#34-producers — establish the exact syntactic ingress from Static alone.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Certificate Recipe
set_option Elab.async false

structure EntrySyntax (p : Program) (candidate : AllocationCandidate) (image : Image) where
  ctx : Context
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
  instructions : ∃ rest, image.intentions = preparationCode homes ++ rest
  node : NodeBoundary
  nodeMember : node ∈ image.nodes
  nodeFunction : node.function = ctx.fn.name
  nodePath : node.path = []
  nodeSource : node.source = .statement ctx.fn.body
  nodeStart : node.code.startByte = 4*(preparationCode homes).length

theorem static_entry_syntax (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) : Nonempty (EntrySyntax p candidate image) := by
  obtain ⟨ctx,homes,hp,ha,hfn,hname,hframe,hframeName,hfind,htypes,hlocations,hparams,hn,hc⟩ :=
    static_entry_context p candidate image h
  obtain ⟨root,head,tail,spec,hroot,hhead,_,hresolve,_,hinstructions,hnodes,_⟩ :=
    static_parts p candidate image h
  have he : root = ctx.fn := Except.ok.inj (hroot.symm.trans hfn)
  subst root
  have hframeFound : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame := by
    simpa only [ha] using hfind
  have htypes' : staticFrame ctx.program ctx.fn = .ok ctx.types := by simpa only [hp] using htypes
  have hname' : ctx.fn.name = ctx.program.entry.function := by simpa only [hp] using hname
  have hhead' : lowerFunctionState ctx.program ctx.allocation ctx.fn 0 = .ok head := by
    simpa only [hp,ha] using hhead
  have hext := prepared_function_root ctx (preparationCode homes) head hframeFound htypes' hlocations hname'
    (preparation_recipe homes hparams hn hc) hhead'
  obtain ⟨⟨rest,hitems⟩,hnode⟩ := prepared_root_parts ctx (preparationCode homes) head hext
  have hsymbolicItems : ∃ suffix_, (appendFunction head tail).items = [.label (functionLabel ctx.fn.name)] ++
      (preparationCode homes).map Item.instruction ++ .label "L0"::suffix_ := by
    refine ⟨rest++tail.items, ?_⟩
    simp only [appendFunction, hitems, List.append_assoc, List.cons_append]
  have hsymbolicNode : rootNode ctx ∈ (appendFunction head tail).nodes := by
    apply List.mem_append_left
    simpa only [List.mem_reverse] using hnode
  obtain ⟨suffix_,node,hprefix,hm,hf,hpath,hs,hstart⟩ :=
    resolved_entry_prefix ctx _ spec image.poolOffsets (preparationCode homes) hresolve hsymbolicItems hsymbolicNode
  exact ⟨{
    ctx, homes
    program := hp, allocation := ha, root := hfn, rootName := hname
    frameMember := hframe, frameName := hframeName, frameFound := hfind, types := htypes
    locations := hlocations, parameters := hparams, lengthType := hn, capacityType := hc
    instructions := ⟨suffix_,hinstructions.trans hprefix⟩
    node, nodeMember := hnodes.symm ▸ hm, nodeFunction := hf, nodePath := hpath
    nodeSource := hs, nodeStart := hstart }⟩

#print axioms static_entry_syntax
end Validator.Lower.FragmentV1.Simulation.Boundary
