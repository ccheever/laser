import Layout.Dscan.SlicePR.LineGuards
import Layout.Dscan.SlicePR.ReturnGuard
import SDscan.Split.Line.MacroBoundary

/-! [observed] Instrumentation of the existing Line native path.
The three adapters retain the full read domain and the absence of register
returns at every native interior. Bodies follow Entry, Pair and MacroBoundary;
no original proof is edited.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain every native interior on the actual emitted path.
-/
namespace Layout.Dscan.SlicePR.LineReads
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Line
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem setup_noReturn : setup.all noReturn = true := by decide +kernel

theorem gap_noReturn : gapCode.toList.all noReturn = true := by decide +kernel

theorem loop_noReturn (blocks : Nat) : (loopCode blocks).all noReturn = true := by
  apply List.all_eq_true.mpr
  intro i member
  exact List.all_eq_true.mp gap_noReturn i (loop_member blocks i member)

theorem entry_execution (a : EntryInput) (entryMemory : Mem) (contract : InputContract lexerS3 a entryMemory)
    (frameWrap : a.frames.toNat+25904 ≤ 2^64) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = a.frames) (start : Nat)
    (area : SourceArea a state) (inside : start ≤ a.n) (nBound : a.n < 2^64)
    (pointer : descriptor state.machine = a.source)
    (home : AccessAllowed state ⟨true,state.machine.readX 6 true+19616,8⟩)
    (cursor : state.machine.x 13 = BitVec.ofNat 64 start)
    (limit : state.machine.x 9 = BitVec.ofNat 64 a.n)
    (sentinel : ScanSpec.byteAt state.machine.mem a.source a.n = 10)
    (pc : state.machine.pc = state.entry.input.imageBase+304)
    (placed : Placed (after 3).words state.entry.input.imageBase state.machine.mem)
    (aligned : state.entry.input.imageBase.toNat%4 = 0)
    (nowrap : state.entry.input.imageBase.toNat+24420 ≤ 2^64) :
    ∃ result code final,
      ScanSpec.LeastBoundary (ScanSpec.lineKeep state.machine.mem a.source) start a.n result ∧
      SDscan.Split.Bridge.PolicyPath (JointGuard a) code state ∧
      Word.Decodes code state ∧ final = Word.execute code state ∧
      (after 3).machine.run code.length state = some final ∧
      Word.Safe code state ∧ Word.InCode (after 3).toArtifact code state ∧
      (∀ instruction ∈ code, ReservedInstruction instruction) ∧
      final.machine.x 13 = BitVec.ofNat 64 result ∧
      final.machine.pc = state.entry.input.imageBase+336 ∧
      final.machine.mem = state.machine.mem ∧ final.initialized = state.initialized ∧
      DataFrame state.machine final.machine := by
  let next := Word.execute setup state
  have raw : next.machine = prepared state.machine := (execute_calculate setup state).trans (setup_result state.machine)
  have frame := code_frame setup setup_frames state.machine
  have memory : next.machine.mem = state.machine.mem := by rw [raw]; rfl
  have nextPointer : next.machine.x 1 = a.source := by
    rw [raw]
    simp +decide [prepared,Arm64.State.writeX,Arm64.State.writeV,pointer]
  have nextCursor : next.machine.x 13 = BitVec.ofNat 64 start := by
    rw [raw]
    simp +decide [prepared,Arm64.State.writeX,Arm64.State.writeV,cursor]
  have nextLimit : next.machine.x 9 = BitVec.ofNat 64 a.n := by
    rw [raw]
    simp +decide [prepared,Arm64.State.writeX,Arm64.State.writeV,limit]
  have constant : next.machine.v 1 = Showcase.splat 10 := by
    rw [raw]
    simp +decide [prepared,Arm64.State.writeV]
  have nextPC : next.machine.pc = next.entry.input.imageBase+17448 := by rw [raw]; change state.machine.pc+17144 = state.entry.input.imageBase+17448; rw [pc]; bv_omega
  have nextPlaced : Placed (after 3).words next.entry.input.imageBase next.machine.mem := by
    rw [memory]; exact placed
  obtain ⟨result,body,final,least,bodyCode,bodyDecoded,bodyFinal,ran,safe,inCode,reserved,found,returned,bytes,ghosts,framed⟩ :=
    local_execution a next start (area.execute a state setup) inside nBound nextPointer nextCursor nextLimit constant
      (by rw [memory]; exact sentinel) nextPC nextPlaced aligned nowrap
  let code := setup++body
  have headerDecode := setup_decodes state pc placed
  have headerRun := Word.run_of_decodes setup state headerDecode
  have combined := Word.run_trans headerRun ran
  refine ⟨result,code,final,?_,?_,?_,?_,?_,?_,?_,?_,found,returned,bytes.trans memory,ghosts.trans (setup_ghost state),?_⟩
  · simpa only [memory,Word.execute_entry] using least
  · apply joint_noReturn
    · rw [List.all_append,bodyCode,setup_noReturn,loop_noReturn]
      rfl
    change SDscan.Split.Bridge.PolicyPath (ReadGuard a) (setup++body) state
    rw [SDscan.Split.Bridge.policyPath_append]
    refine ⟨setup_guard a state frameWrap base,?_⟩
    rw [bodyCode]
    have foundByte : ScanSpec.byteAt next.machine.mem a.source result = 10 := by
      by_cases last : result = a.n
      · rw [last,memory]; exact sentinel
      · have resultBound := least.2.1
        have stopped := least.2.2.2 (by omega)
        simpa [ScanSpec.lineKeep] using stopped
    have before : ∀ i, start ≤ i → i < result → ScanSpec.byteAt next.machine.mem a.source i ≠ 10 := by
      intro i lo hi
      exact bne_iff_ne.mp (least.2.2.1 i lo hi)
    exact loop_guard _ a entryMemory contract frameWrap next.machine.mem result least.2.1 foundByte
      next (area.execute a state setup) start least.1 rfl before rfl nextPointer nextCursor constant
  · exact Word.decodes_append setup body state |>.mpr ⟨headerDecode,bodyDecoded⟩
  · rw [Word.execute_append]
    exact bodyFinal
  · change FragmentV1Machine.run (setup++body).length state = some final
    rw [List.length_append]
    exact combined
  · exact Word.safe_append setup body state |>.mpr ⟨setup_safe state home,safe⟩
  · exact Word.inCode_append (after 3).toArtifact setup body state |>.mpr ⟨setup_inCode state pc aligned nowrap,inCode⟩
  · intro instruction member
    rcases List.mem_append.mp member with header | bodyMember
    · have one := setup_frames instruction header
      intro raw
      have frame := one raw
      exact ⟨frame.2.1,frame.2.2.1 6 (by decide),frame.2.2.1 18 (by decide),
        frame.2.2.1 29 (by decide),fun r lo hi => frame.2.2.2 r (by simp; omega)⟩
    · exact reserved instruction bodyMember
  · rw [setup_result] at frame
    rw [raw] at framed
    exact ⟨framed.1.trans frame.1,framed.2.1.trans frame.2.1,
      fun r absent => (framed.2.2.1 r absent).trans (frame.2.2.1 r absent),
      fun r absent => (framed.2.2.2 r absent).trans (frame.2.2.2 r absent)⟩

