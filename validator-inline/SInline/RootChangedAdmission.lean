import SInline.CoreReadRewrite
import SInline.RootLevelRead
import SInline.FocusRewrite
import SInline.RootIndentationCode
import S4Shape.V2.RootJoint.ChangedPrep

-- @ref LLP 0002.003#118-s4-the-route — both changed-indentation arms share the same checked top-read admission and source resources.
namespace SInline.RootIndentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def afterIndentTasksV (rest : List Task) : List Task :=
  .stmt (RootCode.rewrite ChangeCode.seenReset) :: .stmt (RootCode.rewrite ChangeCode.tail) :: rest

theorem changed_variant_inputs (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (depth : Nat)
    (ready : SnapshotReady a c l s depth) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (zero : d.frame.read d.state "refusal@6753" = .ok (u32 0)) (tab : l.tab=false) :
    Inputs d (equalEnv s l.header.count (l.pos-s.base) l.finish l.pos) := by
  have source := changed_admission_inputs ready tab
  intro nv member
  by_cases refusal : nv.1 = "refusal@6753"
  · have equal : nv = ("refusal@6753",u32 0) := by
      simp only [equalEnv,nestedEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (rfl|rfl)|(rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl) <;> simp_all
    subst nv; exact zero
  · have named : nv.1 ∈ Stages.readNames (.afterSnapshot l.header.s.base) := by
      simp only [equalEnv,nestedEnv,LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with (rfl|rfl)|(rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl) <;>
        simp_all [Stages.readNames,Stages.coreNames,Stages.lineNames]
    exact ProjectionObservations.plain_reads _ _ _ nv.1 _ ((pair.reads nv.1 named).symm.trans (source nv member))

theorem changed_admission_pair (pushing : Bool) (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (depth : Nat)
    (ready : SnapshotReady a c l s depth) (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (zero : d.frame.read d.state "refusal@6753" = .ok (u32 0))
    (todoV : d.todo = .stmt RootSnapshotCode.afterSnapshot :: RootCode.marker l.header.s.base a.n)
    (flat : s.depth=0) (tab : l.tab=false)
    (ordered : if pushing then levelIndent c a.scratch (l.header.count-1) < l.pos-s.base
      else l.pos-s.base < levelIndent c a.scratch (l.header.count-1)) :
    ∃ p q, Path a c p ∧ RootTrace a inlineRoot (rootWrites a) [] d q ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) p (Projection.config S4Shape.V2.shapeRoot.locals.length q) ∧
      LineContext a p l s l.header.count depth ∧ IndentStack a p a.scratch l.header.count s.base ∧
      Agrees p.frame p.state ((if pushing then pushAdmittedEnv else popAdmittedEnv) s l.header.count (l.pos-s.base)
        (levelIndent c a.scratch (l.header.count-1)) l.finish l.pos) ∧
      Agrees q.frame q.state ((if pushing then ChangeCode.pushEnv else ChangeCode.popEnv) s l.header.count (l.pos-s.base)
        (levelIndent c a.scratch (l.header.count-1)) l.finish l.pos) ∧
      p.todo = .stmt (if pushing then pushBranch else popBranch) :: afterIndentTasks (marker l.header.s.base a.n) ∧
      q.todo = .stmt (RootCode.rewrite (if pushing then ChangeCode.pushBranch else ChangeCode.popBranch)) :: afterIndentTasksV (RootCode.marker l.header.s.base a.n) ∧ p.state.mem=c.state.mem := by
  let top := levelIndent c a.scratch (l.header.count-1)
  let route := if pushing then pushRoute else popRoute
  let envF := (if pushing then pushAdmittedEnv else popAdmittedEnv) s l.header.count (l.pos-s.base) top l.finish l.pos
  let envV := (if pushing then ChangeCode.pushEnv else ChangeCode.popEnv) s l.header.count (l.pos-s.base) top l.finish l.pos
  have ctx := context_of_ready ready
  have stack := ready.2.2.2.2.2.2.2.1
  have params : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ admitProtected := by
    simp [LaserFragment.fn_935,paramNames,admitProtected,tabProtected]
  have paramsV : ∀ name ∈ inlineRoot.params.flatMap paramNames, name ∈ admitProtected := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact params
  have sourceRun : focusRun (focusReadRun admitProtected levelLengths (topFetch l.header.count top)) levelLengths
      route afterSnapshot (marker l.header.s.base a.n) (equalEnv s l.header.count (l.pos-s.base) l.finish l.pos,()) =
      .ok ((envF,()),.stmt (if pushing then pushBranch else popBranch) :: afterIndentTasks (marker l.header.s.base a.n)) := by
    cases pushing
    · exact pop_admission_exec s l.header.count (l.pos-s.base) top l.finish l.pos _ flat stack.1 stack.2.1
        (changed_indent_bound ready) (BitVec.isLt _) ordered
    · exact push_admission_exec s l.header.count (l.pos-s.base) top l.finish l.pos _ flat stack.1 stack.2.1
        (changed_indent_bound ready) (BitVec.isLt _) ordered
  have variantRunOld : focusRun (S4Shape.V2.RootJoint.Indentation.focusReadRunV admitProtected levelLengths (topFetch l.header.count top)) levelLengths
      route Stages.afterSnapshot (Stages.marker l.header.s.base a.n) (equalEnv s l.header.count (l.pos-s.base) l.finish l.pos,()) =
      .ok ((envV,()),.stmt (if pushing then ChangeCode.pushBranch else ChangeCode.popBranch) :: ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n)) := by
    cases pushing
    · exact ChangeCode.pop_admissionV s l.header.count (l.pos-s.base) top l.finish l.pos _ flat stack.1 stack.2.1
        (changed_indent_bound ready) (BitVec.isLt _) ordered
    · exact ChangeCode.push_admissionV s l.header.count (l.pos-s.base) top l.finish l.pos _ flat stack.1 stack.2.1
        (changed_indent_bound ready) (BitVec.isLt _) ordered
  have variantRun := FocusRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _)
    (S4Shape.V2.RootJoint.Indentation.focusReadRunV admitProtected levelLengths (topFetch l.header.count top))
    (focusReadRunV admitProtected levelLengths (topFetch l.header.count top)) (by
      intro env stmt env' run
      obtain ⟨⟨after,out⟩,ran,result⟩ := Hoare.Symbolic.bind_ok.mp run
      cases result
      unfold focusReadRunV
      rw [CoreReadRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _)
        S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root _ _ _ _ _ _ _ ran]
      rfl) _ route _ _ _ _ _ variantRunOld
  obtain ⟨p,pathF,tailF,frameF,callersF,effectF,agreeF⟩ := focus_read_path a c route afterSnapshot
    (marker l.header.s.base a.n) ctx.current.2.1 ready.2.2.2.2.2.2.2.2.2.2.2
    (agrees_of_inputs (changed_admission_inputs ready tab)) params (level_lengths_sound ctx.current.1)
    (top_fetch_sound a c l.header.count s.base top ctx.current.1 stack rfl) sourceRun
  obtain ⟨q,pathV,tailV,frameV,callersV,effectV,agreeV⟩ := variant_focus_read_path a d route RootSnapshotCode.afterSnapshot
    (RootCode.marker l.header.s.base a.n) liveV todoV
    (agrees_of_inputs (changed_variant_inputs a c d l s depth ready pair liveV zero tab)) paramsV
    (variant_level_lengths ctx.current.1 pair) (variant_top_fetch ctx.current.1 pair stack rfl) (by simpa only [RootSnapshotCode.afterSnapshot,RootCode.marker,top,afterIndentTasksV,ChangeCode.afterIndentTasks,List.map_cons,CodeContext.task] using variantRun)
  have liveQ := Split.live_after liveV pathV.effect
  have paired : Stages.StatePair a (.afterSnapshot l.header.s.base) p (Projection.config S4Shape.V2.shapeRoot.locals.length q) := by
    refine ⟨?_,?_,Projection.root_live q liveQ,callersV.trans pair.callers,?_,?_⟩
    · intro addr member
      have memoryF : p.state.mem = c.state.mem := effectF.1.2.1
      have memoryV : q.state.mem = d.state.mem := effectV.1.2.1
      have initF : p.state.initialized = c.state.initialized := effectF.1.2.2.1
      have initV : q.state.initialized = d.state.initialized := effectV.1.2.2.1
      change p.state.mem addr = q.state.mem addr ∧ p.state.initialized addr = q.state.initialized addr
      rw [memoryF,memoryV,initF,initV]
      exact pair.memory addr member
    · intro name member; change p.frame.buffer name = q.frame.buffer name; rw [frameF,frameV]; exact pair.buffers name member
    · intro name member
      have kept : name ∈ admitProtected := by
        simp only [Stages.readNames,Stages.coreNames,Stages.lineNames,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with (((rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)|(rfl|rfl|rfl|rfl))|(rfl|rfl|rfl)) <;> simp [admitProtected,tabProtected]
      change p.frame.read p.state name = (Projection.config S4Shape.V2.shapeRoot.locals.length q).frame.read q.state name
      rw [Projection.named_read S4Shape.V2.shapeRoot inlineRoot q root_original_locals liveQ.shape name
        (RootProjection.stage_names (.afterSnapshot l.header.s.base) name member)]
      rw [frameF,frameV]
      have oldF : c.frame.read p.state name = c.frame.read c.state name := by simpa only [Frame.read] using effectF.1.2.2.2.2.2 name kept
      have oldV : d.frame.read q.state name = d.frame.read d.state name := by simpa only [Frame.read] using effectV.1.2.2.2.2.2 name kept
      exact oldF.trans ((pair.reads name member).trans
        ((Projection.named_read S4Shape.V2.shapeRoot inlineRoot d root_original_locals liveV.shape name
          (RootProjection.stage_names (.afterSnapshot l.header.s.base) name member)).trans oldV.symm))
    · change distinct (q.frame.buffers.map (·.name)) = true; rw [frameV]; exact pair.bufferDistinct
  exact ⟨p,q,pathF,pathV,paired,changed_read_context ready pathF effectF,read_stack_move effectF stack,agreeF,agreeV,tailF,tailV,effectF.1.2.1⟩

#print axioms changed_admission_pair
end SInline.RootIndentation
