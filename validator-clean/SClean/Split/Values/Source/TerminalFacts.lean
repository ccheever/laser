/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/TerminalFacts.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.EntryScope
import SPromote.PointerSound

/-!
[inferred] Checked source-terminal metadata. The 22-word root suffix has
only frame copies, a branch to the next word, and the final external RET.
-- @ref LLP 0002.003#118-s4-the-route — retain literal control and LR origins for scoped source termination.
-/
namespace SClean.Split.Values.Source.TerminalFacts
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def origin (index : Nat) : Pointers.Facts :=
  ⟨0,index,true,(Links.atRow 0 index).known⟩

def nextCheck (index : Nat) : Bool :=
  let instruction := Context.sourceInstruction index
  EntryScope.free instruction &&
  match Pointers.classify (Abstract.atIndex index) instruction with
  | none => false
  | some rule => rule.check (Abstract.atIndex index) instruction &&
    (match rule with
      | .copy operation => decide operation.baseSafe
      | .control => decide (instruction = .branch false 4)
      | _ => false) &&
    (origin (index+1)).known.all (fun pair => rule.after (origin index) pair.1 == some pair.2)

theorem next_checked : (List.range 21).all (fun offset => nextCheck (1578+offset)) = true := by decide +kernel

theorem last_code : Context.sourceInstruction 1599 = .branchReg 30 true := by decide +kernel
theorem last_origin : Abstract.lookup 30 (Links.atRow 0 1599).known = some 0 := by decide +kernel
theorem initial_origin : (Links.atRow 0 1578).known = [(120232,0)] := by decide +kernel

def nodesCheck : Bool := SInline.inlineRecipeImage.nodes.all (fun node =>
  if node.function == "lex_spans" then
    match node.source with
    | .statement (.ret expressions) => if expressions.length == 3 then decide (node.code.startByte = 6312) else true
    | _ => true
  else true)

theorem nodes_checked : nodesCheck = true := by decide +kernel

def framesCheck : Bool := SInline.inlineRecipeImage.allocation.frames.all (fun frame =>
  if frame.function == "lex_spans" then decide (frame.offset+frame.savedLink = 20232) else true)

theorem frames_checked : framesCheck = true := by decide +kernel

#print axioms next_checked
end SClean.Split.Values.Source.TerminalFacts
