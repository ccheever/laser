import SDscan.Split.Quote.LoopState
import SDscan.Split.Quote.Outcome
import SDscan.Split.Quote.AdvancePath
import SDscan.Split.Quote.SourceSkip
import SDscan.Split.Quote.ScratchPaths

/-! [inferred] A repeated vector block consumes 192 actual scalar words.
The recursive continuation uses the shorter source future; explicit state
equalities avoid kernel evaluation of the entire composed execution.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — supervise progress with the real finite predecessor path.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure MoreStep (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t) where
  source : FragmentV1Machine.State
  target : FragmentV1Machine.State
  sourceExecuted : source = Word.execute (ordinaryRun 16) s
  targetExecuted : target = Word.execute (classify++advance) t
  next : ScanState run source target
  split : scan.future.code = ordinaryRun 16++next.future.code
  located : Word.Located sourceImage (ordinaryRun 16) s
  path : TargetPath (classify++advance) t

theorem more_step (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t)
    (zero : (execList classify t.machine).x 0 = 0#64)
    (inside : (t.machine.x 11).toNat+16 < (t.machine.x 9).toNat) :
    Nonempty (MoreStep run s t scan) := by
  have cursor := scan.relation.gp 11 (by decide)
  have limit := scan.relation.gp 9 (by decide)
  have bound : (s.machine.x 11).toNat+16 ≤ (s.machine.x 9).toNat := by rw [cursor,limit]; omega
  have ordinary := scan.zeroOrdinary run s t zero
  have located := source_skip_located s 16 scan.sourcePC bound ordinary
  obtain ⟨future,split⟩ := scan.future.consume run s (ordinaryRun 16) located
  have path := probe_advance_path t scan.runtime scan.targetPC (scan.permission run s t) zero
  let u := Word.execute (ordinaryRun 16) s
  let v := Word.execute (classify++advance) t
  have sourceMachine : u.machine = execList (ordinaryRun 16) s.machine := Word.execute_machine _ _
  have targetMachine : v.machine = execList (classify++advance) t.machine := Word.execute_machine _ _
  have frame := scalar_skip s.machine 16 bound ordinary
  have relation : ScanRelation run u.machine v.machine := by
    rw [sourceMachine,targetMachine]
    exact scan.relation.more run _ _ zero inside
  have sourceEntry : u.entry = s.entry := Word.execute_entry _ _
  have targetEntry : v.entry = t.entry := Word.execute_entry _ _
  have sourcePC : u.machine.pc = u.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by
    rw [sourceEntry,sourceMachine,frame.pc,scan.sourcePC]
  have sourceCursor : (u.machine.x 11).toNat = (s.machine.x 11).toNat+16 := by
    rw [sourceMachine,frame.cursor]
    exact Lower.add_toNat _ 16 (by have := (s.machine.x 9).isLt; omega)
  have insideU : u.machine.x 11 < u.machine.x 9 := by
    rw [BitVec.lt_def,sourceCursor,sourceMachine,frame.gp 9 (by decide),cursor,limit]
    exact inside
  have more : t.machine.x 11+16 < t.machine.x 9 := by
    rw [BitVec.lt_def,show (t.machine.x 11+16).toNat = (t.machine.x 11).toNat+16 from
      Lower.add_toNat _ 16 (by have := (t.machine.x 9).isLt; omega)]
    exact inside
  have targetPC : v.machine.pc = v.entry.input.imageBase+BitVec.ofNat 64 (4*4398) := by
    rw [targetEntry,targetMachine,classify_advance_more t.machine zero more]
    exact scan.targetPC
  have ghosts := readonly_pair_ghosts (ordinaryRun 16) (classify++advance) s t (ordinaryRun_readOnly 16)
    (by decide +kernel) scan.ghosts
  have saved : u.machine.mem.readLE (u.machine.x 6+0x49f0) 8 = run.a.imageBase+BitVec.ofNat 64 (4*738) := by
    rw [sourceMachine,frame.memory,frame.gp 6 (by decide)]
    exact scan.saved
  let next : ScanState run u v := ⟨future,relation,targetEntry.trans scan.targetEntry,path.runtime _ _ scan.runtime,
    ghosts,sourcePC,targetPC,insideU,saved⟩
  exact ⟨⟨u,v,rfl,rfl,next,by simpa only [next] using split,located,path⟩⟩

theorem MoreStep.decreases (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t)
    (step : MoreStep run s t scan) : step.next.future.code.length < scan.future.code.length := by
  rw [step.split,List.length_append,ordinaryRun_length]
  omega

theorem MoreStep.compose (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t)
    (step : MoreStep run s t scan) (rest : ScanOutcome run step.source step.target) :
    Nonempty (ScanOutcome run s t) := by
  have later : Word.Located sourceImage rest.sourceCode (Word.execute (ordinaryRun 16) s) := by
    rw [←step.sourceExecuted]
    exact rest.located
  have laterPath : TargetPath rest.targetCode (Word.execute (classify++advance) t) := by
    rw [←step.targetExecuted]
    exact rest.path
  have sourceFinal : Word.execute (ordinaryRun 16++rest.sourceCode) s = Word.execute rest.sourceCode step.source := by
    rw [Word.execute_append,←step.sourceExecuted]
  have targetFinal : Word.execute ((classify++advance)++rest.targetCode) t = Word.execute rest.targetCode step.target := by
    rw [Word.execute_append,←step.targetExecuted]
  refine ⟨⟨ordinaryRun 16++rest.sourceCode,(classify++advance)++rest.targetCode,rest.join,rest.cases,?_,
    (Word.located_append sourceImage _ _ s).mpr ⟨step.located,later⟩,
    step.path.append _ _ t laterPath,?_⟩⟩
  · intro empty
    have length := congrArg List.length empty
    rw [List.length_append,ordinaryRun_length,List.length_nil] at length
    omega
  · rw [sourceFinal,targetFinal]
    exact rest.boundary

#print axioms more_step
end SDscan.Split.Quote
