import S4Shape.V2.Prep.CallOccurrences
import S4Shape.V2.Prep.RootEmitRows

-- @ref LLP 0002.003#118-s4-the-route — split the remaining root emission row into its exact five frozen occurrences; final EOF admission is already closed.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

inductive RootEmitSite where
  | snapshot | push | pop | newline | eofDedent | finalEof
  deriving DecidableEq

 def RootEmitSite.statement : RootEmitSite → Stmt
  | .snapshot => .call [] "emit" [.buffer "toks",.value (.local "$callArgument162"),.value (.local "$callArgument163"),
      .value (.local "$callArgument164"),.value (.local "$callArgument165"),.inout (LexState.names "s@5117")] ⟨"lexer.lsr",239,9,[]⟩
  | .push => .call [] "emit" [.buffer "toks",.value (.local "$callArgument196"),.value (.local "$callArgument197"),
      .value (.local "$callArgument198"),.value (.local "$callArgument199"),.inout (LexState.names "s@5117")] ⟨"lexer.lsr",257,9,[]⟩
  | .pop => .call [] "emit" [.buffer "toks",.value (.local "$callArgument244"),.value (.local "$callArgument245"),
      .value (.local "$callArgument246"),.value (.local "$callArgument247"),.inout (LexState.names "s@5117")] ⟨"lexer.lsr",272,13,[]⟩
  | .newline => .call [] "emit" [.buffer "toks",.value (.local "$callArgument311"),.value (.local "$callArgument312"),
      .value (.local "$callArgument313"),.value (.local "$callArgument318"),.inout (LexState.names "s@5117")] ⟨"lexer.lsr",315,9,[]⟩
  | .eofDedent => .call [] "emit" [.buffer "toks",.value (.local "$callArgument327"),.value (.local "$callArgument328"),
      .value (.local "$callArgument329"),.value (.local "$callArgument330"),.inout (LexState.names "s@5117")] ⟨"lexer.lsr",323,7,[]⟩
  | .finalEof => .call [] "emit" [.buffer "toks",.value (.local "$callArgument331"),.value (.local "$callArgument332"),
      .value (.local "$callArgument333"),.value (.local "$callArgument334"),.inout (LexState.names "s@5117")] ⟨"lexer.lsr",325,5,[]⟩

 theorem root_emit_occurrences_exact : rootEmitOccurrences =
    [RootEmitSite.statement .snapshot,RootEmitSite.statement .push,RootEmitSite.statement .pop,
      RootEmitSite.statement .newline,RootEmitSite.statement .eofDedent,RootEmitSite.statement .finalEof] := rfl

 theorem root_emit_source_site (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame) (pending : c.todo = .stmt (.call dst "emit" args site) :: rest) :
    ∃ occurrence : RootEmitSite, .call dst "emit" args site = occurrence.statement := by
  have member := root_emit_source_occurrence pre reached same pending
  rw [root_emit_occurrences_exact] at member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with h | h | h | h | h | h
  · exact ⟨.snapshot,h⟩
  · exact ⟨.push,h⟩
  · exact ⟨.pop,h⟩
  · exact ⟨.newline,h⟩
  · exact ⟨.eofDedent,h⟩
  · exact ⟨.finalEof,h⟩

 def RootEmitSourceRow (occurrence : RootEmitSite) : Prop :=
  ∀ (a : EntryInput) (entry c : Config) count, RootPre a entry →
    Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c →
    c.frame = entry.frame → ∀ rest, c.todo = .stmt occurrence.statement :: rest →
      EmitSiteFacts .root a entry c (rootWrites a)

 theorem root_final_eof_emit_source_row : RootEmitSourceRow .finalEof := by
  intro a entry c count pre reached same rest pending
  exact root_final_emit_source pre reached same pending rfl

 theorem root_other_emit_of_occurrence_rows
    (snapshot : RootEmitSourceRow .snapshot) (push : RootEmitSourceRow .push)
    (pop : RootEmitSourceRow .pop) (newline : RootEmitSourceRow .newline)
    (eofDedent : RootEmitSourceRow .eofDedent) : RootOtherEmitResources := by
  intro a entry c count pre reached same callers dst args site rest pending notFinal
  obtain ⟨occurrence,equal⟩ := root_emit_source_site pre reached same pending
  have exactTodo : c.todo = .stmt occurrence.statement :: rest := by rw [←equal]; exact pending
  cases occurrence with
  | snapshot => exact snapshot a entry c count pre reached same rest exactTodo
  | push => exact push a entry c count pre reached same rest exactTodo
  | pop => exact pop a entry c count pre reached same rest exactTodo
  | newline => exact newline a entry c count pre reached same rest exactTodo
  | eofDedent => exact eofDedent a entry c count pre reached same rest exactTodo
  | finalEof =>
    have isFinal : rootEofTarget (.call dst "emit" args site) = true := by rw [equal]; rfl
    rw [isFinal] at notFinal
    cases notFinal

#print axioms root_emit_source_site
#print axioms root_final_eof_emit_source_row
#print axioms root_other_emit_of_occurrence_rows
end S4Shape.Callee
