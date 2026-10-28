import SPromote.ContextLookup
import SPromote.PointerChecks

/-!
[inferred] The return-address and pointer-domain certificates share the same
context chunk coordinates. Extract their row checks generically at a reachable
context/PC rather than assuming agreement among parallel literal tables.
-- @ref LLP 0002.003#118-s4-the-route — consume checked LR-origin facts at arbitrary context addresses.
-/
namespace SPromote.PointerRows
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem block_checked (index : Nat) (inside : index < Pointers.blocks.size) : Pointers.blockCheck index = true := by
  have checked := Array.all_eq_true.mp PointerChecks.all_blocks_checked index (by simpa only [Array.size_range] using inside)
  simpa only [Array.getElem_range] using checked

theorem block_sizes (index : Nat) (facts : Array Pointers.Facts) (source : Context.Block)
    (inside : index < Pointers.blocks.size) (factsAt : Pointers.blocks[index]? = some facts)
    (sourceAt : Context.blocks[index]? = some source) : facts.size = source.rows.size := by
  have checked := block_checked index inside
  unfold Pointers.blockCheck at checked
  rw [factsAt,sourceAt] at checked
  simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
  exact checked.1

theorem row_checked (index offset : Nat) (facts : Array Pointers.Facts) (source : Context.Block)
    (row : Context.Row) (instruction : Arm64.Instr) (fact : Pointers.Facts)
    (inside : index < Pointers.blocks.size) (factsAt : Pointers.blocks[index]? = some facts)
    (sourceAt : Context.blocks[index]? = some source)
    (rowAt : source.rows[offset]? = some row) (codeAt : source.code[offset]? = some instruction)
    (factAt : facts[offset]? = some fact) : Pointers.rowCheck fact row instruction = true := by
  have checked := block_checked index inside
  unfold Pointers.blockCheck at checked
  rw [factsAt,sourceAt] at checked
  simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
  obtain ⟨bound,equal⟩ := Array.getElem?_eq_some_iff.mp rowAt
  have entry := Array.all_eq_true.mp checked.2 offset (by simpa only [Array.size_zipIdx] using bound)
  simpa only [Array.getElem_zipIdx,Nat.zero_add,equal,factAt,codeAt] using entry

theorem at_row (context index : Nat) (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop) :
    Pointers.rowCheck (Pointers.atRow context index) (Context.rowAt context index) (Context.sourceInstruction index) = true ∧
      (Pointers.atRow context index).known.all (fun pair => Pointers.allowed pair.1) = true := by
  obtain ⟨blockIndex,offset,source,row,instruction,blockBound,sourceAt,rowAt,codeAt,lookup,keys,valid⟩ :=
    ContextLookup.row_exists context index contextBound lower upper
  have sourceInstruction : instruction = Context.sourceInstruction index := by simpa only [keys.2] using valid.source
  have linkBound : blockIndex < Pointers.blocks.size := by
    rw [PointerFacts.block_count]
    rw [ContextFacts.block_count] at blockBound
    exact blockBound
  let facts := Pointers.blocks[blockIndex]'linkBound
  have factsAt : Pointers.blocks[blockIndex]? = some facts := by simp only [facts,Array.getElem?_eq_getElem linkBound]
  have sizes := block_sizes blockIndex facts source linkBound factsAt sourceAt
  have offsetBound : offset < facts.size := by
    have bound := (Array.getElem?_eq_some_iff.mp rowAt).1
    omega
  let fact := facts[offset]'offsetBound
  have factAt : facts[offset]? = some fact := by simp only [fact,Array.getElem?_eq_getElem offsetBound]
  have shape := ContextLookup.block_shape blockIndex blockBound source sourceAt
  have off : offset < 64 := by
    have bound := (Array.getElem?_eq_some_iff.mp rowAt).1
    rw [shape.2] at bound
    omega
  have coordinate : (Context.frame context).first+index-(Context.frame context).entry = 64*blockIndex+offset := by
    simpa only [keys.1,keys.2,shape.1] using valid.position
  have factLookup : Pointers.atRow context index = fact := by
    unfold Pointers.atRow
    dsimp only
    rw [coordinate]
    have divided : (64*blockIndex+offset)/64 = blockIndex := by omega
    have remainder : (64*blockIndex+offset)%64 = offset := by omega
    rw [divided,remainder,factsAt]
    simp only [Option.getD_some,factAt]
  have rowChecked := row_checked blockIndex offset facts source row instruction fact linkBound factsAt sourceAt rowAt codeAt factAt
  have nameChecked : fact.known.all (fun pair => Pointers.allowed pair.1) = true := by
    have check := rowChecked
    simp only [Pointers.rowCheck,Bool.and_eq_true] at check
    exact check.1.2
  simpa only [factLookup,lookup,sourceInstruction] using And.intro rowChecked nameChecked

#print axioms row_checked
#print axioms at_row
end SPromote.PointerRows
