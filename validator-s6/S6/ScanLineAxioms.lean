import S6.ScanLine.Closed
import S6.ScanLine.EntryWrite

-- @ref LLP 0002.003.001#8-the-s6-pilot — audit the conditional and unconditional scan joints.
#print axioms S6.ScanLine.scan_line_normal
#print axioms S6.ScanLine.scan_line_trap
#print axioms S6.ScanLine.scan_line_normal_closed
#print axioms S6.ScanLine.scan_line_trap_closed
#print axioms S6.ScanLine.callees_of_helpers
#print axioms S6.ScanLine.callees_ready
#print axioms S6.ScanLine.emit_arguments
#print axioms S6.ScanLine.emit_callee_joint
#print axioms S6.ScanLine.emit_call_joint
#print axioms S6.ScanLine.classification_source
#print axioms S6.ScanLine.commit_joint
#print axioms S6.ScanLine.front_certificate
#print axioms S6.ScanLine.front_source
#print axioms S6.ScanLine.token_front_joint
#print axioms S6.ScanLine.vendor_context
#print axioms S6.ScanLine.dispatch_joint
#print axioms S6.ScanLine.whitespace_body
#print axioms S6.ScanLine.comment_body
#print axioms S6.ScanLine.token_body
#print axioms S6.ScanLine.body_joint
#print axioms S6.ScanLine.outer_loop_joint
#print axioms S6.ScanLine.identifier_selected
#print axioms S6.ScanLine.number_selected
#print axioms S6.ScanLine.quote_selected
#print axioms S6.ScanLine.template_selected
#print axioms S6.ScanLine.color_selected
#print axioms S6.ScanLine.punct_selected
#print axioms S6.ScanLine.state_write_value
#print axioms S6.ScanLine.state_write_other
#print axioms S6.ScanLine.state_field_write
#print axioms S6.ScanLine.state_of_field_write
#print axioms S6.ScanLine.lex_spans_state_literal
#print axioms S6.ScanLine.state_literal_path
#print axioms S6.ScanLine.state_literal_entry
#print axioms S6.ScanLine.state_literal_binding
