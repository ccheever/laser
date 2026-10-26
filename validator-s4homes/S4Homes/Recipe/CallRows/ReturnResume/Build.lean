import S4Homes.Recipe.CallRows.CallEntry.Tail

/-!
[observed] Call entry and return resumption use the same configured writer.
-- @ref LLP 0002.003#118-s4-the-route — share expression and statement writer transport.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
export CallEntry (appendTail appendTail_assoc Tail tail_pure tail_lift tail_bind
  tail_emit tail_freshLabel tail_addNode tail_if tail_forIn tail_constant tail_memoryAt
  tail_slot tail_normalize tail_signedExtend tail_readHome tail_writeHome tail_bufferPart
  tail_expression tail_spill tail_homePointer tail_prepareArgument tail_addCall tail_error
  tail_call tail_fieldAddress tail_statement isolate)
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
