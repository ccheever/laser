import S4Homes.Recipe.R4.Context
import S4Homes.Recipe.Ingress

/-!
[observed] Ports the matching proved `S4Homes/R4/IngressSyntax.lean` row.
[inferred] Only configured builders and expression slices vary; primitive
syntax laws, the defined-only home relation and runtime recipes are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved homes row to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
open R4 (EntrySyntax preparationCode)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem ingress_syntax (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image) :
    Nonempty (EntrySyntax p candidate image) := by
  have h := boundary_static atomicWide p candidate image compiled
  have shape := (CompilerFacts.compiled_shape p candidate image compiled).1
  obtain ⟨resolvedSyntax⟩ := compiled_resolution p candidate image compiled
  obtain ⟨ctx,homes,hopt,hp,ha,hfn,hname,hframe,hframeName,hfind,htypes,hlocations,hparams,hn,hc⟩ :=
    static_entry_context p candidate image h resolvedSyntax shape
  obtain ⟨root,head,tail,hroot,hhead,htail,hsymbolic⟩ :=
    root_parts p candidate resolvedSyntax.symbolic resolvedSyntax.lowered
  have same : root = ctx.fn := Except.ok.inj (hroot.symm.trans hfn)
  subst root
  have hframeFound : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame := by
    simpa only [ha] using hfind
  have htypes' : staticFrame ctx.program ctx.fn = .ok ctx.types := by simpa only [hp] using htypes
  have hname' : ctx.fn.name = ctx.program.entry.function := by simpa only [hp] using hname
  have hhead' : recipeFunctionState atomicWide ctx.program ctx.allocation ctx.fn 0 = .ok head := by
    simpa only [hp,ha] using hhead
  have hext := prepared_function_root ctx hopt (preparationCode homes) head
    hframeFound htypes' hlocations hname' (preparation_recipe homes hparams hn hc) hhead'
  obtain ⟨⟨rest,hitems⟩,hnode⟩ := prepared_root_parts ctx (preparationCode homes) head hext
  have hsymbolicItems : ∃ suffix_, resolvedSyntax.symbolic.items = [.label (functionLabel ctx.fn.name)] ++
      (preparationCode homes).map Item.instruction ++ .label "L0"::suffix_ := by
    rw [← hsymbolic]
    refine ⟨rest++tail.items, ?_⟩
    simp only [appendFunction,hitems,List.append_assoc,List.cons_append]
  have hsymbolicNode : rootNode ctx ∈ resolvedSyntax.symbolic.nodes := by
    rw [← hsymbolic]
    apply List.mem_append_left
    simpa only [List.mem_reverse] using hnode
  obtain ⟨suffix_,node,hprefix,hm,hf,hpath,hs,hstart⟩ :=
    resolved_entry_prefix ctx p candidate image resolvedSyntax (preparationCode homes)
      hsymbolicItems hsymbolicNode
  exact ⟨{
    ctx := metadata ctx
    homes := homes
    program := hp
    allocation := ha
    root := hfn
    rootName := hname
    frameMember := hframe
    frameName := hframeName
    frameFound := hfind
    types := htypes
    locations := hlocations
    parameters := hparams
    lengthType := hn
    capacityType := hc
    entryOffset := resolvedSyntax.entry
    entryShape := shape
    instructions := ⟨suffix_,hprefix⟩
    node := node
    nodeMember := hm
    nodeFunction := hf
    nodePath := hpath
    nodeSource := hs
    nodeStart := hstart }⟩

#print axioms ingress_syntax
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
