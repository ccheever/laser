import S4Shape.V2.RootJoint.PhysicalStages

-- @ref LLP 0002.003#118-s4-the-route — turn the closed paired whitespace loop into the physical stage's exact blank-routing boundary.
namespace S4Shape.V2.RootJoint.Physical
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem space_normal (s : LexState) (count next finish : Nat) (ordered : s.base ≤ finish) (bound : finish ≤ a.n) :
    Normal a RootPhysical.spaceLoop spaceLoop
      (Ready a s count previous (RootPhysical.lineLocals s.base finish next false)
        (RootPhysical.lineLocals s.base finish next false))
      (fun t u => ∃ pos tab, s.base ≤ pos ∧ pos ≤ finish ∧
        (pos = finish ∨ spaceByte (byteAt a t.state.mem pos) = false) ∧
        Ready a s count previous (RootPhysical.lineLocals pos finish next tab)
          (RootPhysical.lineLocals pos finish next tab) t u) := by
  intro c d ⟨ready,pair,inputs⟩
  have inputsF : Inputs c (Space.env finish s.base false) := by
    intro nv member
    simp only [Space.env,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact ready.2 _ (by simp [RootPhysical.lineLocals])
  have inputsV : Inputs d (Space.env finish s.base false) := by
    intro nv member
    simp only [Space.env,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact inputs _ (by simp [RootPhysical.lineLocals])
  have initial : Space.Inv a c.state.mem s.base finish previous c d s.base :=
    ⟨RootPhysical.root_source ready.1.1,ready.1.2.1,pair,rfl,Nat.le_refl _,ordered,bound,false,inputsF,inputsV⟩
  obtain ⟨t,u,pos,checkedF,checkedV,paths,after,stopped,tailF,tailV⟩ := Space.search initial
  obtain ⟨nf,pathF,safeF,immutableF,frameF,callersF,readF⟩ := paths.frozen
  obtain ⟨nv,pathV,safeV,immutableV,frameV,callersV,readV⟩ := paths.variant
  obtain ⟨tab,sharedF,sharedV⟩ := after.inputs
  have cur := RootPhysical.current_read ready.1 frameF callersF readF
  have consumed : t.frame.read t.state "consumed@5293" = .ok (u64 a.n) := by
    rw [frameF]
    exact (readF.1.2.2.2.2.2 "consumed@5293" (by simp [RootPhysical.keep])).trans
      (ready.2 ("consumed@5293",u64 a.n) (by simp))
  have nextF : t.frame.read t.state "next@5638" = .ok (u64 next) := by
    rw [frameF]
    exact (readF.1.2.2.2.2.2 "next@5638" (by simp [RootPhysical.keep])).trans
      (ready.2 ("next@5638",u64 next) (by simp [RootPhysical.lineLocals]))
  have nextV : u.frame.read u.state "next@5638" = .ok (u64 next) := by
    rw [frameV]
    exact (readV.1.2.2.2.2.2 "next@5638" (by simp [RootPhysical.keep])).trans
      (inputs ("next@5638",u64 next) (by simp [RootPhysical.lineLocals]))
  have readyF : RootPhysical.Ready a s count (RootPhysical.lineLocals pos finish next tab) t := by
    refine ⟨cur,?_⟩
    intro entry member
    simp only [RootPhysical.lineLocals,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl
    · exact consumed
    · exact nextF
    · exact sharedF _ (by simp [Space.env])
    · exact sharedF _ (by simp [Space.env])
    · exact sharedF _ (by simp [Space.env])
  have readyV : Inputs u (RootPhysical.lineLocals pos finish next tab ++ RootPhysical.env a s count) := by
    have core := variant_env after.pair (RootPhysical.ready_env readyF).append.2
    intro entry member
    rcases List.mem_append.mp member with extra | member
    · simp only [RootPhysical.lineLocals,List.mem_cons,List.not_mem_nil,or_false] at extra
      rcases extra with rfl | rfl | rfl | rfl
      · exact nextV
      · exact sharedV _ (by simp [Space.env])
      · exact sharedV _ (by simp [Space.env])
      · exact sharedV _ (by simp [Space.env])
    · exact core entry member
  have stop : pos = finish ∨ spaceByte (byteAt a t.state.mem pos) = false := by
    by_cases last : pos = finish
    · exact Or.inl last
    · apply Or.inr
      have inside : pos < finish := by have := after.upper; omega
      have stopped' : (c.state.mem (a.source+BitVec.ofNat 64 pos) == 32#8 ||
          c.state.mem (a.source+BitVec.ofNat 64 pos) == 9#8) = false := by
        simpa [RootPhysical.Space.test,inside] using stopped
      simpa [spaceByte,byteAt,after.snapshot,bits_beq] using stopped'
  exact ⟨t,u,RootPhysical.SegmentRun.of_read checkedF frameF readF
      (by simp [RootPhysical.rootParams,RootPhysical.keep,LexState.names]),
    Run.of_read checkedV frameV readV,pos,tab,after.lower,after.upper,stop,readyF,after.pair,readyV⟩

#print axioms space_normal
end S4Shape.V2.RootJoint.Physical
