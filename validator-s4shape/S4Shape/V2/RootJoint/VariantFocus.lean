import S4Shape.V2.RootJoint.VariantReadPrefix
import Validator.Showcase.LexerCore.RootIndentScan.Focus

-- @ref LLP 0002.003#118-s4-the-route — reuse S3's statement zipper for finite literal prefixes and their actual continuations.
namespace S4Shape.V2.RootJoint.Indentation.FocusV
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def Prefix (a : EntryInput) (c t : Config) : Prop :=
  ∃ count, Steps shapeProgram count c t ∧ AccessSafe shapeProgram a count c ∧
    ImmutablePreserved shapeProgram a c.state.mem t.state.mem ∧ t.frame = c.frame ∧ t.callers = c.callers
noncomputable def Prefix.count (h : Prefix a c t) : Nat := h.choose
theorem Prefix.steps (h : Prefix a c t) : Steps shapeProgram h.count c t := h.choose_spec.1
theorem Prefix.safe (h : Prefix a c t) : AccessSafe shapeProgram a h.count c := h.choose_spec.2.1
theorem Prefix.immutable (h : Prefix a c t) : ImmutablePreserved shapeProgram a c.state.mem t.state.mem := h.choose_spec.2.2.1
theorem Prefix.frame (h : Prefix a c t) : t.frame = c.frame := h.choose_spec.2.2.2.1
theorem Prefix.callers (h : Prefix a c t) : t.callers = c.callers := h.choose_spec.2.2.2.2

theorem Prefix.refl (a : EntryInput) (c : Config) : Prefix a c c :=
  ⟨0,.refl _,trivial,immutable_refl _ _ _,rfl,rfl⟩
theorem Prefix.trans (h : Prefix a c t) (k : Prefix a t u) : Prefix a c u :=
  ⟨h.count+k.count,h.steps.trans k.steps,access_safe_append h.steps h.safe k.safe,
    immutable_trans h.immutable k.immutable,k.frame.trans h.frame,k.callers.trans h.callers⟩
theorem Prefix.todoStep (a : EntryInput) (c : Config)
    (step_ : step shapeProgram c = .next {c with todo := todo}) : Prefix a c {c with todo := todo} := by
  refine ⟨1,.single step_,?_,immutable_refl _ _ _,rfl,rfl⟩
  simp only [AccessSafe,step_]
  exact ⟨Or.inl rfl,trivial⟩
theorem Prefix.checked (h : Checked shapeProgram a stmt c .normal [] t)
    (frame : t.frame = c.frame) : Prefix a {c with todo := .stmt stmt :: c.todo} t :=
  ⟨h.count,h.segment.path,h.safe,h.immutable,frame,by cases h.segment; assumption⟩
theorem Prefix.path (h : Prefix a c t) (effect : Effect shapeRoot c t (rootWrites a)) :
    VariantPath a shapeRoot (rootWrites a) [] c t := ⟨h.count,h.steps,h.safe,h.immutable,effect⟩

