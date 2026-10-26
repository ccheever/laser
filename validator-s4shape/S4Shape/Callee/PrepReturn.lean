import S4Shape.Callee.PrepBudget

/-!
[inferred] Restore scalar alignment through actual checked result assignment.
The caller map correspondence is an entry-construction fact; the callee's
ExitPair then supplies all caller-cell values, including mutated inout fields.
-- @ref LLP 0002.003#118-s4-the-route — resume the actual caller frames after a refined callee returns.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false

theorem binding_declarations_equal {f g : Frame} (shape : f.bindings.map (·.decl) = g.bindings.map (·.decl))
    (name : Name) : (f.binding name).map (·.decl) = (g.binding name).map (·.decl) := by
  have found := congrArg (fun ds : List Local => ds.find? (·.name == name)) shape
  simp only [List.find?_map,Function.comp_def] at found
  simp only [Frame.binding]
  cases hf : f.bindings.find? (·.decl.name == name) <;>
    cases hg : g.bindings.find? (·.decl.name == name) <;>
    simp_all [Option.toExcept,Except.map]

theorem reads_equal_of_cells (shape : f.bindings.map (·.decl) = g.bindings.map (·.decl))
    (cells : ∀ name b e, f.binding name = .ok b → g.binding name = .ok e →
      s.cells b.cell = t.cells e.cell) : ReadEqual f s g t := by
  intro name
  have declarations := binding_declarations_equal shape name
  cases source : f.binding name <;> cases target : g.binding name <;>
    simp only [source,target,Except.map] at declarations
  all_goals try {cases declarations}
  all_goals simp only [Frame.read,source,target,Bind.bind,Except.bind]
  case error.error => exact congrArg Except.error (Except.error.inj declarations)
  case ok.ok b e => rw [cells name b e source target]

theorem assignValues_related
    (shape : f.bindings.map (·.decl) = g.bindings.map (·.decl))
    (distinctF : Hoare.CellDistinct f) (distinctV : Hoare.CellDistinct g)
    (reads : ReadEqual f s g t) (assigned : assignValues f s names values = .ok finalF) :
    ∃ finalV, assignValues g t names values = .ok finalV ∧ ReadEqual f finalF g finalV := by
  induction names generalizing s t values finalF with
  | nil =>
    cases values with
    | nil => cases assigned; exact ⟨t,rfl,reads⟩
    | cons value values => simp only [assignValues] at assigned; contradiction
  | cons name names ih =>
    cases values with
    | nil => simp only [assignValues] at assigned; contradiction
    | cons value values =>
      cases first : f.write s name value with
      | error message => simp only [assignValues,first,Bind.bind,Except.bind] at assigned; contradiction
      | ok middleF =>
        have tail : assignValues f middleF names values = .ok finalF := by
          simpa only [assignValues,first,Bind.bind,Except.bind] using assigned
        obtain ⟨b,source,_,_,typed,middleEq⟩ := Frames.write_effect f s middleF name value first
        have declarations := binding_declarations_equal shape name
        cases target : g.binding name with
        | error message => simp only [source,target,Except.map] at declarations; contradiction
        | ok e =>
          have decl : b.decl = e.decl := by
            simpa only [source,target,Except.map,Except.ok.injEq] using declarations
          have typedV : e.decl.ty.accepts value = true := by rw [← decl]; exact typed
          have written : g.write t name value = .ok (t.setCell e.cell value) := by
            simp only [Frame.write,target,typedV,Bind.bind,Except.bind,ite_true,Pure.pure,Except.pure]
          have readsMid : ReadEqual f middleF g (t.setCell e.cell value) := by
            rw [middleEq]
            exact paired_assignment_reads reads distinctF distinctV source target value
          obtain ⟨finalV,last,paired⟩ := ih readsMid tail
          exact ⟨finalV,by simp only [assignValues,written,Bind.bind,Except.bind,last],paired⟩

