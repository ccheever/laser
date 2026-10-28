import SPromote.Checked
import SPromote.FrameKeys

/-!
[inferred] Fixed-size chunk keys connect every reachable context address to a
checked row, without re-evaluating its full liveness data at semantic uses.
-- @ref LLP 0002.003#118-s4-the-route — cover arbitrary reachable context addresses with checked rows.
-/
namespace SPromote.ContextLookup
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def totalRows : Nat := 8607

def shapeCheck : Bool :=
  decide (Context.blocks.size = (totalRows+63)/64) &&
  Context.blocks.zipIdx.all (fun (block,index) =>
    decide (block.first = 64*index) && decide (block.rows.size = min 64 (totalRows-64*index))) &&
  Context.frames.all (fun frame => decide (frame.first+(frame.stop-frame.entry) ≤ totalRows))

theorem shape_checked : shapeCheck = true := by decide +kernel

theorem block_shape (index : Nat) (bound : index < Context.blocks.size)
    (block : Context.Block) (found : Context.blocks[index]? = some block) :
    block.first = 64*index ∧ block.rows.size = min 64 (totalRows-64*index) := by
  have checked := shape_checked
  simp only [shapeCheck,Bool.and_eq_true] at checked
  have entry := Array.all_eq_true.mp checked.1.2 index (by simpa only [Array.size_zipIdx] using bound)
  have value := (Array.getElem?_eq_some_iff.mp found).2
  simpa only [Array.getElem_zipIdx,Nat.zero_add,value,Bool.and_eq_true,decide_eq_true_eq] using entry

theorem self_lookup (block : Context.Block) (row : Context.Row) (instruction : Arm64.Instr)
    (index offset : Nat) (bound : index < Context.blocks.size)
    (found : Context.blocks[index]? = some block)
    (rowFound : block.rows[offset]? = some row)
    (valid : Checked.RowValid (block.first+offset) row instruction) :
    Context.rowAt row.context row.index = row := by
  have shape := block_shape index bound block found
  have offsetBound : offset < 64 := by
    have inside := (Array.getElem?_eq_some_iff.mp rowFound).1
    rw [shape.2] at inside
    omega
  have quotient : (64*index+offset)/64 = index := by omega
  have remainder : (64*index+offset)%64 = offset := by omega
  unfold Context.rowAt
  dsimp only
  rw [valid.position,shape.1,quotient,remainder,found]
  simpa only [Option.map_some,Option.getD_some,rowFound]

theorem row_exists (context index : Nat) (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop) :
    ∃ blockIndex offset block row instruction,
      blockIndex < Context.blocks.size ∧ Context.blocks[blockIndex]? = some block ∧
      block.rows[offset]? = some row ∧ block.code[offset]? = some instruction ∧
      Context.rowAt context index = row ∧ (row.context = context ∧ row.index = index) ∧
      Checked.RowValid (block.first+offset) row instruction := by
  have checked := shape_checked
  simp only [shapeCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  have frameBound := Array.all_eq_true.mp checked.2 context contextBound
  have owner : Context.frames[context] = Context.frame context := by
    simp only [Context.frame,Array.getElem?_eq_getElem contextBound,Option.getD_some]
  rw [owner] at frameBound
  have total : (Context.frame context).first+((Context.frame context).stop-(Context.frame context).entry) ≤ totalRows :=
    of_decide_eq_true frameBound
  let position := (Context.frame context).first+index-(Context.frame context).entry
  have positionBound : position < totalRows := by dsimp [position]; omega
  let blockIndex := position/64
  let offset := position%64
  have blockBound : blockIndex < Context.blocks.size := by
    have count := checked.1.1
    dsimp only [blockIndex]
    change position / 64 < Context.blocks.size
    rw [count]
    dsimp only [totalRows] at positionBound ⊢
    omega
  let block := Context.blocks[blockIndex]'blockBound
  have found : Context.blocks[blockIndex]? = some block := by simp only [block,Array.getElem?_eq_getElem blockBound]
  have shape := block_shape blockIndex blockBound block found
  have rowBound : offset < block.rows.size := by
    rw [shape.2]
    dsimp [offset,blockIndex]
    omega
  let row := block.rows[offset]'rowBound
  have rowFound : block.rows[offset]? = some row := by simp only [row,Array.getElem?_eq_getElem rowBound]
  have sizes := Checked.context_block_sizes blockIndex block blockBound found
  have codeBound : offset < block.code.size := by omega
  let instruction := block.code[offset]'codeBound
  have codeFound : block.code[offset]? = some instruction := by simp only [instruction,Array.getElem?_eq_getElem codeBound]
  have valid := Checked.context_row blockIndex offset block row instruction blockBound found rowFound codeFound
  have positionEq : (Context.frame context).first+index-(Context.frame context).entry = block.first+offset := by
    rw [shape.1]
    change position = 64*(position/64)+position%64
    omega
  have keys := FrameKeys.key_unique context row.context index row.index contextBound valid.context
    lower upper valid.lower valid.upper (positionEq.trans valid.position.symm)
  refine ⟨blockIndex,offset,block,row,instruction,blockBound,found,rowFound,codeFound,?_,
    ⟨keys.1.symm,keys.2.symm⟩,valid⟩
  unfold Context.rowAt
  dsimp only
  change ((Context.blocks[blockIndex]?.map (·.rows)).getD #[])[offset]?.getD default = row
  simp only [found,Option.map_some,Option.getD_some,rowFound]

theorem at_row (context index : Nat) (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop) :
    ∃ position, Checked.RowValid position (Context.rowAt context index) (Context.sourceInstruction index) ∧
      (Context.rowAt context index).context = context ∧ (Context.rowAt context index).index = index := by
  obtain ⟨blockIndex,offset,block,row,instruction,_,_,_,_,lookup,keys,valid⟩ :=
    row_exists context index contextBound lower upper
  have source : instruction = Context.sourceInstruction index := by simpa only [keys.2] using valid.source
  refine ⟨block.first+offset,?_,?_,?_⟩
  · simpa only [lookup,source] using valid
  · simpa only [lookup] using keys.1
  · simpa only [lookup] using keys.2

#print axioms self_lookup
#print axioms row_exists
#print axioms at_row
end SPromote.ContextLookup
