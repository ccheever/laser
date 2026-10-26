import S4Homes.R4.SyntaxContext

/-!
[inferred] Assemble the exact nozero preparation prefix and body node from
successful configured compilation. All resolver/layout facts come from the
actual emitter, and all instruction semantics remain S3's shared recipes.
-- @ref LLP 0002.003#118-s4-the-route — discharge the compiler-to-ingress link.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false

theorem ingress_syntax (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image) :
    Nonempty (EntrySyntax p candidate image) := by
  have h := static_of_compiled p candidate image compiled
  have shape := (compiled_shape p candidate image compiled).1
  obtain ⟨resolvedSyntax⟩ := Syntax.compiled_resolution p candidate image compiled
  obtain ⟨ctx,homes,hopt,hp,ha,hfn,hname,hframe,hframeName,hfind,htypes,hlocations,hparams,hn,hc⟩ :=
    Syntax.static_entry_context p candidate image h resolvedSyntax shape
  obtain ⟨root,head,tail,hroot,hhead,htail,hsymbolic⟩ :=
    Syntax.root_parts p candidate resolvedSyntax.symbolic resolvedSyntax.lowered
  have same : root = ctx.fn := Except.ok.inj (hroot.symm.trans hfn)
  subst root
  have hframeFound : ctx.allocation.frames.find? (·.function == ctx.fn.name) = some ctx.frame := by
    simpa only [ha] using hfind
  have htypes' : staticFrame ctx.program ctx.fn = .ok ctx.types := by simpa only [hp] using htypes
  have hname' : ctx.fn.name = ctx.program.entry.function := by simpa only [hp] using hname
  have hhead' : lowerFunctionState nozeroWide ctx.program ctx.allocation ctx.fn 0 = .ok head := by
    simpa only [hp,ha] using hhead
  have hext := Syntax.prepared_function_root ctx hopt (preparationCode homes) head
    hframeFound htypes' hlocations hname' (Syntax.preparation_recipe homes hparams hn hc) hhead'
  obtain ⟨⟨rest,hitems⟩,hnode⟩ := Syntax.prepared_root_parts ctx (preparationCode homes) head hext
  have hsymbolicItems : ∃ suffix_, resolvedSyntax.symbolic.items = [.label (functionLabel ctx.fn.name)] ++
      (preparationCode homes).map Item.instruction ++ .label "L0"::suffix_ := by
    rw [← hsymbolic]
    refine ⟨rest++tail.items, ?_⟩
    simp only [appendFunction,hitems,List.append_assoc,List.cons_append]
  have hsymbolicNode : Syntax.rootNode ctx ∈ resolvedSyntax.symbolic.nodes := by
    rw [← hsymbolic]
    apply List.mem_append_left
    simpa only [List.mem_reverse] using hnode
  obtain ⟨suffix_,node,hprefix,hm,hf,hpath,hs,hstart⟩ :=
    Syntax.resolved_entry_prefix ctx p candidate image resolvedSyntax (preparationCode homes)
      hsymbolicItems hsymbolicNode
  exact ⟨{
    ctx := Syntax.metadata ctx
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
end Validator.Lower.FragmentV1.S4Homes.R4
