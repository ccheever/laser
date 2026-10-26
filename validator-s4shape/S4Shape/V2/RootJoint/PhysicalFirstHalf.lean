import S4Shape.V2.RootJoint.PhysicalRun

-- @ref LLP 0002.003#118-s4-the-route — close the physical front through the exact trimmed_end call boundary.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem pair_todo (pair : Stages.StatePair a (.header previous) c d) (tasksF tasksV : List Task) :
    Stages.StatePair a (.header previous) {c with todo := tasksF} {d with todo := tasksV} :=
  ⟨pair.memory,pair.buffers,Split.live_todo pair.live _,pair.callers,pair.reads,pair.bufferDistinct⟩

theorem first_half (a : EntryInput) (s : LexState) (count : Nat) (c d : Config)
    (ready : RootPhysical.Ready a s count [] c) (pair : Stages.StatePair a (.header previous) c d)
    (lineBound : s.line ≤ s.base) (inside : s.base < a.n) :
    ∃ t u physical, RootPhysical.SegmentRun a RootPhysical.firstHalf c .normal t ∧ Run a firstHalf d .normal u ∧
      s.base ≤ physical ∧ physical ≤ a.n ∧ s.base < RootPhysical.nextValue a physical ∧
      RootPhysical.Ready a (RootPhysical.raised s) count
        [("next@5638",u64 (RootPhysical.nextValue a physical)),("$callArgument67",u64 s.base),("$callArgument68",u64 physical)] t ∧
      Stages.StatePair a (.header previous) t u ∧
      Inputs u ([("next@5638",u64 (RootPhysical.nextValue a physical)),("physical_end@5453",u64 physical)] ++
        RootPhysical.env a (RootPhysical.raised s) count) := by
  let restF := Stmt.seq (.seq RootPhysical.physicalLoop RootPhysical.nextSetup) RootPhysical.callSetup
  let restV := Stmt.seq (.seq physicalLoop nextSetup) callSetup
  obtain ⟨p,q,lineF,lineV,frameLineV,effectLineV,readyLine,initial⟩ := line_pair a s count
    {c with todo := .stmt restF :: c.todo} {d with todo := .stmt restV :: d.todo}
    (RootPhysical.ready_stable _ _ ready) (pair_todo pair _ _) lineBound inside
  obtain ⟨r,v,physical,loopF,loopV,paths,after,stopped,tailF,tailV⟩ := search_checked
    (initial.todo (.stmt RootPhysical.nextSetup :: .stmt RootPhysical.callSetup :: c.todo)
      (.stmt nextSetup :: .stmt callSetup :: d.todo))
  obtain ⟨nf,pathF,safeF,immutableF,frameF,callersF,readF⟩ := paths.frozen
  obtain ⟨nv,pathV,safeV,immutableV,frameV,callersV,readV⟩ := paths.variant
  have cur := RootPhysical.current_read readyLine.1 frameF callersF readF
  have readyLoop : RootPhysical.Ready a (RootPhysical.raised s) count [("physical_end@5453",u64 physical)] r := by
    refine ⟨cur,?_⟩
    intro entry member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · rw [frameF]
      exact (readF.1.2.2.2.2.2 "consumed@5293" (by simp [RootPhysical.keep])).trans (readyLine.2 ("consumed@5293",u64 a.n) (by simp))
    · exact after.readsF _ (by simp [cursorEnv])
  have cap : a.n ≤ 16777214 := ready.1.1.1.1.1
  let known : Symbolic.Env := ("physical_end@5453",u64 physical)::RootPhysical.env a (RootPhysical.raised s) count
  have inputsV : Inputs v known := by
    intro entry member
    rcases List.mem_cons.mp member with rfl | member
    · exact after.readsV _ (by simp [cursorEnv])
    · exact variant_env after.pair (RootPhysical.ready_env readyLoop).append.2 entry member
  obtain ⟨x,nextF,readyNext⟩ := RootPhysical.next_setup a (RootPhysical.raised s) count physical after.upper
    {r with todo := .stmt RootPhysical.callSetup :: c.todo} (RootPhysical.ready_stable _ _ readyLoop)
  let envNext : Symbolic.Env := ("$ifResult61",u64 (RootPhysical.nextValue a physical))::known
  obtain ⟨y,nextV,frameNextV,effectNextV,agreeNextV⟩ := Symbolic.exec_sound shapeProgram a nextSetup
    {v with todo := .stmt callSetup :: d.todo} after.pair.live.shape after.pair.live.distinct
    (agrees_of_inputs inputsV) (variant_source_lengths (d := v) after.source after.pair)
    (next_result_exec a known physical cap after.upper rfl
      (by simp [known,RootPhysical.env,LexState.values,Symbolic.read,Option.toExcept]))
  have callersNextV : y.callers = v.callers := by cases nextV.segment <;> assumption
  have liveNextV := after.pair.live.local frameNextV callersNextV effectNextV
  obtain ⟨t,callF,readyFinal⟩ := RootPhysical.call_setup a (RootPhysical.raised s) count physical
    {x with todo := c.todo} (RootPhysical.ready_stable _ _ readyNext)
  obtain ⟨u,callV,frameCallV,effectCallV,agreeCallV⟩ := Symbolic.exec_sound shapeProgram a callSetup
    {y with todo := d.todo} liveNextV.shape liveNextV.distinct agreeNextV
    (fun name => by
      have source := RootPhysical.root_source readyLoop.1.1
      have lens := variant_source_lengths source after.pair name
      intro value supplied
      have before := lens value supplied
      simpa only [eval,frameNextV] using before)
    (call_setup_exec (Scan.sourceLengths a) envNext (RootPhysical.nextValue a physical) rfl)
  have callersCallV : u.callers = y.callers := by cases callV.segment <;> assumption
  have finalF := lineF.seq (((RootPhysical.SegmentRun.of_read loopF frameF readF
      (by simp [RootPhysical.rootParams,RootPhysical.keep,LexState.names])).seq nextF).seq callF)
  have finalV := (Run.of_local lineV frameLineV effectLineV).seq
    (((Run.of_read loopV frameV readV).seq (Run.of_local nextV frameNextV effectNextV)).seq
      (Run.of_local callV frameCallV effectCallV))
  have coreV : Inputs u (RootPhysical.env a (RootPhysical.raised s) count) := by
    apply inputs_of_agrees agreeCallV
    simp [envNext,known,RootPhysical.env,RootPhysical.raised,LexState.values,Symbolic.read,Option.toExcept]
  have finalPair := core_pair pair finalF.frame finalV.frame
    (RootPhysical.alloc_live pair.live finalV.frame finalV.callers finalV.effect) finalV.callers
    finalF.effect.memory finalV.effect.memory finalF.effect.initialized finalV.effect.initialized
    (RootPhysical.ready_env readyFinal).append.2 coreV
  refine ⟨t,u,physical,finalF,finalV,after.lower,after.upper,?_,readyFinal,finalPair,?_⟩
  · have lower := after.lower
    have upper := after.upper
    unfold RootPhysical.nextValue
    split <;> omega
  · apply inputs_of_agrees agreeCallV
    simp [envNext,known,RootPhysical.env,RootPhysical.raised,LexState.values,Symbolic.read,Option.toExcept]

#print axioms first_half
end S4Shape.V2.RootJoint.Physical
