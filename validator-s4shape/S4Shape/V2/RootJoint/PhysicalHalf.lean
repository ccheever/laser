import S4Shape.V2.RootJoint.PhysicalScalar

-- @ref LLP 0002.003#118-s4-the-route — compose the paired physical initialization and complete newline search before trim.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem variant_env (pair : Stages.StatePair a (.header previous) c d)
    (inputs : Inputs c (RootPhysical.env a s count)) : Inputs d (RootPhysical.env a s count) := by
  exact EofPair.inputs_variant
    ⟨pair.memory,pair.buffers,pair.live,pair.callers,pair.reads,pair.bufferDistinct⟩ inputs

theorem core_pair (pair : Stages.StatePair a (.header previous) c d)
    (frameF : t.frame = c.frame) (frameV : u.frame = d.frame)
    (liveV : LiveFrame shapeRoot u) (callersV : u.callers = d.callers)
    (memoryF : t.state.mem = c.state.mem) (memoryV : u.state.mem = d.state.mem)
    (initF : t.state.initialized = c.state.initialized) (initV : u.state.initialized = d.state.initialized)
    (inputsF : Inputs t (RootPhysical.env a s count)) (inputsV : Inputs u (RootPhysical.env a s count)) :
    Stages.StatePair a (.header previous) t u := by
  refine ⟨?_,?_,liveV,callersV.trans pair.callers,EofPair.inputs_core inputsF inputsV,?_⟩
  · intro addr member
    rw [memoryF,memoryV,initF,initV]
    exact pair.memory addr member
  · intro name member
    rw [frameF,frameV]
    exact pair.buffers name member
  · rw [frameV]
    exact pair.bufferDistinct

theorem line_pair (a : EntryInput) (s : LexState) (count : Nat) (c d : Config)
    (ready : RootPhysical.Ready a s count [] c) (pair : Stages.StatePair a (.header previous) c d)
    (lineBound : s.line ≤ s.base) (inside : s.base < a.n) :
    ∃ t u, RootPhysical.SegmentRun a RootPhysical.lineInit c .normal t ∧
      Checked shapeProgram a lineInit d .normal [] u ∧
      u.frame = d.frame ∧ LocalEffect d.frame RootPhysical.rootParams d.state u.state ∧
      RootPhysical.Ready a (RootPhysical.raised s) count [("physical_end@5453",u64 s.base)] t ∧
      SearchInv a t.state.mem s.base previous t u s.base := by
  obtain ⟨t,frozen,readyF⟩ := RootPhysical.line_initialization a s count lineBound inside c ready
  have inputsF : Inputs c (RootPhysical.env a s count) := RootPhysical.ready_env ready
  have inputsV := variant_env pair inputsF
  have cap : a.n ≤ 16777214 := ready.1.1.1.1.1
  obtain ⟨u,variant,frameV,effectV,agreeV⟩ := Symbolic.exec_sound shapeProgram a lineInit d
    pair.live.shape pair.live.distinct (agrees_of_inputs inputsV)
    (variant_source_lengths (RootPhysical.root_source ready.1.1) pair)
    (line_exec (Scan.sourceLengths a) (RootPhysical.env a s count) s.line s.base (by omega)
      (by simp [RootPhysical.env,LexState.values,Symbolic.read,Option.toExcept])
      (by simp [RootPhysical.env,LexState.values,Symbolic.read,Option.toExcept]))
  have callersV : u.callers = d.callers := by cases variant.segment <;> assumption
  have afterV : Inputs u (RootPhysical.env a (RootPhysical.raised s) count) := by
    apply inputs_of_agrees agreeV
    simp [RootPhysical.env,RootPhysical.raised,LexState.values,Symbolic.read,Option.toExcept]
  have cursorV : Inputs u (cursorEnv a s.base) := by
    apply inputs_of_agrees agreeV
    simp [cursorEnv,RootPhysical.env,LexState.values,Symbolic.read,Option.toExcept]
  have cursorF : Inputs t (cursorEnv a s.base) := by
    intro nv member
    simp only [cursorEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact readyF.2 _ (by simp)
    · exact readyF.1.2.2.2.2.1 _ (by simp)
  have afterPair := core_pair pair frozen.frame frameV (pair.live.local frameV callersV effectV) callersV
    frozen.effect.memory effectV.2.1 frozen.effect.initialized effectV.2.2.1
    (RootPhysical.ready_env readyF).append.2 afterV
  exact ⟨t,u,frozen,variant,frameV,effectV,readyF,
    ⟨RootPhysical.root_source readyF.1.1,readyF.1.2.1,afterPair,rfl,Nat.le_refl _,by omega,cursorF,cursorV⟩⟩

#print axioms line_pair
end S4Shape.V2.RootJoint.Physical
