import SDscan.Split.Line.BoundaryState
import SDscan.Split.Line.SourceMonitor
import SDscan.Split.Line.HomePermission
import SDscan.Split.Line.Pair
import SDscan.Split.Line.RuntimePath

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover the caller contract and replace the actual scalar prefix at one boundary.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem line_inputs : 6 ∈ live 76 ∧ 9 ∈ live 76 ∧ 13 ∈ live 76 := by decide +kernel
theorem line_carry_pin : (live 84).all (live 76).contains = true := by decide +kernel
theorem line_carry (key : Nat) (member : key ∈ live 84) : key ∈ live 76 :=
  List.contains_iff_mem.mp (List.all_eq_true.mp line_carry_pin key member)

theorem boundary_line_of_contract (run : Run 3) (trace : SourceTrace run)
    (instruction : Instr) (remaining : List Instr) (source target : FragmentV1Machine.State)
    (history : History run trace (instruction::remaining) source)
    (related : Boundary run 76 source target) (position : sourceIndex run source = 76)
    (caller : descriptor source.machine = run.a.source ∧ source.machine.x 9 = BitVec.ofNat 64 run.a.n ∧
      (source.machine.x 13).toNat ≤ run.a.n) :
    ∃ oldCode newCode rest final,
      instruction::remaining = oldCode++rest ∧ oldCode ≠ [] ∧
      Word.Decodes newCode target ∧ final = Word.execute newCode target ∧
      Word.Safe newCode target ∧ Word.InCode (after 3).toArtifact newCode target ∧
      (∀ instruction ∈ newCode, ReservedInstruction instruction) ∧
      (Word.execute oldCode source).machine.pc = run.a.imageBase+336 ∧
      Boundary run 84 (Word.execute oldCode source) final := by
  let start := (source.machine.x 13).toNat
  have sourceBase := history.facts.base
  have targetBase : target.machine.x 6 = run.a.frames := (related.data.1 6 line_inputs.1).symm.trans sourceBase
  have sourcePC := history.position.2.2
  rw [position] at sourcePC
  have sourceAt : source.machine.pc = source.entry.input.imageBase+304 := by
    rw [history.facts.entry]
    exact sourcePC
  have targetAt : target.machine.pc = target.entry.input.imageBase+304 := by
    rw [←related.pc,related.heap.input]
    exact sourcePC
  have currentAt : (Word.execute history.headCode (Reference.state 3 run.a run.target)).machine.pc = run.a.imageBase+304 := by
    rw [←history.atState]
    exact sourcePC
  have targetPointer : descriptor target.machine = run.a.source :=
    (related.heap.descriptor_equal sourceBase targetBase).symm.trans caller.1
  have sourceCursor : source.machine.x 13 = BitVec.ofNat 64 start := by dsimp only [start]; simp
  have targetCursor : target.machine.x 13 = BitVec.ofNat 64 start :=
    (related.data.1 13 line_inputs.2.2).symm.trans sourceCursor
  have targetLimit : target.machine.x 9 = BitVec.ofNat 64 run.a.n :=
    (related.data.1 9 line_inputs.2.1).symm.trans caller.2.1
  have nBound : run.a.n < 2^64 := by have bound : run.a.n ≤ 16777214 := run.contract.1; omega
  have sourcePadding : ScanSpec.byteAt source.machine.mem run.a.source run.a.n = 10 := by
    simpa only [ScanSpec.byteAt,Nat.add_zero] using history.facts.padding 0 (by decide)
  have area : SourceArea run.a target := ⟨related.heap.regions.symm.trans history.facts.source.regions,
    history.facts.source.nowrap,fun i bound => by rw [←related.heap.ghosts]; exact history.facts.source.initialized i bound⟩
  have targetHome : AccessAllowed target ⟨true,target.machine.readX 6 true+19616,8⟩ := by
    apply home_permission run.a target area.regions run.entry.frameNoWrap targetBase
    intro i bound
    rw [←related.heap.ghosts,history.atState]
    exact descriptor_initialized run trace history.headCode (instruction::remaining) history.split currentAt i bound
  have nowrap : target.entry.input.imageBase.toNat+24420 ≤ 2^64 := by
    rw [related.heap.input]
    exact image_nowrap run
  obtain ⟨oldCode,newCode,rest,final,split,sourceMemory,sourceGhosts,sourceReserved,
      decoded,finalEq,_ran,safe,inCode,reserved,sourceJoin,targetJoin,data,targetMemory,targetGhosts⟩ :=
    pair_at_line run source target history.facts.entry history.facts.runtime sourceAt targetAt caller.1 targetPointer
      start caller.2.2 nBound sourceCursor targetCursor caller.2.1 targetLimit sourcePadding
      related.heap.source_bytes area targetHome related.targetRuntime.placed related.targetRuntime.aligned nowrap
      (agree_weaken (live 76) (live 84) source.machine target.machine related.data line_carry)
      (instruction::remaining) history.decoded history.returned
  have nonempty : oldCode ≠ [] := by
    intro empty
    rw [empty] at sourceJoin
    change source.machine.pc = source.entry.input.imageBase+336 at sourceJoin
    rw [sourceAt] at sourceJoin
    bv_omega
  have nextPC : (Word.execute oldCode source).machine.pc = run.a.imageBase+336 := by
    have same := sourceJoin
    rw [history.facts.entry] at same
    exact same
  refine ⟨oldCode,newCode,rest,final,split,nonempty,decoded,finalEq,safe,inCode,reserved,nextPC,?_,data,?_,?_⟩
  · refine ⟨?_,?_,?_,?_,?_⟩
    · rw [Word.execute_entry]
      exact related.heap.sourceEntry
    · rw [finalEq,Word.execute_entry]
      exact related.heap.targetEntry
    · have left := (Word.reserved_execute oldCode source sourceReserved).1
      have right : final.machine.sp = target.machine.sp := by
        rw [finalEq]
        exact (Word.reserved_execute newCode target reserved).1
      exact left.trans (related.heap.stack.trans right.symm)
    · exact sourceGhosts.trans (related.heap.ghosts.trans targetGhosts.symm)
    · intro address shared
      rw [sourceMemory,targetMemory]
      exact related.heap.bytes address shared
  · exact sourceJoin.trans ((congrArg (fun base : Addr => base+336) related.heap.base).trans targetJoin.symm)
  · rw [finalEq]
    exact runtime_path (after 3) newCode target related.targetRuntime safe

theorem boundary_line (run : Run 3) (trace : SourceTrace run) (provenance : SourceProvenance run trace)
    (instruction : Instr) (remaining : List Instr) (source target : FragmentV1Machine.State)
    (history : History run trace (instruction::remaining) source)
    (related : Boundary run 76 source target) (position : sourceIndex run source = 76) :
    ∃ oldCode newCode rest final,
      instruction::remaining = oldCode++rest ∧ oldCode ≠ [] ∧
      Word.Decodes newCode target ∧ final = Word.execute newCode target ∧
      Word.Safe newCode target ∧ Word.InCode (after 3).toArtifact newCode target ∧
      (∀ instruction ∈ newCode, ReservedInstruction instruction) ∧
      (Word.execute oldCode source).machine.pc = run.a.imageBase+336 ∧
      Boundary run 84 (Word.execute oldCode source) final := by
  exact boundary_line_of_contract run trace instruction remaining source target history related position
    (source_line_contract run trace provenance.structural instruction remaining source history position)

#print axioms boundary_line_of_contract
#print axioms boundary_line
end SDscan.Split.Line
