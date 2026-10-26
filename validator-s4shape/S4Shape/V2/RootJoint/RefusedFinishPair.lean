import S4Shape.V2.RootJoint.RefusedFinishVariant
import S4Shape.V2.RootJoint.ScanFinish

-- @ref LLP 0002.003#118-s4-the-route — close the shared post-indentation reset and scan route in the strengthened single root relation.
namespace S4Shape.V2.RootJoint.Indentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private def changedNames : List Name := ["s@5117.seen","s@5117.first","s@5117.second","refusal@6753","bad_col@6782"]

private theorem old_names (member : name ∈ Stages.readNames (.recovery base)) (unchanged : name ∉ changedNames) :
    name ∈ tabProtected ∧ name ∈ Stages.readNames (.afterSnapshot base) := by
  simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl|rfl)) <;>
    simp_all [changedNames,tabProtected,Stages.readNames,Stages.coreNames,Stages.lineNames]

theorem refused_finish_pair (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (savedDepth : Nat)
    (count : Nat) (ctx : LineContext a c l s count savedDepth) (stack : IndentStack a c a.scratch count l.pos)
    (balance : Balances s l.header.count count l.pos)
    (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c d)
    (codesF : Inputs c [("refusal@6753",u32 2),("bad_col@6782",u32 1)])
    (codesV : Inputs d [("refusal@6753",u32 2),("bad_col@6782",u32 1)])
    (todoF : c.todo = afterIndentTasks (marker l.header.s.base a.n))
    (todoV : d.todo = ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n)) :
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites a) c d t u) ∧
      JointStages.Aligned a (.recovery l.header.s.base) t u := by
  have inputsV : Inputs d (finishEnv s count l.finish l.pos 2) := by
    intro nv member
    simp only [finishEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl|rfl|rfl|rfl|rfl)|member
    · rw [←pair.reads "count@5214" (by simp [Stages.readNames,Stages.coreNames])]
      exact ctx.current.2.2.2.2.1 ("count@5214",u64 count) (by simp)
    · rw [←pair.reads "end@5725" (by simp [Stages.readNames,Stages.lineNames])]
      exact ctx.facts.2.2.2.2.2.2.2.2.2 ("end@5725",u64 l.finish) (by simp)
    · rw [←pair.reads "pos@5780" (by simp [Stages.readNames,Stages.lineNames])]
      exact ctx.facts.2.2.2.2.2.2.2.2.2 ("pos@5780",u64 l.pos) (by simp)
    · exact codesV _ (by simp)
    · exact codesV _ (by simp)
    · have name : nv.1 ∈ Stages.readNames (.afterSnapshot l.header.s.base) := by
        simp only [LexState.values,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp [Stages.readNames,Stages.coreNames]
      rw [←pair.reads nv.1 name]
      exact ctx.current.2.2.2.2.1 nv (List.mem_append_left _ member)
  obtain ⟨t,path,frameF,callersF,effectF,agreeF,scanned⟩ := refused_finish_source a c l s count savedDepth 2 rfl ctx stack balance codesF todoF
  obtain ⟨u,variant,frameV,callersV,effectV,agreeV,tailV⟩ := RefusedFinish.variant a d s count l.finish l.pos
    (Stages.marker l.header.s.base a.n) pair.live todoV inputsV
  have bytes : PublicEqual (Public a) t u := by
    intro addr member
    obtain ⟨memory,initialized⟩ := pair.memory addr member
    exact ⟨(congrFun effectF.1.2.1 addr).trans (memory.trans (congrFun effectV.1.2.1 addr).symm),
      (congrFun effectF.1.2.2.1 addr).trans (initialized.trans (congrFun effectV.1.2.2.1 addr).symm)⟩
  have finalPair : Stages.StatePair a (.recovery l.header.s.base) t u := by
    refine ⟨bytes,?_,Split.live_after pair.live variant.effect,callersV.trans pair.callers,?_,?_⟩
    · intro name member; rw [frameF,frameV]; exact pair.buffers name member
    · intro name member
      by_cases changed : name ∈ changedNames
      · simp only [changedNames,List.mem_cons,List.not_mem_nil,or_false] at changed
        rcases changed with rfl|rfl|rfl|rfl|rfl
        · exact (agreeF "s@5117.seen" (u64 0) (by simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,RefusedFinish.finishEnvV,RefusedFinish.seenEnvV,finishEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "s@5117.seen" (u64 0) (by simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,RefusedFinish.finishEnvV,RefusedFinish.seenEnvV,finishEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "s@5117.first" (u32 0) (by simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,RefusedFinish.finishEnvV,RefusedFinish.seenEnvV,finishEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "s@5117.first" (u32 0) (by simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,RefusedFinish.finishEnvV,RefusedFinish.seenEnvV,finishEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "s@5117.second" (u32 0) (by simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,RefusedFinish.finishEnvV,RefusedFinish.seenEnvV,finishEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "s@5117.second" (u32 0) (by simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,RefusedFinish.finishEnvV,RefusedFinish.seenEnvV,finishEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "refusal@6753" (u32 2) (by simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,RefusedFinish.finishEnvV,RefusedFinish.seenEnvV,finishEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "refusal@6753" (u32 2) (by simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,RefusedFinish.finishEnvV,RefusedFinish.seenEnvV,finishEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "bad_col@6782" (u32 1) (by simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,RefusedFinish.finishEnvV,RefusedFinish.seenEnvV,finishEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "bad_col@6782" (u32 1) (by simp [finishArgsEnv,finishPrepEnv,finishFlagsEnv,seenResetEnv,RefusedFinish.finishEnvV,RefusedFinish.seenEnvV,finishEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
      · have old := old_names member changed
        have kept : name ∈ finishProtected := List.mem_append_left _ old.1
        rw [frameF,frameV]
        have k : c.frame.read t.state name = c.frame.read c.state name := by simpa only [Frame.read] using effectF.1.2.2.2.2.2 name kept
        have j : d.frame.read u.state name = d.frame.read d.state name := by simpa only [Frame.read] using effectV.1.2.2.2.2.2 name kept
        exact k.trans ((pair.reads name old.2).trans j.symm)
    · rw [frameV]; exact pair.bufferDistinct
  have positive : 0<path.count := by
    cases number : path.count with
    | zero =>
      have steps := path.steps; rw [number] at steps; cases steps
      have targetTodo : c.todo=recoveryTasks l.header.s.base a.n := by
        obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,last⟩ := scanned; exact last
      have impossible := (List.cons.inj (todoF.symm.trans targetTodo)).1
      cases impossible
    | succ n => omega
  exact ⟨t,u,⟨⟨path.count,positive,path.steps,⟨variant.count,variant.steps,CallLockstep.effect_bytes variant.effect⟩⟩⟩,
    ⟨⟨l,reset s,count,savedDepth,2,1,rfl,scanned⟩,finalPair,tailV⟩,trivial⟩

#print axioms refused_finish_pair
end S4Shape.V2.RootJoint.Indentation
