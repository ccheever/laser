import S4Shape.V2.ScanValueSupport

-- @ref LLP 0002.003#118-s4-the-route — replay removed predicate assignments as exact source/target machine transitions.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1
open Hoare.CoreRules
open Hoare.CoreRules.Symbolic (Sound)
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem lookup_filter_other (env : Rewrite.Env) (name other : Name) (different : other ≠ name) :
    (env.filter (fun pair => pair.1 != name)).lookup other = env.lookup other := by
  induction env with
  | nil => rfl
  | cons pair env ih =>
    obtain ⟨key,replacement⟩ := pair
    by_cases same : other = key
    · subst key
      have keep : (other != name) = true := bne_iff_ne.mpr different
      simp only [List.filter_cons,keep,ite_true,List.lookup_cons,beq_self_eq_true]
    · have miss : (other == key) = false := beq_eq_false_iff_ne.mpr same
      by_cases removed : key = name
      · subst key
        simp only [List.filter_cons,bne_self_eq_false,Bool.false_eq_true,ite_false,List.lookup_cons,miss,ih]
      · have keep : (key != name) = true := bne_iff_ne.mpr removed
        simp only [List.filter_cons,keep,ite_true,List.lookup_cons,miss,ih]

/-- purePrep records an erased assignment as an expression over the untouched
target state. Existing aliases therefore keep their original snapshots, even
when the source overwrites a temporary referenced by an earlier alias. -/
theorem erased_assignment_reads (f : Frame) (s : State) (g : Frame) (t : State)
    (env : Rewrite.Env) (reads : SubstReads f s g t env)
    (lengths : ∀ name, Sound (eval f s (.len name)) (eval g t (.len name)))
    (separate : CellDistinct f) (binding : f.binding name = .ok b)
    (evaluated : eval f s expression = .ok value) :
    SubstReads f (s.setCell b.cell value) g t
      ((name,Rewrite.subst env expression) :: env.filter (fun pair => pair.1 != name)) := by
  intro other result success
  by_cases same : other = name
  · subst other
    have source := read_setCell_same (s := s) (v := value) binding
    have equal : result = value := (Except.ok.inj (source.symm.trans success)).symm
    subst result
    have target := subst_eval_sound f s g t env reads lengths expression value evaluated
    simpa [List.lookup] using target
  · have oldRead : f.read s other = .ok result := by
      rwa [read_setCell_other separate binding same] at success
    have target := reads other result oldRead
    have miss : (other == name) = false := beq_eq_false_iff_ne.mpr same
    simpa only [List.lookup_cons,miss,lookup_filter_other env name other same] using target

/-- This is an actual paired one-step execution, including source type checking.
The V2 side executes skip and keeps its scalar cells and public bytes unchanged. -/
theorem erased_assignment_replay (p q : Program) (c d : Config)
    (env : Rewrite.Env) (reads : SubstReads c.frame c.state d.frame d.state env)
    (lengths : ∀ name, Sound (eval c.frame c.state (.len name)) (eval d.frame d.state (.len name)))
    (separate : CellDistinct c.frame) (binding : c.frame.binding name = .ok b)
    (typed : b.decl.ty.accepts value = true)
    (evaluated : eval c.frame c.state expression = .ok value) :
    ∃ next,
      Steps p 1 {c with todo := .stmt (.assign name expression) :: c.todo} next ∧
      Steps q 1 {d with todo := .stmt .skip :: d.todo} d ∧
      next.frame = c.frame ∧ next.state.mem = c.state.mem ∧
      next.state.initialized = c.state.initialized ∧
      SubstReads next.frame next.state d.frame d.state
        ((name,Rewrite.subst env expression) :: env.filter (fun pair => pair.1 != name)) := by
  let next := {c with state := c.state.setCell b.cell value}
  have write : c.frame.write c.state name value = .ok next.state := by
    simp only [Frame.write,binding,typed,next,Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true]
  have first : step p {c with todo := .stmt (.assign name expression) :: c.todo} = .next next := by
    simp only [step,perform,performStmt,evaluated,write,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rfl
  exact ⟨next,.single first,.single (step_skip q d),rfl,rfl,rfl,
    erased_assignment_reads c.frame c.state d.frame d.state env reads lengths separate binding evaluated⟩

#print axioms erased_assignment_reads
#print axioms erased_assignment_replay
end S4Shape.V2.ScanValues
