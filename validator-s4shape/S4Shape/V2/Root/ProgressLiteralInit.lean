import S4Shape.V2.Root.ProgressLiteralInitScalar

/-!
[inferred] Execute the two actual scalar initialization subtrees, including
administrative sequencing, from every admissible Started variant entry.
-- @ref LLP 0002.003#118-s4-the-route — literal statements supply the initial protected prefix.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 600000
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

/-- Administrative sequence expansion does not inspect the program. -/
def sequence_prefix (a : EntryInput) (c : Config) (left right : Stmt) (rest : List Task)
    (todo : c.todo = .stmt (.seq left right) :: rest) :
    ReplayPrefix a c {c with todo := .stmt left :: .stmt right :: rest} :=
  .single a _ _ (by simp [step,perform,todo,performStmt,Pure.pure,Except.pure])
    (Or.inl rfl) (fun _ _ _ _ _ => rfl)

theorem scalar_prefix (a : EntryInput) (c : Config) (stmt : Stmt) (rest : List Task)
    (env finalEnv : Symbolic.Env) (lengths : Name → EvalM Value)
    (live : LiveFrame shapeRoot c) (todo : c.todo = .stmt stmt :: rest)
    (agree : Symbolic.Agrees c.frame c.state env)
    (lens : ∀ name, Symbolic.Sound (lengths name) (eval c.frame c.state (.len name)))
    (executed : Symbolic.exec shapeRoot.locals (shapeRoot.params.flatMap paramNames)
      lengths env stmt = .ok (finalEnv,none)) :
    ∃ t, Nonempty (ReplayPrefix a c t) ∧ LiveFrame shapeRoot t ∧
      Symbolic.Agrees t.frame t.state finalEnv ∧ t.todo = rest ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized := by
  obtain ⟨t,checked,frame,effect,agrees⟩ := Symbolic.exec_sound shapeProgram a stmt
    {c with todo := rest} live.shape live.distinct agree lens executed
  have restored : {c with todo := .stmt stmt :: rest} = c := Split.restore_todo todo
  have path : Steps shapeProgram checked.count c t := by
    simpa only [restored] using checked.segment.path
  have safe : AccessSafe shapeProgram a checked.count c := by
    simpa only [restored] using checked.safe
  have scope : t.callers = c.callers := by cases checked.segment <;> assumption
  have pending : t.todo = rest := by cases checked.segment <;> assumption
  exact ⟨t,⟨⟨checked.count,path,safe,checked.immutable⟩⟩,
    live.local frame scope effect,agrees,pending,frame,scope,effect.2.1,effect.2.2.1⟩

theorem scalar_parts (a : EntryInput) (hn : a.n ≤ 16777214)
    (hc : 2*a.n+1 ≤ a.tokenCapacity) (hcap : a.tokenCapacity < 2^53) : ∃ mid,
    Symbolic.exec shapeRoot.locals (shapeRoot.params.flatMap paramNames)
      (RootSplit.Init.lengths a) (RootSplit.Init.env a) first = .ok (mid,none) ∧
    Symbolic.exec shapeRoot.locals (shapeRoot.params.flatMap paramNames)
      (RootSplit.Init.lengths a) mid second = .ok (scalarEnv a,none) := by
  have executed := scalar_exec a hn hc hcap
  change (do
    let (e,out) ← Symbolic.exec shapeRoot.locals (shapeRoot.params.flatMap paramNames)
      (RootSplit.Init.lengths a) (RootSplit.Init.env a) first
    match out with
    | some vs => pure (e,some vs)
    | none => (Symbolic.exec shapeRoot.locals (shapeRoot.params.flatMap paramNames)
        (RootSplit.Init.lengths a) e second)) = .ok (scalarEnv a,none) at executed
  obtain ⟨⟨mid,out⟩,one,two⟩ := Symbolic.bind_ok.mp executed
  cases out with
  | none => exact ⟨mid,one,two⟩
  | some vs => simp [Bind.bind,Except.bind,Pure.pure,Except.pure] at two

private theorem entry_buffer_eq (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d)
    (name : Name) (member : name ∈ ["b","toks","refs","levels","saved"]) :
    c.frame.buffer name = d.frame.buffer name := by
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl
  · exact entries.buffers ⟨"b","u8",false⟩ (by decide +kernel)
  · exact entries.buffers ⟨"toks","Token",true⟩ (by decide +kernel)
  · exact entries.buffers ⟨"refs","Refusal",true⟩ (by decide +kernel)
  · exact entries.buffers ⟨"levels","Level",true⟩ (by decide +kernel)
  · exact entries.buffers ⟨"saved","Level",true⟩ (by decide +kernel)

