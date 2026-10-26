import S4Shape.V2.RootMemory.RecordByteLockstep

-- @ref LLP 0002.003#118-s4-the-route — relate both actual load/store models of a saved-to-live restoration iteration using public saved bytes.
namespace S4Shape.V2.RootMemory.CopyModelLockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootSplit.Recovery
set_option maxRecDepth 32768
set_option maxHeartbeats 2000000

theorem indent (buffers : RootBuffers a geometry) (same : PublicEqual (Public a) c d) (index : i < 5793) :
    PublicEqual (Public a) {c with state := copyWriteIndent a c.state i} {d with state := copyWriteIndent a d.state i} := by
  have value := RecordByteLockstep.indent buffers same .saved i index
  have stored := StoreLockstep.store_public_equal same (areaBuffer a .levels) (areaBuffer a .levels)
    indentField (address a .levels i 0) (indentField.ty.read c.state.mem (address a .saved i 0))
    ⟨"lexer.lsr",292,9,[]⟩ ⟨"lexer.lsr",292,9,[]⟩
  simpa only [copyWriteIndent,copyReadIndent,PublicEqual,Hoare.storedState,recordAccess,State.markInitialized,value] using stored

theorem iteration (buffers : RootBuffers a geometry) (same : PublicEqual (Public a) c d) (index : i < 5793) :
    PublicEqual (Public a) {c with state := copyModel a c.state i} {d with state := copyModel a d.state i} := by
  have first := indent buffers same index
  have value := RecordByteLockstep.attributes buffers first .saved i index
  have stored := StoreLockstep.store_public_equal first (areaBuffer a .levels) (areaBuffer a .levels)
    attributeField (address a .levels i 8) (attributeField.ty.read (copyWriteIndent a c.state i).mem (address a .saved i 8))
    ⟨"lexer.lsr",293,9,[]⟩ ⟨"lexer.lsr",293,9,[]⟩
  simpa only [copyModel,copyReadAttribute,PublicEqual,Hoare.storedState,recordAccess,State.markInitialized,value] using stored

#print axioms iteration
end S4Shape.V2.RootMemory.CopyModelLockstep
