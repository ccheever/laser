import SPromote.MemoryFrame
import SPromote.OriginMachine
import SPromote.ContextLookup
import SPromote.ContextPure

/-!
[inferred] A complete relation step for unchanged ALU instructions composes
placement, public bytes/initialization, base/SP/vector framing, source constants
and independently interpreted LR origins. Finite edge checks stay explicit.
-- @ref LLP 0002.003#118-s4-the-route — compose actual scalar execution into the whole machine relation.
-/
namespace SPromote.PureBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

private theorem vectors (instruction : Arm64.Instr) (state : Arm64.State)
    (eligible : PureSound.supported instruction = true) : (Arm64.exec instruction state).v = state.v := by
  have write_vectors (state : Arm64.State) (register : Arm64.Reg) (value : Addr) (stack : Bool) :
      (state.writeX register value stack).v = state.v := by
    unfold Arm64.State.writeX
    split <;> first | rfl | (split <;> rfl)
  cases instruction with
  | addSub width subtract flags rd rn rhs =>
    cases flags <;> simp [Arm64.execAdd,Arm64.State.write,write_vectors]
  | logical width operation invert rd rn rhs =>
    cases operation <;> simp [Arm64.execLogical,Arm64.State.write,write_vectors]
  | moveWide width operation rd immediate amount => simp [Arm64.execMoveWide,Arm64.State.write,write_vectors]
  | bitfield width signed rd rn rotate top => simp [Arm64.execBitfield,Arm64.State.write,write_vectors]
  | bit width operation rd rn => simp [Arm64.execBit,Arm64.State.write,write_vectors]
  | shiftVar width operation rd rn rm =>
    change (state.write width rd _).v = _
    simp [Arm64.State.write,write_vectors]
  | multiply width subtract rd rn rm ra =>
    change (state.write width rd _).v = _
    simp [Arm64.State.write,write_vectors]
  | select width operation rd rn rm condition =>
    change (state.write width rd _).v = _
    simp [Arm64.State.write,write_vectors]
  | _ => simp [PureSound.supported] at eligible

private theorem sequential_pc (instruction : Arm64.Instr) (state : Arm64.State)
    (eligible : PureSound.supported instruction = true) : (Arm64.exec instruction state).pc = state.pc+4 := by
  cases instruction <;> simp only [PureSound.supported] at eligible <;> first | contradiction | rfl

private theorem no_access (instruction : Arm64.Instr) (state : Arm64.State)
    (eligible : PureSound.supported instruction = true) : Lower.accesses instruction state = [] := by
  cases instruction <;> simp_all [PureSound.supported,Lower.accesses]

private theorem no_stores (instruction : Arm64.Instr) (state : Arm64.State)
    (eligible : PureSound.supported instruction = true) : Arm64.Conformance.stores instruction state = [] := by
  cases instruction <;> simp_all [PureSound.supported,Arm64.Conformance.stores]

