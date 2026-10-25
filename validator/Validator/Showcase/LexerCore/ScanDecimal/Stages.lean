import Validator.Showcase.LexerCore.ScanDecimal.Execution

/-!
[inferred] Small adapters retain actual pending tasks and the complete scan
write footprint while consuming the generic checked-execution rules.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact routing continuations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {c t : Config} {initial current : LexState}
  {start finish cursor next available : Nat} {ro : List Name}

 theorem number_names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames)
    (immutable : name ∉ scanMutable) : name ∈ numberKeep :=
  List.mem_append_left _ (readonly_names name member immutable)

 theorem number_readonly (name : Name) (member : name ∈ Scan.scanReadonly) : name ∈ numberKeep :=
  List.mem_append_left _ member

 theorem invariant_inputs (h : ScanInvariant a c initial current start finish cursor available) :
    Inputs c (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := by
  rcases h with ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,inputs,_⟩
  exact inputs

 theorem invariant_bounds (h : ScanInvariant a c initial current start finish cursor available) :
    start ≤ cursor ∧ cursor ≤ finish ∧ finish ≤ a.n ∧ a.n ≤ 16777214 ∧ current.base = initial.base := by
  rcases h with ⟨src,_,_,_,lower,upper,limit,_,_,base,_⟩
  exact ⟨lower,upper,limit,src.1.1.1,base⟩

 theorem split_seq {x y : Stmt} (live : LiveFrame LaserFragment.fn_934 c)
    (pending : c.todo = .stmt (.seq x y) :: tail) :
    ScanSplit.Path a initial start finish c {c with todo := .stmt x :: .stmt y :: tail} := by
  apply Split.Path.todoStep a live
  rw [←Split.restore_todo pending]
  rfl

 theorem local_read (agree : Agrees c.frame c.state e)
    (known : Symbolic.read e name = .ok value) : c.frame.read c.state name = .ok value :=
  agree name value known

 theorem values_names (nv : Name × Value) (member : nv ∈ current.values "s@1319") :
    nv.1 ∈ Scan.scanReadonly := by
  simp only [LexState.values,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp [Scan.scanReadonly]

 theorem input_list (reads : ∀ nv ∈ e, c.frame.read c.state nv.1 = .ok nv.2) : Inputs c e := reads

 theorem checked_stage (live : LiveFrame LaserFragment.fn_934 c)
    (pending : c.todo = .stmt stmt :: tail)
    (checked : Checked lexerS3 a stmt {c with todo := tail} .normal [] t)
    (frame : t.frame = c.frame) (effect : ReadEffect ro c.frame c.state t.state)
    (names : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      name ∉ scanMutable → name ∈ ro) :
    ScanSplit.Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧ t.todo = tail := by
  have path := checked_path (a := a) (initial := initial) (start := start) (finish := finish)
    (flow := .normal) (Split.live_todo live tail) checked frame effect names
  change ScanSplit.Path a initial start finish {c with todo := .stmt stmt :: tail} t at path
  rw [Split.restore_todo pending] at path
  refine ⟨path,Split.live_after live path.effect,?_⟩
  cases checked.segment <;> assumption

 theorem number_stage (live : LiveFrame LaserFragment.fn_934 c) (src : Source a c)
    (pending : c.todo = .stmt stmt :: tail) (inputs : Inputs c e)
    (run : numberExec a c.state.mem e stmt = .ok (e',.normal)) :
    ∃ t, ScanSplit.Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.todo = tail ∧ t.frame = c.frame ∧ ReadEffect numberKeep c.frame c.state t.state ∧
      Agrees t.frame t.state e' := by
  obtain ⟨t,hc,hf,he,ha,_⟩ := number_exec_sound a {c with todo := tail} stmt e e'
    live.shape live.distinct src (agrees_of_inputs inputs) run
  obtain ⟨path,after,todo⟩ := checked_stage live pending hc hf he number_names
  exact ⟨t,path,after,todo,hf,he,ha⟩

 theorem finite_stage (live : LiveFrame LaserFragment.fn_934 c) (src : Source a c)
    (pending : c.todo = .stmt stmt :: tail) (inputs : Inputs c e)
    (run : execControl (controlReadAtom LaserFragment.fn_934.locals ro (Scan.sourceLengths a)
        (byteFetch "b" a.source (a.n+64) c.state.mem)) LaserFragment.fn_934.locals ro
        (Scan.sourceLengths a) e stmt = .ok (e',.normal))
    (names : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      name ∉ scanMutable → name ∈ ro) :
    ∃ t, ScanSplit.Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.todo = tail ∧ t.frame = c.frame ∧ ReadEffect ro c.frame c.state t.state ∧
      Agrees t.frame t.state e' := by
  obtain ⟨t,hc,hf,he,ha⟩ := finite_checked a {c with todo := tail} stmt e e' ro
    (Split.live_todo live tail) src inputs run
  obtain ⟨path,after,todo⟩ := checked_stage live pending hc hf he names
  exact ⟨t,path,after,todo,hf,he,ha⟩

 theorem select_stage {prep yes no : Stmt} {cond : Expr} (live : LiveFrame LaserFragment.fn_934 c) (src : Source a c)
    (pending : c.todo = .stmt (.ite prep cond yes no) :: tail) (inputs : Inputs c e)
    (run : numberExec a c.state.mem e prep = .ok (e',.normal))
    (flag : Symbolic.eval e' (Scan.sourceLengths a) cond = .ok (.bool selected)) :
    ∃ t, ScanSplit.Path a initial start finish c t ∧ LiveFrame LaserFragment.fn_934 t ∧
      t.todo = .stmt (if selected then yes else no) :: tail ∧ t.frame = c.frame ∧
      ReadEffect numberKeep c.frame c.state t.state ∧ Agrees t.frame t.state e' := by
  let entry := {c with todo := .stmt prep :: .branch cond yes no :: tail}
  have enter : step lexerS3 c = .next entry := by
    rw [←Split.restore_todo pending]
    rfl
  have enterPath : ScanSplit.Path a initial start finish c entry := Split.Path.todoStep a live enter
  obtain ⟨p,path,pLive,pTodo,pFrame,pEffect,pAgree⟩ := number_stage
    (initial := initial) (start := start) (finish := finish)
    (Split.live_todo live _) src (c := entry) rfl inputs run
  have truth : evalBool p.frame p.state cond = .ok selected := by
    unfold evalBool
    rw [eval_sound pAgree (Scan.source_lengths (Scan.source_of_read src pFrame pEffect)) cond _ flag]
    rfl
  let target := {p with todo := .stmt (if selected then yes else no) :: tail}
  have branch : step lexerS3 p = .next target := by
    simp only [step,perform,pTodo,truth]
    rfl
  have full := enterPath.trans (path.trans (Split.Path.todoStep a pLive branch))
  exact ⟨target,full,Split.live_todo pLive _,rfl,pFrame,pEffect,pAgree⟩

end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
