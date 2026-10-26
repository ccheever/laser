import S4Homes.Recipe.R4.Compiler
import S4Homes.Recipe.R4.Function
import S4Homes.R4.SyntaxResolution

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxResolution.lean` row.
[inferred] Only configured builders and expression slices vary; primitive
syntax laws, the defined-only home relation and runtime recipes are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved homes row to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure ResolvedSyntax (p : Program) (candidate : AllocationCandidate) (image : Image) where
  symbolic : BuildState
  lowered : S4Homes.recipeProgram atomicWide p candidate = .ok symbolic
  labels : Labels
  finish : Nat
  all : Labels
  gathered : gatherLabels symbolic.items 0 {} = .ok (labels,finish)
  pooled : withPools labels image.poolOffsets = .ok all
  instructions : resolveItems labels all symbolic.items 0 = .ok image.intentions
  nodes : symbolic.nodes.mapM (resolveNode labels) = .ok image.nodes
  calls : symbolic.calls.mapM (resolveCall labels) = .ok image.calls
  entry : image.entryOffset = 0

theorem compiled_resolution (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image) :
    Nonempty (ResolvedSyntax p candidate image) := by
  obtain ⟨symbolic,resolved,lowered,resolution,entry,instructions,nodes,calls,pools,hp,offsets⟩ :=
    compiled_parts p candidate image compiled
  unfold resolveSymbolic at resolution
  obtain ⟨⟨labels,finish⟩,gathered,resolution⟩ := bind_ok _ _ _ resolution
  obtain ⟨actualPools,placed,resolution⟩ := bind_ok _ _ _ resolution
  obtain ⟨all,pooled,resolution⟩ := bind_ok _ _ _ resolution
  obtain ⟨actualInstructions,ins,resolution⟩ := bind_ok _ _ _ resolution
  obtain ⟨actualNodes,ns,resolution⟩ := bind_ok _ _ _ resolution
  obtain ⟨actualCalls,cs,resolution⟩ := bind_ok _ _ _ resolution
  have same := Except.ok.inj resolution
  subst resolved
  dsimp only at instructions nodes calls hp
  have extent : finish = 4*actualInstructions.length := by
    have total := (gather_properties symbolic.items 0 {} labels finish Std.TreeMap.Raw.WF.empty gathered).2.1
    rw [Nat.zero_add,resolveItems_size labels all symbolic.items 0 actualInstructions ins] at total
    exact total
  rw [extent] at placed
  have samePools : actualPools = pools := Except.ok.inj (placed.symm.trans hp)
  subst actualPools
  refine ⟨⟨symbolic,lowered,labels,finish,all,gathered,?_,?_,?_,?_,entry⟩⟩
  · simpa only [offsets] using pooled
  · simpa only [instructions] using ins
  · simpa only [nodes] using ns
  · simpa only [calls] using cs

theorem resolved_entry_prefix (ctx : S4Homes.Context) (p : Program) (candidate : AllocationCandidate)
    (image : Image) (resolvedSyntax : ResolvedSyntax p candidate image) (code : List Arm64.Instr)
    (hitems : ∃ rest, resolvedSyntax.symbolic.items = [.label (functionLabel ctx.fn.name)] ++
      code.map Item.instruction ++ .label "L0" :: rest)
    (hnode : rootNode ctx ∈ resolvedSyntax.symbolic.nodes) :
    ∃ rest node, image.intentions = code++rest ∧ node ∈ image.nodes ∧
      node.function = ctx.fn.name ∧ node.path = [] ∧ node.source = .statement ctx.fn.body ∧
      node.code.startByte = 4*code.length := by
  obtain ⟨rest,hitems⟩ := hitems
  have hg := resolvedSyntax.gathered
  have hi := resolvedSyntax.instructions
  have hlabel : labelOffset resolvedSyntax.labels "L0" = .ok (4*code.length) := by
    rw [hitems] at hg
    have hl := gather_label_offset ([.label (functionLabel ctx.fn.name)] ++ code.map Item.instruction)
      rest 0 {} resolvedSyntax.labels "L0" resolvedSyntax.finish Std.TreeMap.Raw.WF.empty hg
    simpa only [List.singleton_append,itemBytes,itemBytes_instructionItems,Nat.zero_add] using hl
  rw [hitems] at hi
  simp only [List.singleton_append, resolveItems, resolveItem, bind, Except.bind] at hi
  obtain ⟨instructions,_,hprefix⟩ := resolve_instruction_prefix resolvedSyntax.labels resolvedSyntax.all code (.label "L0"::rest) 0 _ hi
  obtain ⟨node,hm,hr⟩ := Simulation.Boundary.mapM_source_member _ _ _ resolvedSyntax.nodes _ hnode
  obtain ⟨hf,hpath,hsource,start,hs,hstart⟩ := resolveNode_properties resolvedSyntax.labels (rootNode ctx) node hr
  have he : start = 4*code.length := Except.ok.inj (hs.symm.trans hlabel)
  exact ⟨instructions,node,hprefix,hm,hf,hpath,hsource,hstart.trans he⟩

#print axioms compiled_resolution
#print axioms resolved_entry_prefix
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