theorem initial_lengths (a : EntryInput) (c d : Config) (pre : RootPre a c)
    (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d) :
    ∀ name, Symbolic.Sound (RootSplit.Init.lengths a name) (eval d.frame d.state (.len name)) := by
  obtain ⟨_,m,contract,start⟩ := pre
  have canonical := RootSplit.Init.entry_config start
  have frozenLens := RootSplit.Init.lengths_sound (RootSplit.Init.buffers contract)
  intro name value checked
  have recognized : name ∈ ["b","toks","refs","levels","saved"] := by
    by_cases b : name = "b"
    · simp only [b,List.mem_cons,true_or]
    by_cases toks : name = "toks"
    · simp only [toks,List.mem_cons,true_or,or_true]
    by_cases refs : name = "refs"
    · simp only [refs,List.mem_cons,true_or,or_true]
    by_cases levels : name = "levels"
    · simp only [levels,List.mem_cons,true_or,or_true]
    by_cases saved : name = "saved"
    · simp only [saved,List.mem_cons,true_or,or_true]
    simp only [RootSplit.Init.lengths,b,toks,refs,levels,saved,or_self,↓reduceIte] at checked
    cases checked
  have source : eval c.frame c.state (.len name) = .ok value := by
    rw [canonical]
    exact frozenLens name value checked
  have descriptor := entry_buffer_eq entries name recognized
  simpa only [eval,descriptor] using source

/-- Concrete endpoint after both scalar subtrees. The next pending statement
is the literal two-store region; no root completion is assumed. -/
structure StoresReady (a : EntryInput) (before after : Config) : Prop where
  live : LiveFrame shapeRoot after
  agree : Symbolic.Agrees after.frame after.state (scalarEnv a)
  todo : after.todo = [.stmt stores,.stmt afterStores]
  frame : after.frame = before.frame
  callers : after.callers = before.callers
  memory : after.state.mem = before.state.mem
  initialized : after.state.initialized = before.state.initialized

theorem initial_scalars (af av : EntryInput) (c d : Config) (pre : RootPre af c)
    (entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d) (started : Started d) :
    ∃ u, Nonempty (ReplayPrefix av d u) ∧ StoresReady af d u := by
  obtain ⟨_,m,contract,start⟩ := pre
  have pre' : RootPre af c := ⟨rfl,m,contract,start⟩
  have canonical := RootSplit.Init.entry_config start
  have sourceInputs : Inputs c (RootSplit.Init.env af) := by
    rw [canonical]
    exact RootSplit.Init.inputs af m
  have inputs : Inputs d (RootSplit.Init.env af) := by
    intro nv member
    have formal : nv.1 ∈ LaserFragment.fn_935.params.flatMap paramNames := by
      change nv ∈ [("n@4773",u64 af.n),("tok_cap@4807",u64 af.tokenCapacity)] at member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl
      · change "n@4773" ∈ LaserFragment.fn_935.params.flatMap paramNames
        decide +kernel
      · change "tok_cap@4807" ∈ LaserFragment.fn_935.params.flatMap paramNames
        decide +kernel
    rw [← entries.formals nv.1 formal]
    exact sourceInputs nv member
  obtain ⟨mid,one,two⟩ := scalar_parts af contract.1 contract.2.1 contract.2.2.1
  let rest1 : Stmt := .seq second (.seq stores afterStores)
  let d0 := {d with todo := [.stmt first,.stmt rest1]}
  let p0 : ReplayPrefix av d d0 := sequence_prefix av d first rest1 []
    (by simpa only [Started,root_shape] using started)
  have live0 : LiveFrame shapeRoot d0 := Split.live_todo entries.variantReady.live _
  have lens0 := initial_lengths af c d pre' entries
  obtain ⟨u1,⟨p1⟩,l1,e1,t1,f1,s1,m1,i1⟩ := scalar_prefix av d0 first [.stmt rest1]
    (RootSplit.Init.env af) mid (RootSplit.Init.lengths af) live0 rfl (agrees_of_inputs inputs) lens0 one
  let rest2 : Stmt := .seq stores afterStores
  let d1 := {u1 with todo := [.stmt second,.stmt rest2]}
  let q1 : ReplayPrefix av u1 d1 := sequence_prefix av u1 second rest2 [] t1
  have ld1 : LiveFrame shapeRoot d1 := Split.live_todo l1 _
  have lens1 : ∀ name, Symbolic.Sound (RootSplit.Init.lengths af name) (eval d1.frame d1.state (.len name)) := by
    intro name
    simpa only [d1,f1,eval] using lens0 name
  obtain ⟨u2,⟨p2⟩,l2,e2,t2,f2,s2,m2,i2⟩ := scalar_prefix av d1 second [.stmt rest2]
    mid (scalarEnv af) (RootSplit.Init.lengths af) ld1 rfl e1 lens1 two
  let u := {u2 with todo := [.stmt stores,.stmt afterStores]}
  let q2 : ReplayPrefix av u2 u := sequence_prefix av u2 stores afterStores [] t2
  exact ⟨u,⟨p0.trans (p1.trans (q1.trans (p2.trans q2)))⟩,
    ⟨Split.live_todo l2 _,e2,rfl,f2.trans f1,s2.trans s1,m2.trans m1,i2.trans i1⟩⟩

#print axioms initial_scalars
end S4Shape.V2.RootProgress.Literal
