import SInline.RootPopLoop
import SInline.RootChangedAdmission
import S4Shape.V2.RootJoint.PopSetup
import Validator.Showcase.LexerCore.RootIndentScan.PopPrepare

-- @ref LLP 0002.003#118-s4-the-route — initialize the two real pop counters and retain the original stack through the shared loop.
namespace SInline.RootIndentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint S4Shape.V2.RootJoint.Indentation RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def afterPopV : Stmt := RootCode.rewrite S4Shape.V2.RootJoint.Indentation.Pop.afterPopV
abbrev setupEnvV := S4Shape.V2.RootJoint.Indentation.Pop.setupEnvV

theorem setup (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (depth : Nat) (top : Nat)
    (ctx : LineContext a c l s l.header.count depth)
    (stack : IndentStack a c a.scratch l.header.count s.base)
    (pair : Stages.StatePair a (.afterSnapshot l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (agreeF : Agrees c.frame c.state (popAdmittedEnv s l.header.count (l.pos-s.base) top l.finish l.pos))
    (agreeV : Agrees d.frame d.state (ChangeCode.popEnv s l.header.count (l.pos-s.base) top l.finish l.pos))
    (todoF : c.todo = .stmt popBranch :: afterIndentTasks (marker l.header.s.base a.n))
    (todoV : d.todo = .stmt (RootCode.rewrite ChangeCode.popBranch) :: afterIndentTasksV (RootCode.marker l.header.s.base a.n)) :
    ∃ t u, Path a c t ∧ RootTrace a inlineRoot (rootWrites a) [] d u ∧
      Stages.StatePair a (.afterSnapshot l.header.s.base) t (Projection.config S4Shape.V2.shapeRoot.locals.length u) ∧
      LineContext a t l s l.header.count depth ∧ IndentStack a t a.scratch l.header.count s.base ∧
      Inputs t (popTestEnv l.header.count 0 (l.pos-s.base) l.header.count false) ∧
      Inputs u (popTestEnv l.header.count 0 (l.pos-s.base) l.header.count false) ∧
      Inputs t (indentHeld (l.pos-s.base)) ∧
      t.todo = .stmt popLoop :: .stmt afterPop :: afterIndentTasks (marker l.header.s.base a.n) ∧
      u.todo = .stmt loop :: .stmt afterPopV :: afterIndentTasksV (RootCode.marker l.header.s.base a.n) ∧
      t.state.mem=c.state.mem ∧
      Inputs t [("refusal@6753",u32 0),("bad_col@6782",u32 1)] ∧
      Inputs u [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
  have initialF : Inputs c (popInitialEnv l.header.count (l.pos-s.base)) := by
    intro nv member
    simp only [popInitialEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact ctx.current.2.2.2.2.1 _ (by simp)
    · exact ctx.saved.2.2 _ (by simp)
    · exact agreeF _ _ (by simp [popAdmittedEnv,pushAdmittedEnv,equalEnv,nestedEnv,Symbolic.read,Option.toExcept])
  have initialV : Inputs d (popInitialEnv l.header.count (l.pos-s.base)) := by
    intro nv member
    have named : nv.1 ∈ Stages.readNames (.afterSnapshot l.header.s.base) := by
      simp only [popInitialEnv,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl|rfl|rfl <;> simp [Stages.readNames,Stages.coreNames]
    rw [←RootPairRead.named pair liveV nv.1 named]
    exact initialF nv member
  have paramsF : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ popSetupProtected := by
    simp [LaserFragment.fn_935,paramNames,popSetupProtected,admitProtected,tabProtected]
  have paramsV : ∀ n ∈ inlineRoot.params.flatMap paramNames, n ∈ popSetupProtected := by
    have same : inlineRoot.params.flatMap paramNames = LaserFragment.fn_935.params.flatMap paramNames := rfl
    rw [same]; exact paramsF
  obtain ⟨t,pathF,tailF,frameF,callersF,effectF,afterF⟩ := focus_read_path a c popSetupRoute popBranch
    (afterIndentTasks (marker l.header.s.base a.n)) ctx.current.2.1 todoF (agrees_of_inputs initialF)
    paramsF (level_lengths_sound ctx.current.1)
    (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (pop_setup_exec l.header.count (l.pos-s.base) _)
  obtain ⟨u,pathV,tailV,frameV,callersV,effectV,afterV⟩ := variant_focus_read_path (fetch := fun _ _ _ => .error "no reads") a d popSetupRoute (RootCode.rewrite ChangeCode.popBranch)
    (afterIndentTasksV (RootCode.marker l.header.s.base a.n)) liveV todoV (agrees_of_inputs initialV)
    paramsV (variant_level_lengths ctx.current.1 pair)
    (by intro state name idx field i value check mem initialized evaluated fetched; contradiction)
    (by
      have ran := FocusRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _)
        (S4Shape.V2.RootJoint.Indentation.focusReadRunV popSetupProtected levelLengths (fun _ _ _ => .error "no reads"))
        (focusReadRunV popSetupProtected levelLengths (fun _ _ _ => .error "no reads")) (by
          intro env stmt env' run
          obtain ⟨⟨after,out⟩,ran,result⟩ := Hoare.Symbolic.bind_ok.mp run
          cases result
          unfold focusReadRunV
          rw [CoreReadRewrite.execute RootCode.rewrite (CodeContext.inline_homomorphic _) S4Shape.V2.shapeRoot.locals inlineRoot.locals
            CallerDeclarations.root _ _ _ _ _ _ _ ran]
          rfl) levelLengths popSetupRoute ChangeCode.popBranch
        (ChangeCode.afterIndentTasks (Stages.marker l.header.s.base a.n)) _ _ _
        (S4Shape.V2.RootJoint.Indentation.Pop.setup_execV l.header.count (l.pos-s.base) _)
      simpa only [afterIndentTasksV,ChangeCode.afterIndentTasks,RootCode.marker,List.map_cons,CodeContext.task] using ran)
  have tInputs : Inputs t (popTestEnv l.header.count 0 (l.pos-s.base) l.header.count false) := by
    apply inputs_of_agrees afterF
    simp [popTestEnv,popInitialEnv,Symbolic.read,Option.toExcept]
  have uInputs : Inputs u (popTestEnv l.header.count 0 (l.pos-s.base) l.header.count false) := by
    apply inputs_of_agrees afterV
    simp [popTestEnv,setupEnvV,S4Shape.V2.RootJoint.Indentation.Pop.setupEnvV,popInitialEnv,Symbolic.read,Option.toExcept]
  have restrict : ∀ n ∈ popProtected, n ∈ popSetupProtected := by
    simp [popProtected,popSetupProtected,admitProtected,tabProtected]
  have paired := paired_reads pair liveV pathF pathV ⟨effectF.1.restrict restrict,effectF.2⟩ ⟨effectV.1.restrict restrict,effectV.2⟩
    ((tInputs ("count@5214",u64 l.header.count) (by simp [popTestEnv])).trans
      (uInputs ("count@5214",u64 l.header.count) (by simp [popTestEnv])).symm)
  have ctxT := ctx.read_same pathF effectF (by simp [popSetupProtected,admitProtected,tabProtected,LexState.values])
    (by simp [carryNames,popSetupProtected,admitProtected,tabProtected])
  have heldInitial : Inputs c (indentHeld (l.pos-s.base)) := by
    apply inputs_of_agrees agreeF
    simp [indentHeld,popAdmittedEnv,pushAdmittedEnv,equalEnv,nestedEnv,Symbolic.read,Option.toExcept]
  have held := read_inputs effectF frameF heldInitial (by simp [indentHeld,popSetupProtected,admitProtected,tabProtected])
  have codesF : Inputs c [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    apply inputs_of_agrees agreeF
    simp [popAdmittedEnv,pushAdmittedEnv,equalEnv,nestedEnv,Symbolic.read,Option.toExcept]
  have codesV : Inputs d [("refusal@6753",u32 0),("bad_col@6782",u32 1)] := by
    apply inputs_of_agrees agreeV
    simp [ChangeCode.popEnv,ChangeCode.pushEnv,equalEnv,nestedEnv,Symbolic.read,Option.toExcept]
  exact ⟨t,u,pathF,pathV,paired,ctxT,read_stack_move effectF stack,tInputs,uInputs,held,tailF,tailV,effectF.1.2.1,
    read_inputs effectF frameF codesF (by simp [popSetupProtected,admitProtected,tabProtected]),
    read_inputs effectV frameV codesV (by simp [popSetupProtected,admitProtected,tabProtected])⟩

#print axioms setup
end SInline.RootIndentation.Pop
