import S4Shape.V2.RootJoint.Calls

-- @ref LLP 0002.003#118-s4-the-route — invoke SemanticRows' helper refinements only after supplied call admission and caller resumption.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee (PreparedPair ResumeData)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem prepared_call {calleeWrites : EntryInput → Config → Addr → Prop} {mutableNames : List Name}
    (refines : S4Shape.Callee.FunctionRefines shapeProgram fn vn P calleeWrites mutableNames)
    (setup : PreparedPair shapeProgram fn vn P c d)
    (inputF : setup.entry.af = a) (inputV : setup.entry.av = a)
    (resume : ResumeData setup calleeWrites mutableNames R) :
    ∃ t u, Nonempty (S4Shape.Callee.Prefix lexerS3 a c t) ∧
      Nonempty (S4Shape.Callee.Prefix shapeProgram a d u) ∧ R t u ∧
      t.todo = setup.frozen.rest ∧ u.todo = setup.variant.rest := by
  let i := setup.entry
  obtain ⟨vs,f,v,n,k,runF,runV,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    refines i.af i.av i.frozen i.variant i.pre i.entries i.same i.contract i.pools
  obtain ⟨t,u,returnedF,returnedV,after⟩ := resume vs f v n k runF runV exit_
  obtain ⟨pathF⟩ := S4Shape.Callee.call_prefix setup.frozen runF safeF immutableF returnedF
  obtain ⟨pathV⟩ := S4Shape.Callee.call_prefix setup.variant runV safeV immutableV returnedV
  have scopeF : f.callers = i.frozen.callers := by cases runF <;> assumption
  have scopeV : v.callers = i.variant.callers := by cases runV <;> assumption
  exact ⟨t,u,⟨inputF ▸ pathF⟩,⟨inputV ▸ pathV⟩,after,
    (setup.frozen.resumed scopeF returnedF).2.1,(setup.variant.resumed scopeV returnedV).2.1⟩

theorem emit_function (emit : EmitRefines) : S4Shape.Callee.EmitRefines shapeProgram shapeEmit := emit

theorem scan_function (scan : ScanRefines) : S4Shape.Callee.ScanRefines shapeProgram shapeScan := scan

#print axioms prepared_call
end S4Shape.V2.RootJoint
