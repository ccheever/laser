import Layout.Dscan.Assembly
import Layout.Dscan.Probes
import Layout.Dscan.RelationChecks
import Layout.Dscan.TraceChecks
import Layout.Dscan.AccessChecks
import Layout.Dscan.TypingChecks
import Layout.Dscan.NonemptyTrace

/-! [observed] Design/freeze audit. The headline is conditional on all slices;
the future literal instance additionally needs a kernel acceptance proof.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the conditional assembly without asserting any open slice.
-/
namespace Layout.Dscan
#check Headline
#check Related
#print CodeRel
#check BlockFacts
#print AdapterSlice
#check Slices
#check InstanceStatement
#print Headline
#print InstanceStatement
#check headline_of_slices
#print axioms headline_of_slices
#print axioms lexer_layout_refines_of_instance
end Layout.Dscan
