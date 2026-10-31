import SDscan.Split.Line.Prefix
import SDscan.Split.Line.Entry
import SDscan.Split.Line.ScalarEffects

/-! [inferred] Local contextual transfer: identify an actual scalar prefix,
replace it by a single safe encoded vector path, and rejoin with live values.
The descriptor/length/cursor hypotheses must still be derived for each whole
caller prefix; this module does not assert LineRow.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — one source prefix and one target witness meet at the unchanged continuation.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem pair_at_line (run : Run 3) (source target : FragmentV1Machine.State)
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
  obtain ⟨other,newCode,final,targetLeast,targetDecoded,targetFinal,ran,safe,inCode,reserved,targetResult,targetReturned,targetBytes,targetGhosts,targetFrame⟩ :=
    entry_execution run.a target start targetArea inside nBound targetPointer targetHome targetCursor targetLimit targetPadding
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
  refine ⟨oldCode,newCode,rest,final,split,sourceEffects.1,sourceEffects.2.1,sourceEffects.2.2,targetDecoded,targetFinal,ran,safe,inCode,reserved,?_,targetReturned,liveJoin,targetBytes,targetGhosts⟩
  rw [execute_calculate,sourceResult.2,sourcePC]
  bv_omega

#print axioms pair_at_line
end SDscan.Split.Line
