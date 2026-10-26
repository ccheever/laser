import S4Shape.V2.ScanJoint.DecimalCallPoint

-- @ref LLP 0002.003#118-s4-the-route — distinguish the remaining number refinement/admission from the already-proved numeric and caller prefixes.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (BodyPoint LoadedPoint)
open S4Shape.Callee (PreparedPair ResumeData)

structure ReturnedData (cp : CallPoint o b r entry np) (f v : Config) (result : Bool) : Prop where
  invariant : ScanInvariant o.af f o.initial b.current o.start o.finish np.next o.available
  frozenEffect : Effect LaserFragment.fn_934 entry.frozen f (fun _ => False)
  variantEffect : Effect shapeScan entry.variant v (fun _ => False)
  frozenKnown : Inputs f (ScanDecimal.tokenEnv b.cursor np.next o.finish o.initial.base)
  variantKnown : Inputs v (ScanDecimal.tokenEnv b.cursor np.next o.finish o.initial.base)
  frozenResult : Inputs f [("$callResult206",.bool result)]
  variantResult : Inputs v [("$callResult206",.bool result)]
  frozenTodo : f.todo = callRest false o b
  variantTodo : v.todo = callRest true o b

/-- An explicit residual execution row, not one of the brief's permitted
emit/ident/vendor preparation assumptions. It is reduced to the unchanged
number helper and its actual preparation/resumption below. -/
def NumberInvocation : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : EntryPoint o b r) (np : NumberPoint o b r entry) (cp : CallPoint o b r entry np),
    ∃ f v result, PairedPath o cp.frozen cp.variant f v ∧ ReturnedData cp f v result

def NumberCalls : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : EntryPoint o b r) (np : NumberPoint o b r entry) (cp : CallPoint o b r entry np),
    ∃ setup : PreparedPair shapeProgram LaserFragment.fn_938 LaserFragment.fn_938
        S4Shape.Callee.NumberPre cp.frozen cp.variant,
      setup.entry.af = o.af ∧ setup.entry.av = o.av ∧
      ResumeData setup (fun _ _ _ => False) [] (fun f v => ∃ result, ReturnedData cp f v result)

theorem number_invocation (number : S4Shape.Callee.numberRow.Refines shapeProgram) (calls : NumberCalls) :
    NumberInvocation := by
  intro o b r entry np cp
  obtain ⟨setup,inputF,inputV,resume⟩ := calls o b r entry np cp
  obtain ⟨f,v,path,result,data⟩ := read_call number setup inputF inputV resume
  exact ⟨f,v,result,path,data⟩

#print axioms number_invocation
end S4Shape.V2.ScanJoint.Decimal
