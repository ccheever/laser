import SInline.RootSearch
import S4Shape.V2.RootJoint.PhysicalHalf

-- @ref LLP 0002.003#118-s4-the-route — enter the old physical search relation through actual line initialization in the enlarged inline root frame.
namespace SInline.RootLine
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Physical
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem line_pair (a : EntryInput) (s : LexState) (count : Nat) (c d : Config)
    (ready : RootPhysical.Ready a s count [] c)
    (pair : Stages.StatePair a (.header previous) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (live : LiveFrame inlineRoot d) (lineBound : s.line ≤ s.base) (inside : s.base < a.n) :
    ∃ t u, RootPhysical.SegmentRun a RootPhysical.lineInit c .normal t ∧
      Checked inlineProgram a lineInit d .normal [] u ∧ u.frame = d.frame ∧
      LocalEffect d.frame RootPhysical.rootParams d.state u.state ∧
      RootPhysical.Ready a (RootPhysical.raised s) count [("physical_end@5453",u64 s.base)] t ∧
      RootSearch.Inv a t.state.mem s.base previous t u s.base := by
  obtain ⟨t,frozen,readyF⟩ := RootPhysical.line_initialization a s count lineBound inside c ready
  have inputsF : Inputs c (RootPhysical.env a s count) := RootPhysical.ready_env ready
  have inputsV := RootRead.inputs (variant_env pair inputsF)
  have cap : a.n ≤ 16777214 := ready.1.1.1.1.1
  have executed := ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
    RootPhysical.rootParams (Scan.sourceLengths a) lineInit _ _ _
    (line_exec (Scan.sourceLengths a) (RootPhysical.env a s count) s.line s.base (by omega)
      (by simp [RootPhysical.env,LexState.values,Symbolic.read,Option.toExcept])
      (by simp [RootPhysical.env,LexState.values,Symbolic.read,Option.toExcept]))
  obtain ⟨u,variant,frameV,effectV,agreeV⟩ := Symbolic.exec_sound inlineProgram a lineInit d
    live.shape live.distinct (agrees_of_inputs inputsV)
    (RootRead.source_lengths (RootPhysical.root_source ready.1.1) pair) executed
  have callersV : u.callers = d.callers := by cases variant.segment <;> assumption
  have liveV := live.local frameV callersV effectV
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
  have afterPair := RootRead.core_pair pair frozen.frame frameV liveV callersV frozen.effect.memory
    effectV.2.1 frozen.effect.initialized effectV.2.2.1 (RootPhysical.ready_env readyF).append.2 afterV
  exact ⟨t,u,frozen,variant,frameV,effectV,readyF,
    ⟨⟨RootPhysical.root_source readyF.1.1,readyF.1.2.1,afterPair,rfl,Nat.le_refl _,by omega,cursorF,
      RootSearch.cursor_projected liveV cursorV⟩,liveV⟩⟩

#print axioms line_pair
end SInline.RootLine