theorem pair_at_line (run : Run 3) (source target : FragmentV1Machine.State)
    (targetBase : target.machine.x 6 = run.a.frames)
    (sourceEntry : source.entry = (Reference.state 3 run.a run.target).entry)
    (sourceRuntime : SClean.ExecutablePath.Runtime lexerS3 (before 3) source)
    (sourcePC : source.machine.pc = source.entry.input.imageBase+304)
    (targetPC : target.machine.pc = target.entry.input.imageBase+304)
    (sourcePointer : descriptor source.machine = run.a.source)
    (targetPointer : descriptor target.machine = run.a.source)
    (start : Nat) (inside : start ≤ run.a.n) (nBound : run.a.n < 2^64)
    (sourceCursor : source.machine.x 13 = BitVec.ofNat 64 start)
    (targetCursor : target.machine.x 13 = BitVec.ofNat 64 start)
    (sourceLimit : source.machine.x 9 = BitVec.ofNat 64 run.a.n)
    (targetLimit : target.machine.x 9 = BitVec.ofNat 64 run.a.n)
    (sourcePadding : ScanSpec.byteAt source.machine.mem run.a.source run.a.n = 10)
    (sameBytes : ∀ i, i < run.a.n+64 → ScanSpec.byteAt source.machine.mem run.a.source i =
      ScanSpec.byteAt target.machine.mem run.a.source i)
    (targetArea : SourceArea run.a target)
    (targetHome : AccessAllowed target ⟨true,target.machine.readX 6 true+19616,8⟩)
    (targetPlaced : Placed (after 3).words target.entry.input.imageBase target.machine.mem)
    (aligned : target.entry.input.imageBase.toNat%4 = 0)
    (nowrap : target.entry.input.imageBase.toNat+24420 ≤ 2^64)
    (initialAgree : Agree (live 84) source.machine target.machine)
    (instructions : List Arm64.Instr) (decoded : Word.Decodes instructions source)
    (returned : (Word.execute instructions source).machine.pc = run.target.entry.machine.x 30) :
    ∃ oldCode newCode rest final,
      instructions = oldCode++rest ∧
      (Word.execute oldCode source).machine.mem = source.machine.mem ∧
      (Word.execute oldCode source).initialized = source.initialized ∧
      (∀ instruction ∈ oldCode, ReservedInstruction instruction) ∧
      SDscan.Split.Bridge.PolicyPath (JointGuard run.a) newCode target ∧
      Word.Decodes newCode target ∧ final = Word.execute newCode target ∧
      (after 3).machine.run newCode.length target = some final ∧
      Word.Safe newCode target ∧ Word.InCode (after 3).toArtifact newCode target ∧
      (∀ instruction ∈ newCode, ReservedInstruction instruction) ∧
      (Word.execute oldCode source).machine.pc = source.entry.input.imageBase+336 ∧
      final.machine.pc = target.entry.input.imageBase+336 ∧
      Agree (live 84) (Word.execute oldCode source).machine final.machine ∧
      final.machine.mem = target.machine.mem ∧ final.initialized = target.initialized := by
  obtain ⟨result,least,found⟩ := least_lf source.machine.mem run.a.source start run.a.n inside sourcePadding
  have before : ∀ i, start ≤ i → i < result → ScanSpec.byteAt source.machine.mem run.a.source i ≠ 10 := by
    intro i lo hi
    exact bne_iff_ne.mp (least.2.2.1 i lo hi)
  have follows := scalar_loop_follows (result-start) source.machine.mem run.a.source
    (source.entry.input.imageBase+304) run.a.n result nBound least.2.1 found source.machine start
    least.1 rfl before rfl sourcePointer sourceCursor sourceLimit sourcePC
  obtain ⟨rest,split⟩ := scalar_segment_prefix run source sourceEntry (result-start) (decide (result = run.a.n))
    instructions decoded returned sourceRuntime follows
  let oldCode := scalarLoopCode (result-start) (decide (result = run.a.n))
  have sourceResult := scalar_loop_result (result-start) source.machine.mem run.a.source run.a.n result
    nBound least.2.1 found source.machine start least.1 rfl before rfl sourcePointer sourceCursor sourceLimit
  have targetPadding : ScanSpec.byteAt target.machine.mem run.a.source run.a.n = 10 :=
    (sameBytes run.a.n (by omega)).symm.trans sourcePadding
  obtain ⟨other,newCode,final,targetLeast,targetNonstoring,targetDecoded,targetFinal,ran,safe,inCode,reserved,targetResult,targetReturned,targetBytes,targetGhosts,targetFrame⟩ :=
    entry_execution run.a run.memory run.contract run.entry.frameNoWrap target targetBase start targetArea inside nBound targetPointer targetHome targetCursor targetLimit targetPadding
      targetPC targetPlaced aligned nowrap
  have leastThere : ScanSpec.LeastBoundary (ScanSpec.lineKeep target.machine.mem run.a.source) start run.a.n result := by
    refine ⟨least.1,least.2.1,?_,?_⟩
    · intro i lo hi
      have upper := least.2.1
      have same := sameBytes i (by omega)
      change (ScanSpec.byteAt target.machine.mem run.a.source i != 10) = true
      rw [←same]
      exact least.2.2.1 i lo hi
    · intro bound
      have same := sameBytes result (by omega)
      change (ScanSpec.byteAt target.machine.mem run.a.source result != 10) = false
      rw [←same]
      exact least.2.2.2 bound
  have sameResult : other = result := least_unique _ start run.a.n other result targetLeast leastThere
  subst other
  have sourceFrame := code_frame oldCode
    (fun i member => source_frames i (scalar_loop_member _ _ i member)) source.machine
  have liveJoin : Agree (live 84) (Word.execute oldCode source).machine final.machine := by
    rw [execute_calculate]
    apply join_agree source.machine target.machine _ final.machine initialAgree sourceFrame targetFrame
    exact sourceResult.1.trans targetResult.symm
  have sourceEffects := scalar_effects (result-start) (decide (result = run.a.n)) source
  refine ⟨oldCode,newCode,rest,final,split,sourceEffects.1,sourceEffects.2.1,sourceEffects.2.2,targetNonstoring,targetDecoded,targetFinal,ran,safe,inCode,reserved,?_,targetReturned,liveJoin,targetBytes,targetGhosts⟩
  rw [execute_calculate,sourceResult.2,sourcePC]
  bv_omega

