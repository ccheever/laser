import S4Shape.V2.RootJoint.EqualScalar
import S4Shape.V2.RootJoint.ScanFinish

-- @ref LLP 0002.003#118-s4-the-route — close the actual equal-indentation scan route in the strengthened single root relation.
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

theorem equal_replay (calls : Scan.Calls) (scan : ScanRefines) (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (savedDepth : Nat)
    (ready : SnapshotReady a c l s savedDepth) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c d)
    (zeroV : d.frame.read d.state "refusal@6753" = .ok (u32 0))
    (todoV : d.todo = .stmt Stages.afterSnapshot :: Stages.marker l.header.s.base a.n)
    (flat : s.depth = 0) (tab : l.tab = false)
    (equal : levelIndent c a.scratch (l.header.count-1) = l.pos-s.base) :
    ∃ t u, Nonempty (ByteLockstep.Chunk (rootWrites a) c d t u) ∧
      JointStages.Aligned a (.recovery l.header.s.base) t u := by
  have facts := ready.1
  have current := ready.2.1
  have inputs := current.2.2.2.2.1
  have reads := ready.2.2.2.2.2.2.2.2.2.2.1
  have todoF : c.todo = .stmt afterSnapshot :: marker l.header.s.base a.n := by
    obtain ⟨_,_,_,_,_,_,_,_,_,_,_,last⟩ := ready; exact last
  have startF : Inputs c (equalEnv s l.header.count (l.pos-s.base) l.finish l.pos) := by
    intro nv member
    simp only [equalEnv,nestedEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl|rfl)|(rfl|rfl|rfl|rfl)|member
    · simpa only [tab] using facts.2.2.2.2.2.2.2.2.2 ("tab@5805",.bool l.tab) (by simp)
    · exact reads _ (by simp)
    · exact inputs _ (by simp)
    · exact facts.2.2.2.2.2.2.2.2.2 _ (by simp)
    · exact facts.2.2.2.2.2.2.2.2.2 _ (by simp)
    · exact reads _ (by simp)
    · exact inputs nv (List.mem_append_left _ member)
  have startV : Inputs d (equalEnv s l.header.count (l.pos-s.base) l.finish l.pos) := by
    intro nv member
    by_cases refusal : nv.1 = "refusal@6753"
    · have value : nv = ("refusal@6753",u32 0) := by
        simp only [equalEnv,nestedEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (rfl|rfl)|(rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl) <;> simp_all
      subst nv; exact zeroV
    · have named : nv.1 ∈ Stages.readNames (.afterSnapshot l.header.s.base) := by
        simp only [equalEnv,nestedEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (rfl|rfl)|(rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl) <;>
          simp_all [Stages.readNames,Stages.coreNames,Stages.lineNames]
      rw [←pair.reads nv.1 named]; exact startF nv member
  have indent64 : l.pos-s.base < 2^64 := by
    have inputBound : a.n ≤ 16777214 := current.1.1.1.1
    have hp := facts.2.2.2.1
    have hf := facts.2.2.2.2.1
    have hn := facts.2.2.2.2.2.1
    omega
  have stack := ready.2.2.2.2.2.2.2.1
  obtain ⟨t,path,tailF,frameF,callersF,effectF,agreeF,boundary⟩ :=
    equal_source a (scan_line_summary a (helper_summaries a)) c l s savedDepth ready flat tab equal
  obtain ⟨u,variant,tailV,frameV,callersV,effectV,agreeV⟩ := variant_scan_prefix_read_path a d
    (Stages.marker l.header.s.base a.n) pair.live todoV (agrees_of_inputs startV)
    (by have h : shapeRoot.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
        rw [h]; simp [tabProtected]) levelLengths (topFetch l.header.count (l.pos-s.base))
    (variant_level_lengths current.1 pair) (variant_top_fetch current.1 pair stack equal)
    (EqualScalar.indent_exec s l.header.count (l.pos-s.base) l.finish l.pos flat stack.1 stack.2.1 indent64)
    (EqualScalar.flags_exec s l.header.count (l.pos-s.base) l.finish l.pos)
    (EqualScalar.prep_exec s l.header.count (l.pos-s.base) l.finish l.pos)
    (EqualScalar.condition s l.header.count (l.pos-s.base) l.finish l.pos)
    (EqualScalar.args_exec s l.header.count (l.pos-s.base) l.finish l.pos)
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
        · exact (agreeF "s@5117.seen" (u64 0) (by simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,EqualScalar.flagsEnv,EqualScalar.indentEnv,equalEnv,nestedEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "s@5117.seen" (u64 0) (by simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,EqualScalar.flagsEnv,EqualScalar.indentEnv,equalEnv,nestedEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "s@5117.first" (u32 0) (by simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,EqualScalar.flagsEnv,EqualScalar.indentEnv,equalEnv,nestedEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "s@5117.first" (u32 0) (by simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,EqualScalar.flagsEnv,EqualScalar.indentEnv,equalEnv,nestedEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "s@5117.second" (u32 0) (by simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,EqualScalar.flagsEnv,EqualScalar.indentEnv,equalEnv,nestedEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "s@5117.second" (u32 0) (by simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,EqualScalar.flagsEnv,EqualScalar.indentEnv,equalEnv,nestedEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "refusal@6753" (u32 0) (by simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,EqualScalar.flagsEnv,EqualScalar.indentEnv,equalEnv,nestedEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "refusal@6753" (u32 0) (by simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,EqualScalar.flagsEnv,EqualScalar.indentEnv,equalEnv,nestedEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
        · exact (agreeF "bad_col@6782" (u32 1) (by simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,EqualScalar.flagsEnv,EqualScalar.indentEnv,equalEnv,nestedEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).trans
            (agreeV "bad_col@6782" (u32 1) (by simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,EqualScalar.flagsEnv,EqualScalar.indentEnv,equalEnv,nestedEnv,LexState.values,Hoare.CoreRules.Symbolic.read,Option.toExcept])).symm
      · have old := old_names member changed
        rw [frameF,frameV]
        have keptF : c.frame.read t.state name = c.frame.read c.state name := by
          simpa only [Frame.read] using effectF.1.2.2.2.2.2 name old.1
        have keptV : d.frame.read u.state name = d.frame.read d.state name := by
          simpa only [Frame.read] using effectV.1.2.2.2.2.2 name old.1
        exact keptF.trans ((pair.reads name old.2).trans keptV.symm)
    · rw [frameV]; exact pair.bufferDistinct
  have pathPositive : 0 < path.count := by
    cases number : path.count with
    | zero =>
      have steps := path.steps; rw [number] at steps; cases steps
      have impossible := (List.cons.inj (todoF.symm.trans tailF)).1
      cases impossible
    | succ n => omega
  exact Scan.finish calls scan a c d t u l (reset s) l.header.count savedDepth path variant pathPositive
    tailF tailV boundary finalPair

#print axioms equal_replay
end S4Shape.V2.RootJoint.Indentation