theorem focus_sound (a : EntryInput)
    (run : (Hoare.CoreRules.Symbolic.Env × σ) → Stmt → EvalM ((Hoare.CoreRules.Symbolic.Env × σ) × Option (List Value)))
    (lengths : Name → EvalM Value) (Rel : Frame → Showcase.FragmentV1.State → σ → Prop)
    (execute : ∀ env env' stmt c,
      LiveFrame shapeRoot c → Agrees c.frame c.state env.1 → Rel c.frame c.state env.2 →
      (∀ n, Sound (lengths n) (eval c.frame c.state (.len n))) → run env stmt = .ok (env',none) →
      ∃ t, Checked shapeProgram a stmt c .normal [] t ∧ t.frame = c.frame ∧
        LiveFrame shapeRoot t ∧ Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1)
    (route : Focus) : ∀ stmt rest env env' tasks c,
      LiveFrame shapeRoot c → Agrees c.frame c.state env.1 → Rel c.frame c.state env.2 →
      (∀ n, Sound (lengths n) (eval c.frame c.state (.len n))) →
      c.todo = .stmt stmt :: rest → focusRun run lengths route stmt rest env = .ok (env',tasks) →
      ∃ t, Prefix a c t ∧ t.todo = tasks ∧ LiveFrame shapeRoot t ∧
        Rel t.frame t.state env'.2 ∧ Agrees t.frame t.state env'.1 := by
  induction route with
  | here =>
    intro stmt rest env env' tasks c live agree rel lens todo result
    cases result
    exact ⟨c,Prefix.refl a c,todo,live,rel,agree⟩
  | left route ih =>
    intro stmt rest env env' tasks c live agree rel lens todo result
    cases stmt <;> simp only [focusRun] at result <;> try contradiction
    rename_i first second
    let d := {c with todo := .stmt first :: .stmt second :: rest}
    have walked : Prefix a c d := Prefix.todoStep a c (by
      simp only [step,perform,todo,performStmt,Pure.pure,Except.pure])
    obtain ⟨t,path,todo,live,rel,agree⟩ := ih first (.stmt second :: rest) env env' tasks d
      (Split.live_todo live _) agree rel lens rfl result
    exact ⟨t,walked.trans path,todo,live,rel,agree⟩
  | right route ih =>
    intro stmt rest env env' tasks c live agree rel lens todo result
    cases stmt <;> simp only [focusRun] at result <;> try contradiction
    rename_i first second
    rcases bind_ok.mp result with ⟨⟨middle,out⟩,ran,result⟩
    cases out with
    | some vs => contradiction
    | none =>
      let d := {c with todo := .stmt second :: rest}
      obtain ⟨m,checked,frame,mlive,mrel,magree⟩ := execute env middle first d
        (Split.live_todo live _) agree rel lens ran
      have walked : Prefix a c m := by
        have split := Prefix.todoStep a c (todo := .stmt first :: .stmt second :: rest) (by
          simp only [step,perform,todo,performStmt,Pure.pure,Except.pure])
        exact split.trans (Prefix.checked checked frame)
      have mtodo : m.todo = .stmt second :: rest := by cases checked.segment; assumption
      obtain ⟨t,path,todo,live,rel,agree⟩ := ih second rest middle env' tasks m mlive magree mrel
        (by simpa only [frame,d,Showcase.FragmentV1.eval] using lens) mtodo result
      exact ⟨t,walked.trans path,todo,live,rel,agree⟩
  | yes route ih =>
    intro stmt rest env env' tasks c live agree rel lens todo result
    cases stmt <;> simp only [focusRun] at result <;> try contradiction
    rename_i prep cond yes no
    rcases bind_ok.mp result with ⟨⟨middle,out⟩,ran,result⟩
    cases out with
    | some vs => contradiction
    | none =>
      rcases bind_ok.mp result with ⟨value,evaluated,result⟩
      rcases bind_ok.mp result with ⟨flag,boolean,result⟩
      let d := {c with todo := .branch cond yes no :: rest}
      obtain ⟨m,checked,frame,mlive,mrel,magree⟩ := execute env middle prep d
        (Split.live_todo live _) agree rel lens ran
      have walked : Prefix a c m := by
        have split := Prefix.todoStep a c (todo := .stmt prep :: .branch cond yes no :: rest) (by
          simp only [step,perform,todo,performStmt,Pure.pure,Except.pure])
        exact split.trans (Prefix.checked checked frame)
      have mtodo : m.todo = .branch cond yes no :: rest := by cases checked.segment; assumption
      have test : evalBool m.frame m.state cond = .ok flag := by
        unfold evalBool
        rw [eval_sound magree (by simpa only [frame,d,Showcase.FragmentV1.eval] using lens) _ _ evaluated]
        simpa only [Bind.bind,Except.bind] using boolean
      cases flag with
      | false => contradiction
      | true =>
        have branch := Prefix.todoStep a m (todo := .stmt yes :: rest) (by
          simp only [step,perform,mtodo,test,Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.false_eq_true,↓reduceIte])
        obtain ⟨t,path,todo,live,rel,agree⟩ := ih yes rest middle env' tasks
          {m with todo := .stmt yes :: rest} (Split.live_todo mlive _) magree mrel
          (by simpa only [frame,d,Showcase.FragmentV1.eval] using lens) rfl result
        exact ⟨t,walked.trans (branch.trans path),todo,live,rel,agree⟩
  | no route ih =>
    intro stmt rest env env' tasks c live agree rel lens todo result
    cases stmt <;> simp only [focusRun] at result <;> try contradiction
    rename_i prep cond yes no
    rcases bind_ok.mp result with ⟨⟨middle,out⟩,ran,result⟩
    cases out with
    | some vs => contradiction
    | none =>
      rcases bind_ok.mp result with ⟨value,evaluated,result⟩
      rcases bind_ok.mp result with ⟨flag,boolean,result⟩
      let d := {c with todo := .branch cond yes no :: rest}
      obtain ⟨m,checked,frame,mlive,mrel,magree⟩ := execute env middle prep d
        (Split.live_todo live _) agree rel lens ran
      have walked : Prefix a c m := by
        have split := Prefix.todoStep a c (todo := .stmt prep :: .branch cond yes no :: rest) (by
          simp only [step,perform,todo,performStmt,Pure.pure,Except.pure])
        exact split.trans (Prefix.checked checked frame)
      have mtodo : m.todo = .branch cond yes no :: rest := by cases checked.segment; assumption
      have test : evalBool m.frame m.state cond = .ok flag := by
        unfold evalBool
        rw [eval_sound magree (by simpa only [frame,d,Showcase.FragmentV1.eval] using lens) _ _ evaluated]
        simpa only [Bind.bind,Except.bind] using boolean
      cases flag with
      | true => contradiction
      | false =>
        have branch := Prefix.todoStep a m (todo := .stmt no :: rest) (by
          simp only [step,perform,mtodo,test,Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.false_eq_true,↓reduceIte])
        obtain ⟨t,path,todo,live,rel,agree⟩ := ih no rest middle env' tasks
          {m with todo := .stmt no :: rest} (Split.live_todo mlive _) magree mrel
          (by simpa only [frame,d,Showcase.FragmentV1.eval] using lens) rfl result
        exact ⟨t,walked.trans (branch.trans path),todo,live,rel,agree⟩

#print axioms focus_sound
end S4Shape.V2.RootJoint.Indentation.FocusV