theorem boundary_line_of_contract (run : Run 3) (trace : SourceTrace run)
    (instruction : Instr) (remaining : List Instr) (source target : FragmentV1Machine.State)
    (history : History run trace (instruction::remaining) source)
    (related : Boundary run 76 source target) (position : sourceIndex run source = 76)
    (caller : descriptor source.machine = run.a.source ∧ source.machine.x 9 = BitVec.ofNat 64 run.a.n ∧
      (source.machine.x 13).toNat ≤ run.a.n) :
    ∃ oldCode newCode rest final,
      instruction::remaining = oldCode++rest ∧ oldCode ≠ [] ∧
      SDscan.Split.Bridge.PolicyPath (JointGuard run.a) newCode target ∧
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
      nonstoring,decoded,finalEq,_ran,safe,inCode,reserved,sourceJoin,targetJoin,data,targetMemory,targetGhosts⟩ :=
    pair_at_line run source target targetBase history.facts.entry history.facts.runtime sourceAt targetAt caller.1 targetPointer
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
  refine ⟨oldCode,newCode,rest,final,split,nonempty,nonstoring,decoded,finalEq,safe,inCode,reserved,nextPC,?_,data,?_,?_⟩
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
      SDscan.Split.Bridge.PolicyPath (JointGuard run.a) newCode target ∧
      Word.Decodes newCode target ∧ final = Word.execute newCode target ∧
      Word.Safe newCode target ∧ Word.InCode (after 3).toArtifact newCode target ∧
      (∀ instruction ∈ newCode, ReservedInstruction instruction) ∧
      (Word.execute oldCode source).machine.pc = run.a.imageBase+336 ∧
      Boundary run 84 (Word.execute oldCode source) final := by
  exact boundary_line_of_contract run trace instruction remaining source target history related position
    (source_line_contract run trace provenance.structural instruction remaining source history position)


#print axioms boundary_line
end Layout.Dscan.SlicePR.LineReads