/-- Checked source return implies checked target return when the two suspended
callers have corresponding declarations and equal pre-assignment scalar reads.
No target return success is hidden among the premises. -/
theorem returnValues_related
    (results : u.frame.results = t.frame.results)
    (sourceStack : t.callers = callerF :: olderF) (targetStack : u.callers = callerV :: olderV)
    (destinations : callerV.destinations = callerF.destinations)
    (shape : callerF.frame.bindings.map (·.decl) = callerV.frame.bindings.map (·.decl))
    (distinctF : Hoare.CellDistinct callerF.frame) (distinctV : Hoare.CellDistinct callerV.frame)
    (reads : ReadEqual callerF.frame t.state callerV.frame u.state)
    (returned : returnValues t values = .ok (.next resumedF)) :
    ∃ resumedV, returnValues u values = .ok (.next resumedV) ∧
      ReadEqual resumedF.frame resumedF.state resumedV.frame resumedV.state ∧
      resumedV.frame = callerV.frame ∧ resumedV.todo = callerV.rest ∧ resumedV.callers = olderV := by
  obtain ⟨saved,older,stack,arity,typed,assigned,frameEq,todoEq,callersEq⟩ :=
    Frames.returnValues_next t resumedF values returned
  have same := List.cons.inj (stack.symm.trans sourceStack)
  obtain ⟨rfl,rfl⟩ := same
  obtain ⟨stateV,assignedV,paired⟩ := assignValues_related shape distinctF distinctV reads assigned
  let resumedV : Config := ⟨stateV,callerV.frame,callerV.rest,olderV⟩
  refine ⟨resumedV,?_,?_,rfl,rfl,rfl⟩
  · simp only [returnValues,results,arity,typed,bne_self_eq_false,Bool.not_true,Bool.or_self,
      Bool.false_eq_true,ite_false,targetStack,destinations,assignedV,Bind.bind,Except.bind,
      Pure.pure,Except.pure,resumedV]
  · simpa only [resumedV,frameEq] using paired

def CallerCellsAligned (setup : PreparedPair q fn vn P c d) : Prop :=
  ∀ name b e, c.frame.binding name = .ok b → d.frame.binding name = .ok e →
    setup.entry.entries.cells.rename b.cell = e.cell

theorem caller_reads_of_exit {writes : EntryInput → Config → Addr → Prop} (setup : PreparedPair q fn vn P c d)
    (aligned : CallerCellsAligned setup)
    (shape : c.frame.bindings.map (·.decl) = d.frame.bindings.map (·.decl))
    (exit_ : ExitPair fn vn (Public setup.entry.af) (writes setup.entry.af setup.entry.frozen)
      mutable setup.entry.frozen setup.entry.variant setup.entry.entries t u) :
    ReadEqual c.frame t.state d.frame u.state := by
  apply reads_equal_of_cells shape
  intro name b e source target
  obtain ⟨_,_,_,actual,_,_,_,_,_,callers⟩ := Frames.prepareCall_preserves lexerS3
    {c with todo := setup.frozen.rest} {setup.entry.frozen with todo := [.stmt fn.body]}
    setup.frozen.destinations setup.frozen.name setup.frozen.arguments setup.frozen.prepared
  have owned : setup.entry.entries.cells.owns b.cell := by
    apply setup.entry.entries.cells.callers ⟨c.frame,setup.frozen.rest,setup.frozen.destinations⟩
    · rw [callers]; simp
    · exact Hoare.binding_member source
  have values := exit_.2.2.1 b.cell owned
  rw [aligned name b e source target] at values
  exact values

theorem return_publicEqual
    (paired : PublicEqual visible t u)
    (source : returnValues t vs = .ok (.next resumedF))
    (target : returnValues u vs = .ok (.next resumedV)) : PublicEqual visible resumedF resumedV := by
  have first := Frames.returnValues_preserves t resumedF vs source
  have second := Frames.returnValues_preserves u resumedV vs target
  intro addr public_
  simpa only [first.1,first.2.1,second.1,second.2.1] using paired addr public_

#print axioms assignValues_related
#print axioms returnValues_related
#print axioms caller_reads_of_exit
end S4Shape.Callee
