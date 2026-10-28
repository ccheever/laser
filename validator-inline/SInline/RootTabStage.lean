import SInline.RootIndentationCode
import SInline.ScalarStages
import SInline.RootCheckpoints
import S4Shape.V2.RootJoint.TabScalar

-- @ref LLP 0002.003#118-s4-the-route — close the actual indentation-tab refusal in the strengthened single root relation.
namespace SInline.RootIndentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation RootSplit RootSplit.IndentScan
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

theorem tab_replay (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (savedDepth : Nat)
    (ready : SnapshotReady a c l s savedDepth) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (zeroV : d.frame.read d.state "refusal@6753" = .ok (u32 0))
    (todoV : d.todo = .stmt RootSnapshotCode.afterSnapshot :: RootCode.marker l.header.s.base a.n)
    (flat : s.depth=0) (tab : l.tab=true) :
    ∃ t u, Nonempty (RootCheckpoints.Chunk a c d t u) ∧
      RootCheckpoints.Facts a (.recovery l.header.s.base) t u := by
  have facts := ready.1
  have current := ready.2.1
  have inputs := current.2.2.2.2.1
  have reads := ready.2.2.2.2.2.2.2.2.2.2.1
  have todoF : c.todo = .stmt afterSnapshot :: marker l.header.s.base a.n := by
    obtain ⟨_,_,_,_,_,_,_,_,_,_,_,last⟩ := ready; exact last
  have startF : Inputs c (tabEnv s l.header.count (l.pos-s.base)) := by
    intro nv member
    simp only [tabEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl|rfl|rfl|rfl)|member
    · simpa only [tab] using facts.2.2.2.2.2.2.2.2.2 ("tab@5805",.bool l.tab) (by simp)
    · exact inputs _ (by simp)
    · exact reads _ (by simp)
    · exact reads _ (by simp)
    · exact inputs nv (List.mem_append_left _ member)
  have startV : Inputs d (tabEnv s l.header.count (l.pos-s.base)) := by
    intro nv member
    by_cases refusal : nv.1 = "refusal@6753"
    · have value : nv = ("refusal@6753",u32 0) := by
        simp only [tabEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl) <;> simp_all
      subst nv; exact zeroV
    · have named : nv.1 ∈ Stages.readNames (.afterSnapshot l.header.s.base) := by
        simp only [tabEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl) <;>
          simp_all [Stages.readNames,Stages.coreNames,Stages.lineNames]
      exact (Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals liveV.shape nv.1
        (RootProjection.stage_names (.afterSnapshot l.header.s.base) nv.1 named)).symm.trans
        ((pair.reads nv.1 named).symm.trans (startF nv member))
  obtain ⟨t,path,scanned,frameF,callersF,effectF,agreeF⟩ := tab_source a c l s savedDepth ready flat tab
  have shapeV : d.todo = .stmt (.seq indentation (.seq flags
      (.seq (.seq scanConditional recovery) advance))) :: RootCode.marker l.header.s.base a.n := by
    rw [todoV,after_shape]
  obtain ⟨u,⟨variant⟩,tailV,agreeV⟩ := ScalarStages.variant_stages (targetProgram := inlineProgram) a d indentation flags scanConditional recovery advance
    (RootCode.marker l.header.s.base a.n) liveV shapeV (agrees_of_inputs startV)
    (by have h : inlineRoot.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
        rw [h]; simp [tabProtected])
    (PureRewrite.extend RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
      _ _ _ _ _ _ (TabScalar.indent_exec s l.header.count (l.pos-s.base) flat))
    (PureRewrite.extend RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
      _ _ _ _ _ _ (TabScalar.flags_exec s l.header.count (l.pos-s.base))) (PureRewrite.extend RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
      _ _ _ _ _ _ (TabScalar.scan_exec s l.header.count (l.pos-s.base)))
  have bytes : PublicEqual (Public a) t u := by
    intro addr member
    obtain ⟨memory,initialized⟩ := pair.memory addr member
    exact ⟨(congrFun effectF.2.1 addr).trans (memory.trans (congrFun variant.effect.2.1 addr).symm),
      (congrFun effectF.2.2.1 addr).trans (initialized.trans (congrFun variant.effect.2.2.1 addr).symm)⟩
  have finalPair : Stages.StatePair a (.recovery l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) := by
    refine ⟨bytes,?_,Projection.root_live u variant.live,variant.callers.trans pair.callers,?_,?_⟩
    · intro name member
      change t.frame.buffer name = u.frame.buffer name
      rw [frameF,variant.frame]; exact pair.buffers name member
    · intro name member
      have projected := Projection.named_read S4Shape.V2.shapeRoot inlineRoot u root_original_locals variant.live.shape name
        (RootProjection.stage_names (.recovery l.header.s.base) name member)
      change t.frame.read t.state name = (Projection.config S4Shape.V2.shapeRoot.locals.length u).frame.read u.state name
      rw [projected]
      by_cases changed : name ∈ changedNames
      · simp only [changedNames,List.mem_cons,List.not_mem_nil,or_false] at changed
        rcases changed with rfl|rfl|rfl|rfl|rfl
        · exact (agreeF "s@5117.seen" (u64 0) (by simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,TabScalar.flagsEnv,TabScalar.indentEnv,tabEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "s@5117.seen" (u64 0) (by simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,TabScalar.flagsEnv,TabScalar.indentEnv,tabEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "s@5117.first" (u32 0) (by simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,TabScalar.flagsEnv,TabScalar.indentEnv,tabEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "s@5117.first" (u32 0) (by simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,TabScalar.flagsEnv,TabScalar.indentEnv,tabEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "s@5117.second" (u32 0) (by simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,TabScalar.flagsEnv,TabScalar.indentEnv,tabEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "s@5117.second" (u32 0) (by simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,TabScalar.flagsEnv,TabScalar.indentEnv,tabEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "refusal@6753" (u32 1) (by simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,TabScalar.flagsEnv,TabScalar.indentEnv,tabEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "refusal@6753" (u32 1) (by simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,TabScalar.flagsEnv,TabScalar.indentEnv,tabEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "bad_col@6782" (u32 1) (by simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,TabScalar.flagsEnv,TabScalar.indentEnv,tabEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "bad_col@6782" (u32 1) (by simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,TabScalar.flagsEnv,TabScalar.indentEnv,tabEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
      · have old := old_names member changed
        rw [frameF,variant.frame,effectF.2.2.2.2.2 name old.1,variant.effect.2.2.2.2.2 name old.1]
        exact (pair.reads name old.2).trans
          (Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals liveV.shape name
            (RootProjection.stage_names (.afterSnapshot l.header.s.base) name old.2))
    · change distinct (u.frame.buffers.map (·.name)) = true
      rw [variant.frame]; exact pair.bufferDistinct
  have positive : 0 < path.count := by
    cases number : path.count with
    | zero =>
      have steps := path.steps; rw [number] at steps; cases steps
      have targetTodo : c.todo = recoveryTasks l.header.s.base a.n := by
        obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,last⟩ := scanned; exact last
      have impossible := (List.cons.inj (todoF.symm.trans targetTodo)).1
      cases impossible
    | succ n => omega
  refine ⟨t,u,⟨⟨path.count,positive,path.steps,⟨variant.count,variant.path,CallLockstep.quiet variant.effect.2.1 variant.effect.2.2.1 variant.effect.2.2.2.1⟩⟩⟩,
    ⟨l,reset s,l.header.count,savedDepth,1,1,rfl,scanned⟩,finalPair,variant.live,?_,trivial⟩
  rw [recovery_tasks]
  exact tailV

#print axioms tab_replay
end SInline.RootIndentation
