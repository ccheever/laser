import SPromote.Headline

/-!
[inferred] Reuse the closed promotion source scope, including its actual
call-entry and return/resumption adapters. LinearUpgrade is in that closure.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain source memory provenance rather than inferring it from DataSafe.
-/
namespace SClean.SourceScope
open SPromote

def rows : PublicLowering.Rows :=
  ⟨ScopedIngress.ingress,
    public_next_of_frames (frame_scope_of_call_resume call_entry_scope return_resume_scope),
    ScopedTerminal.terminal⟩

theorem public_scope : SourcePublicScope := PublicLowering.source_public_scope rows

theorem access_scope : SPromote.SourceScope := source_scope_of_public public_scope

#print axioms public_scope
#print axioms access_scope
end SClean.SourceScope
