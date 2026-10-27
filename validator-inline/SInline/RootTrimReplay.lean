import SInline.RootTrimRuns

-- @ref LLP 0002.003#118-s4-the-route — close the actual trim call and restore the existing root joint StatePair from its real result and live caller reads.
namespace SInline.RootTrim
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.Callee
open S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Physical
open RootSplit Snapshot
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 def Post (a : EntryInput) (s : LexState) (count physical next : Nat) (previous : Option (List Nat))
    (c d t u : Config) : Prop := ∃ finish, s.base ≤ finish ∧ finish ≤ physical ∧
   RootPhysical.Ready a s count [("next@5638",u64 next),("$callResult69",u64 finish)] t ∧
   Stages.StatePair a (.header previous) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
   Inputs u ([("next@5638",u64 next),("$callResult69",u64 finish)] ++ RootPhysical.env a s count) ∧
   Effect LaserFragment.fn_935 c t (fun _ => False) [] ∧ Effect inlineRoot d u (fun _ => False) []

 theorem trim_direct (a : EntryInput) (s : LexState) (count physical next : Nat)
    (previous : Option (List Nat)) (c d : Config) (ordered : s.base ≤ physical) (bound : physical ≤ a.n)
    (ready : RootPhysical.Ready a s count
      [("next@5638",u64 next),("$callArgument67",u64 s.base),("$callArgument68",u64 physical)] c)
    (pair : Stages.StatePair a (.header previous) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (live : LiveFrame inlineRoot d)
    (inputs : Inputs d ([("next@5638",u64 next),("physical_end@5453",u64 physical)] ++ RootPhysical.env a s count))
    (todoF : c.todo = .stmt RootPhysical.trimCall::restF) (todoV : d.todo = .stmt trimCall::restV) :
    ∃ t u, Nonempty (S4Shape.Callee.Prefix lexerS3 a c t) ∧
      Nonempty (S4Shape.Callee.Prefix inlineProgram a d u) ∧ Post a s count physical next previous c d t u ∧
      t.todo = restF ∧ u.todo = restV := by
  obtain ⟨setup⟩ := trimmed_setup a s count physical next previous c d ordered bound ready pair live inputs todoF todoV
  obtain ⟨result,t,u,n,k,lower,upper,runF,runV,safeF,safeV,immutableF,immutableV,effectF,effectV,memory⟩ := trim_runs setup
  obtain ⟨resumedF,resumedV,⟨pathF⟩,⟨pathV⟩,parentF,parentV,resultF,resultV,readsF,readsV,public_,tailF,tailV⟩ :=
    ScalarPair.scalar_pair setup ready.1.2.1 live
      (by decide +kernel) (by decide +kernel) (by decide +kernel) (by decide +kernel)
      (by rfl) (by rfl) rfl rfl (by rfl)
      (localF := ⟨"$callResult69",.int .w64 .unsigned .size,"$callResult69"⟩)
      (localV := ⟨"$callResult69",.int .w64 .unsigned .size,"$callResult69"⟩)
      rfl rfl rfl rfl (by decide +kernel) (by decide +kernel)
      runF runV safeF safeV immutableF immutableV effectF effectV memory
  obtain ⟨current,paired⟩ := RootScalarResources.scalar_state ready.1 pair live parentF parentV pathF.immutable
    public_ readsF readsV (by simp [Stages.readNames,Stages.coreNames]) (by simp [stateKeep,LexState.names])
  have readyAfter : RootPhysical.Ready a s count [("next@5638",u64 next),("$callResult69",u64 result)] resumedF := by
    refine ⟨current,?_⟩
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · rw [readsF _ (by simp)]; exact ready.2 _ (by simp)
    · rw [readsF _ (by simp)]; exact ready.2 _ (by simp)
    · exact resultF
  have inputsAfter : Inputs resumedV ([("next@5638",u64 next),("$callResult69",u64 result)] ++ RootPhysical.env a s count) := by
    intro nv member
    simp only [List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl) | member
    · rw [readsV _ (by simp)]; exact inputs _ (by simp)
    · exact resultV
    · have other : nv.1 ≠ "$callResult69" := by
        simp only [RootPhysical.env,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl)
        all_goals simp
      rw [readsV _ other]
      exact inputs _ (List.mem_append_right _ member)
  have restF' := (List.cons.inj (setup.frozen.todo.symm.trans todoF)).2
  have restV' := (List.cons.inj (setup.variant.todo.symm.trans todoV)).2
  exact ⟨resumedF,resumedV,⟨pathF⟩,⟨pathV⟩,⟨result,lower,upper,readyAfter,paired,inputsAfter,parentF,parentV⟩,
    tailF.trans restF',tailV.trans restV'⟩

#print axioms trim_direct
end SInline.RootTrim