theorem execute (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) (instruction : Arm64.Instr) (summary : Static.Effects)
    (position : Nat) (row : Context.Row) (raw : Static.Row)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context) (rowIndex : row.index = index)
    (valid : Checked.RowValid position row instruction)
    (eligible : PureSound.supported instruction = true) (shape : Static.effects instruction = some summary)
    (rawShape : Static.effects instruction = some ⟨raw.uses,raw.definitions⟩)
    (noLinkRead : 30 ∉ summary.uses) (noLinkWrite : 30 ∉ summary.definitions)
    (noBaseWrite : 6 ∉ summary.definitions) (noReserved18 : 18 ∉ summary.definitions)
    (noReserved29 : 29 ∉ summary.definitions)
    (stackFrame : ∀ state, (Arm64.exec instruction state).sp = state.sp)
    (names : (Links.atRow context index).known.all (fun pair => OriginShape.allowed pair.1) = true)
    (linkEdge : Links.edgeCheck (Links.atRow context index) row instruction = true)
    (constantEdge : Abstract.edgeCheck (Abstract.atIndex index) raw instruction (index+1) = true)
    (next : (context,index+1) ∈ row.successors)
    (point : Target.point (index+1) = Target.point index+1)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec instruction source) (Word.exec instruction target) := by
  have supported : SummarySound.NoWriteback instruction := by
    cases instruction <;> simp_all [PureSound.supported,SummarySound.NoWriteback]
  have placed := ContextPure.execute row frame 3238 instruction summary eligible shape valid.effects valid.placement
    noLinkRead noLinkWrite source.machine target.machine
    (by simpa only [rowAt,rowContext] using related.live) related.stack
  have placed := ContextSound.successor_related row valid.edge (context,index+1) next _ _ (Context.plan context)
    (by simpa only [rowContext] using placed)
  have memory := MemoryFrame.pair_frame (Boundary.DataByte frame code) source target
    (Word.exec instruction source) (Word.exec instruction target)
    (fun address member => ⟨related.memory address member,related.initialized address member⟩)
    (MemoryFrame.no_stores _ instruction source (no_stores instruction source.machine eligible))
    (MemoryFrame.no_stores _ instruction target (no_stores instruction target.machine eligible))
  have sourceOrigin := OriginMachine.pure_unchanged (Links.sourceValue (code+72) host) frame
    (Links.atRow context index) instruction summary source.machine eligible shape noLinkWrite names related.sourceLinks
  have targetOrigin := OriginMachine.pure_unchanged (Links.targetValue code host) frame
    (Links.atRow context index) instruction summary target.machine eligible shape noLinkWrite names related.targetLinks
  have sourceNext := Links.edge_holds (Links.atRow context index) row instruction
    (Links.sourceValue (code+72) host) frame (Arm64.exec instruction source.machine) linkEdge
    (by
      intro location tag known
      rw [OriginMachine.pure_after _ _ _ eligible] at known
      exact sourceOrigin location tag known) (context,index+1) next
  have targetNext := Links.edge_holds (Links.atRow context index) row instruction
    (Links.targetValue code host) frame (Arm64.exec instruction target.machine) linkEdge
    (by
      intro location tag known
      rw [OriginMachine.pure_after _ _ _ eligible] at known
      exact targetOrigin location tag known) (context,index+1) next
  have constantNext := AbstractFlow.checked_edge (Abstract.atIndex index) raw instruction source.machine (index+1)
    constantEdge related.constants rawShape supported
  refine {
    sourcePC := ?_
    targetPC := ?_
    live := placed
    sourceBase := ?_
    targetBase := ?_
    stack := (stackFrame source.machine).trans (related.stack.trans (stackFrame target.machine).symm)
    vectors := (vectors instruction source.machine eligible).trans
      (related.vectors.trans (vectors instruction target.machine eligible).symm)
    reserved := ?_
    memory := fun address member => (memory address member).1
    initialized := fun address member => (memory address member).2
    retainedInit := ?_
    suspendedInit := ?_
    reachable := constantNext.1
    linkReachable := sourceNext.1
    sourceLinks := sourceNext.2
    targetLinks := targetNext.2
    constants := constantNext.2 }
  · change (Arm64.exec instruction source.machine).pc = _
    rw [sequential_pc instruction source.machine eligible,related.sourcePC]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · change (Arm64.exec instruction target.machine).pc = _
    rw [sequential_pc instruction target.machine eligible,related.targetPC,point]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  · exact (SummarySound.register_frame instruction summary shape supported source.machine 6 noBaseWrite).trans related.sourceBase
  · exact (SummarySound.register_frame instruction summary shape supported target.machine 6 noBaseWrite).trans related.targetBase
  · exact ⟨(SummarySound.register_frame instruction summary shape supported source.machine 18 noReserved18).trans
        (related.reserved.1.trans (SummarySound.register_frame instruction summary shape supported target.machine 18 noReserved18).symm),
      (SummarySound.register_frame instruction summary shape supported source.machine 29 noReserved29).trans
        (related.reserved.2.trans (SummarySound.register_frame instruction summary shape supported target.machine 29 noReserved29).symm)⟩
  · intro slot fixed byte bound initialized
    have sourceInit := MemoryFrame.no_stores (fun _ => True) instruction source
      (no_stores instruction source.machine eligible)
    have targetInit := MemoryFrame.no_stores (fun _ => True) instruction target
      (no_stores instruction target.machine eligible)
    rw [(targetInit _ trivial).2]
    apply related.retainedInit slot fixed byte bound
    rw [←(sourceInit _ trivial).2]
    exact initialized
  · intro parent call suspended location member byte bound
    have targetInit := MemoryFrame.no_stores (fun _ => True) instruction target
      (no_stores instruction target.machine eligible)
    rw [(targetInit _ trivial).2]
    exact related.suspendedInit parent call suspended location member byte bound

#print axioms execute
end SPromote.PureBoundary
