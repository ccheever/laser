import SPromote.CheckedEdges
import SPromote.RewriteSound

/-!
[inferred] All non-control source rows share the same checked fallthrough.
-- @ref LLP 0002.003#118-s4-the-route — discharge sequential edge premises once for the concrete source image.
-/
namespace SPromote.Sequential
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def supported : Arm64.Instr → Bool
  | .memory .. | .adr false .. => true
  | instruction => PureSound.supported instruction

theorem not_call (instruction : Arm64.Instr) (eligible : supported instruction = true) : Static.isCall instruction = false := by
  cases instruction with
  | adr page destination offset => cases page <;> first | rfl | contradiction
  | _ => first | rfl | contradiction

theorem successors (index : Nat) (instruction : Arm64.Instr) (eligible : supported instruction = true)
    (next : index+1 < Static.sourceCode.size) : Static.successorIndices index instruction = [index+1] := by
  cases instruction with
  | adr page destination offset => cases page <;> first | exact if_pos next | contradiction
  | _ => first | exact if_pos next | contradiction

theorem selected (facts : Abstract.Facts) (row : Static.Row) (instruction : Arm64.Instr)
    (eligible : supported instruction = true) : Abstract.selected facts row instruction = row.successors := by
  cases instruction with
  | adr page destination offset => cases page <;> first | rfl | contradiction
  | _ => first | rfl | contradiction

theorem context_successors (row : Context.Row) (instruction : Arm64.Instr)
    (eligible : supported instruction = true) (next : row.index+1 < Static.sourceCode.size) :
    Context.successors row instruction = [(row.context,row.index+1)] := by
  have following := successors row.index instruction eligible next
  have picked := selected (Abstract.atIndex row.index)
    (⟨row.index,[],[],[],Static.successorIndices row.index instruction,[],false⟩ : Static.Row) instruction eligible
  have definition : Context.successors row instruction =
      (Abstract.selected (Abstract.atIndex row.index)
        (⟨row.index,[],[],[],Static.successorIndices row.index instruction,[],false⟩ : Static.Row) instruction).map (row.context,·) := by
    cases instruction with
    | adr page destination offset => cases page <;> first | rfl | contradiction
    | _ => first | rfl | contradiction
  rw [definition,picked]
  simpa only [List.map_cons,List.map_nil] using congrArg (List.map (row.context,·)) following

theorem last_not_supported : supported (Context.sourceInstruction 8966) = false := by decide +kernel

structure Checks (position : Nat) (raw : Static.Row) (context index : Nat) (instruction : Arm64.Instr) : Prop where
  valid : Checked.RowValid position (Context.rowAt context index) instruction
  rowContext : (Context.rowAt context index).context = context
  rowIndex : (Context.rowAt context index).index = index
  rawIndex : raw.index = index
  rawShape : Static.effects instruction = some ⟨raw.uses,raw.definitions⟩
  notCall : raw.call = false
  sourceShape : SourceShape.rowCheck raw instruction = true
  rewrite : TargetCheck.rowCheck raw instruction = true
  empty : Target.callAt index = []
  point : Target.point (index+1) = Target.point index+1
  constantEdge : Abstract.edgeCheck (Abstract.atIndex index) raw instruction (index+1) = true
  linkEdge : Links.edgeCheck (Links.atRow context index) (Context.rowAt context index) instruction = true
  names : (Links.atRow context index).known.all (fun pair => OriginShape.allowed pair.1) = true
  next : (context,index+1) ∈ (Context.rowAt context index).successors

theorem checked (context index : Nat) (instruction : Arm64.Instr)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (actual : Context.sourceInstruction index = instruction) (eligible : supported instruction = true)
    (reachable : (Abstract.atIndex index).reachable = true) (linkReachable : (Links.atRow context index).reachable = true) :
    ∃ position raw, Checks position raw context index instruction := by
  subst instruction
  have sourceBound : index < 8967 := by have := (FrameKeys.source_bound context contextBound).2; omega
  have nextBound : index+1 < Static.sourceCode.size := by
    rw [InstanceCheck.source_code_size]
    have notLast : index ≠ 8966 := by
      intro same
      rw [same,last_not_supported] at eligible
      contradiction
    omega
  obtain ⟨position,valid,rowContext,rowIndex⟩ := ContextLookup.at_row context index contextBound lower upper
  obtain ⟨raw,instruction,key,actual,rawShape,rawSuccessors,rawCall,shape,rewrite,constants⟩ :=
    AbstractRows.exists_row index sourceBound
  subst instruction
  have notCall : raw.call = false := rawCall.trans (not_call _ eligible)
  have links := CheckedEdges.links context index contextBound lower upper linkReachable
  have edge := CheckedEdges.constant (Abstract.atIndex index) raw _ (index+1) constants reachable
    (by rw [selected _ _ _ eligible,rawSuccessors,successors index _ eligible nextBound]; exact List.mem_cons_self)
  have next : (context,index+1) ∈ (Context.rowAt context index).successors := by
    rw [valid.successors,context_successors _ _ eligible (by simpa only [rowIndex] using nextBound),rowContext,rowIndex]
    exact List.mem_cons_self
  have geometry := RewriteSound.noncall raw _ rewrite notCall
  rw [key] at geometry
  exact ⟨position,raw,valid,rowContext,rowIndex,key,rawShape,notCall,shape,rewrite,geometry.1,geometry.2,edge,links.1,links.2.2,next⟩

#print axioms checked
end SPromote.Sequential
