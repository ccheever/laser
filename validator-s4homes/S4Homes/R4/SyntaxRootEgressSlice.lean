import S4Homes.R4.SyntaxEgress
import S4Homes.R4.SyntaxInstructionSlice

/-!
[observed] Adapts S3's Boundary.RootEgressSlice to R4's root_parts.
[inferred] Resolve the compact egress in the same actual program as the
return expressions, retaining the global return label.
-- @ref LLP 0002.003#118-s4-the-route — preserve the root external return syntax.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc Recipe
open Encode (Item Label)
open Simulation.Boundary (CodeSlice threeOffsets egress)
set_option Elab.async false

theorem root_egress_slice (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : R4.Static p candidate image) (ctx : S4Homes.Context) (good : BuiltContext p candidate ctx)
    (root : p.function p.entry.function = .ok ctx.fn) (name : ctx.fn.name = p.entry.function)
    (r0 r1 r2 : Nat) (results : ctx.frame.results = [r0,r1,r2])
    (symbolic : BuildState) (labels all : Labels) (finish : Nat)
    (hlower : lowerProgram nozeroWide p candidate = .ok symbolic)
    (hg : gatherLabels symbolic.items 0 {} = .ok (labels,finish))
    (hi : resolveItems labels all symbolic.items 0 = .ok image.intentions) :
    ∃ dest, labelOffset labels (returnLabel ctx.fn.name) = .ok dest ∧
      CodeSlice image (egress (threeOffsets (ctx.frame.offset+r0) (ctx.frame.offset+r1)
        (ctx.frame.offset+r2)) (ctx.frame.offset+ctx.frame.savedLink)) dest := by
  obtain ⟨rootFn,head,tail,hroot,hhead,htail,hsymbolic⟩ := root_parts p candidate symbolic hlower
  have rootEq : rootFn = ctx.fn := Except.ok.inj (hroot.symm.trans root)
  subst rootFn
  have symbolicEq : symbolic = appendFunction head tail := hsymbolic.symm
  obtain ⟨hopt,hp,ha,_,hf,ht,hl⟩ := good
  obtain ⟨before,hitems⟩ := root_function_egress ctx r0 r1 r2 results hopt
    (by simpa only [ha] using hf) (by simpa only [hp] using ht) hl
    (by simpa only [hp] using name) head (by simpa only [hp,ha] using hhead)
  let code := egress (threeOffsets (ctx.frame.offset+r0) (ctx.frame.offset+r1)
    (ctx.frame.offset+r2)) (ctx.frame.offset+ctx.frame.savedLink)
  have whole : symbolic.items = before ++ .label (returnLabel ctx.fn.name) :: code.map Item.instruction ++ tail.items := by
    simp only [symbolicEq,appendFunction,hitems,code,List.append_assoc,List.cons_append]
  have hlabel := gather_label_offset before (code.map Item.instruction++tail.items) 0 {} labels
    (returnLabel ctx.fn.name) finish Std.TreeMap.Raw.WF.empty
    (by simpa only [whole,List.append_assoc,List.cons_append] using hg)
  refine ⟨itemBytes before,by simpa only [Nat.zero_add] using hlabel,?_⟩
  have slice := codeSlice_instruction p candidate image h (before++[.label (returnLabel ctx.fn.name)])
    tail.items labels all code (by simpa only [whole,List.append_assoc,List.cons_append,List.nil_append] using hi)
  simpa only [itemBytes_append,itemBytes,Nat.add_zero] using slice

#print axioms root_egress_slice
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
