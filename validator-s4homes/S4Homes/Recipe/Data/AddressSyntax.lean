import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Access
import S4Homes.Recipe.Data.Resolver
import Validator.Lower.FragmentV1.Fields

/-!
[observed] Syntax port of `S4Homes/R3/Data/AddressSyntax.lean` to the atomic recipe builder.

[inferred] Scalar addressing has an instruction prefix/suffix and one base
recipe: a descriptor load or a pool ADR resolved at its actual image PC.
-- @ref LLP 0002.003#34-producers — keep pool ADR resolution and descriptor loads in the exact recipeStatement slice.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def SymbolicCode (action : Build Unit) (items : List Encode.Item) : Prop :=
  ∀ input, action.run input = .ok ((), {input with items := items.reverse ++ input.items})

theorem symbolic_action {action : Build Unit} {code : List Arm64.Instr} (recipe : ActionCode action code) :
    SymbolicCode action (code.map Encode.Item.instruction) := by
  intro input
  simpa only [List.map_reverse] using recipe input

theorem symbolic_emit (item : Encode.Item) : SymbolicCode (emit item) [item] := by intro input; rfl

theorem symbolic_sequence {first second : Build Unit} {xs ys : List Encode.Item}
    (left : SymbolicCode first xs) (right : SymbolicCode second ys) :
    SymbolicCode (do first; second) (xs++ys) := by
  intro input
  rw [StateT.run_bind, left]
  change second.run _ = _
  rw [right]
  simp only [List.reverse_append, List.append_assoc]

def addressPrefix (layout : Layout) : List Arm64.Instr :=
  compactConstant 1 (BitVec.ofNat 64 layout.stride) ++ [mul 0 0 1]

def addressSuffix (field : Field) : List Arm64.Instr := [add 0 1 0] ++ fieldOffsetCode field.offset

theorem offset_recipe (field : Field) :
    ActionCode (do if field.offset != 0 then
      FragmentV1Alloc.constant 2 (BitVec.ofNat 64 field.offset)
      FragmentV1Alloc.addReg 0 0 2) (fieldOffsetCode field.offset) := by
  unfold fieldOffsetCode
  split
  · exact action_sequence _ _ _ _ (action_constant 2 _) (action_instruction _)
  · exact action_pure

theorem address_symbolic {ctx : Context} {name : Name} {layout : Layout} {field : Field} {baseItems : List Encode.Item}
    (base : SymbolicCode (bufferPart ctx name false 1) baseItems) :
    SymbolicCode (fieldAddress ctx name layout field)
      ((addressPrefix layout).map Encode.Item.instruction ++ baseItems ++ (addressSuffix field).map Encode.Item.instruction) := by
  unfold fieldAddress addressPrefix addressSuffix
  have code := symbolic_sequence (symbolic_action (action_constant 1 (BitVec.ofNat 64 layout.stride)))
    (symbolic_sequence (symbolic_action (action_instruction (mul 0 0 1)))
      (symbolic_sequence base (symbolic_sequence (symbolic_action (action_instruction (add 0 1 0)))
        (symbolic_action (offset_recipe field)))))
  simpa only [List.map_append, List.map_cons, List.map_nil, List.append_assoc, List.singleton_append,
    FragmentV1Alloc.addReg, Validator.Lower.FragmentV1.Recipe.add, Validator.Lower.FragmentV1.Recipe.mul, bind_assoc, List.nil_append, List.cons_append,
    show reg (0 : Fin 31) = (0 : Arm64.Reg) by rfl,
    show reg (1 : Fin 31) = (1 : Arm64.Reg) by rfl] using code

theorem descriptor_symbolic (ctx : Context) (name : Name) (home : DescriptorHome)
    (privateName : (name == ctx.program.entry.frameArea) = false)
    (pool : ctx.program.constants.find? (·.name == name) = none)
    (selected : descriptor ctx.frame name = .ok home) :
    SymbolicCode (bufferPart ctx name false 1)
      ((compactMemoryAt true .x 1 6 (ctx.frame.offset+home.baseOffset)).map Encode.Item.instruction) := by
  unfold bufferPart
  simp only [privateName, Bool.false_eq_true, ite_false, pool, selected]
  exact symbolic_action (action_memoryAt true .x 1 6 _)

theorem pool_symbolic (ctx : Context) (name : Name) (pool : Constant)
    (privateName : (name == ctx.program.entry.frameArea) = false)
    (selected : ctx.program.constants.find? (·.name == name) = some pool) :
    SymbolicCode (bufferPart ctx name false 1) [.adr 1 pool.name] := by
  unfold bufferPart
  simp only [privateName, Bool.false_eq_true, ite_false, selected]
  exact symbolic_emit _

theorem symbolic_items {action : Build Unit} {items : List Encode.Item}
    (recipe : SymbolicCode action items) {input output : BuildState}
    (run : action.run input = .ok ((), output)) : output.items.reverse = input.items.reverse++items := by
  rw [recipe] at run
  have same := congrArg Prod.snd (Except.ok.inj run)
  dsimp only at same
  rw [← same]
  simp only [List.reverse_append, List.reverse_reverse]

theorem codeSlice_of_resolved_stream {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) (stream : Stream image) (before after items : List Encode.Item)
    (code : List Arm64.Instr) (whole : stream.symbolic.items = before++items++after)
    (resolved : resolveItems stream.labels stream.allLabels items (itemBytes before) = .ok code) :
    CodeSlice image code (itemBytes before) := by
  have resolution : resolveItems stream.labels stream.allLabels (before++(items++after)) 0 = .ok image.intentions := by
    simpa only [whole, List.append_assoc] using stream.instructions
  obtain ⟨first, rest, hf, hr, shape⟩ := resolveItems_split resolution
  obtain ⟨middle, last, hm, hl, parts⟩ := resolveItems_split hr
  have hm : resolveItems stream.labels stream.allLabels items (itemBytes before) = .ok middle := by simpa only [Nat.zero_add] using hm
  have middleEq : middle = code := Except.ok.inj (hm.symm.trans resolved)
  subst middle
  have firstLength := resolveItems_length before 0 stream.labels stream.allLabels first hf
  have all : image.intentions = first++(code++last) := shape.trans (congrArg (first++·) parts)
  refine ⟨?_, ?_, ?_⟩
  · rw [firstLength]; omega
  · rw [firstLength, static.placement.2.1, all, List.length_append, List.length_append]; omega
  · rw [firstLength, all]
    simp only [Nat.mul_div_cancel_left _ (by decide : 0 < 4), List.drop_left, List.take_left]

theorem resolve_adr (labels all : Labels) (pc : Nat) (name : Encode.Label) (offset : Nat)
    (lookup : all.get? name = some offset) :
    resolveItems labels all [.adr 1 name] pc = .ok [.adr false 1 (BitVec.ofInt 64 ((offset : Int)-pc))] := by
  simp [resolveItems, resolveItem, relativeLabel, labelOffset, requireSome,
    Std.TreeMap.Raw.get?_eq_getElem?] at lookup ⊢
  simp [lookup, bind, Except.bind, Functor.map, Except.map]

#print axioms address_symbolic
#print axioms codeSlice_of_resolved_stream
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
