import S4Shape.V2.ScanJoint.DecimalNoExponent

-- @ref LLP 0002.003#115-for-ccheever — expose only the accepted-exponent tail after the actual entry and three numeric loops.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open ScanProgress (BodyPoint LoadedPoint)

/-- This remains an execution sub-row, unlike the permitted prepared-call
relations. Both real overflow tasks and all numeric facts are supplied by
the proved NumberPoint; no numeric prefix is assumed by this residual. -/
def ExponentTail : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : EntryPoint o b r) (np : NumberPoint o b r entry),
    np.exponent = true → TailResult o b np.frozen np.variant

theorem decimal_loaded (emit : EmitRefines) (emits : EmitCalls) (tail : ExponentTail) :
    LoadedRoute ScanProgress.Decimal := by
  intro o b r selected
  obtain ⟨entry⟩ := decimal_entry o b r selected
  obtain ⟨np⟩ := number_point o b r entry selected
  have result : TailResult o b np.frozen np.variant := by
    cases accepted : np.exponent
    · exact no_exponent emit emits o b r entry np accepted
    · exact tail o b r entry np accepted
  have prefix_ := entry.path.trans np.path
  rcases result with ⟨f,v,path,finish⟩ | ⟨h,path,larger⟩
  · exact Or.inl ⟨f,v,prefix_.trans path,finish⟩
  · exact Or.inr ⟨h,prefix_.trans path,larger⟩

theorem decimal (emit : EmitRefines) (emits : EmitCalls) (tail : ExponentTail) :
    Route ScanProgress.Decimal := route_of_loaded (decimal_loaded emit emits tail)

#print axioms no_exponent
#print axioms decimal
end S4Shape.V2.ScanJoint.Decimal
