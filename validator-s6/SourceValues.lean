import S6.SurfaceTyping
import Lean

-- @ref LLP 0002.003#4-sequence-gates-and-cost — export actual constants with kernel-typed printer certificates.
namespace S6.SourceExport

def boundFunction (constant value : String) (term : S6.Surface.Function)
    (_printer : term.print = value)
    (_typing : S6.Surface.Typing.function S6.Pilot.declarations S6.Pilot.fullProgram term = .ok ()) :
    String × String := (constant,value)

def boundDeclaration (constant value : String) (term : S6.Surface.RecordDecl)
    (_printer : term.print = value)
    (_typing : S6.Surface.Typing.declaration S6.Pilot.declarations term = true) :
    String × String := (constant,value)

end S6.SourceExport

def main : IO Unit := do
  let entries : List (String × String) := [
    S6.SourceExport.boundFunction "S6.Pilot.letterText"
      _root_.S6.Pilot.letterText _root_.S6.Pilot.letter _root_.S6.Pilot.letter_roundTrip
      _root_.S6.Surface.Typing.letter_typed,
    S6.SourceExport.boundFunction "S6.Pilot.digitText"
      _root_.S6.Pilot.digitText _root_.S6.Pilot.digit _root_.S6.Pilot.digit_roundTrip
      _root_.S6.Surface.Typing.digit_typed,
    S6.SourceExport.boundFunction "S6.Pilot.wordText"
      _root_.S6.Pilot.wordText _root_.S6.Pilot.word _root_.S6.Pilot.word_roundTrip
      _root_.S6.Surface.Typing.word_typed,
    S6.SourceExport.boundFunction "S6.Pilot.atText"
      _root_.S6.Pilot.atText _root_.S6.Pilot.atFn _root_.S6.Pilot.at_roundTrip
      _root_.S6.Surface.Typing.atFn_typed,
    S6.SourceExport.boundFunction "S6.Pilot.identEndText"
      _root_.S6.Pilot.identEndText _root_.S6.Pilot.identEnd _root_.S6.Pilot.ident_end_roundTrip
      _root_.S6.Surface.Typing.identEnd_typed,
    S6.SourceExport.boundFunction "S6.Pilot.frameText"
      _root_.S6.Pilot.frameText _root_.S6.Pilot.frame _root_.S6.Pilot.frame_roundTrip
      _root_.S6.Surface.Typing.frame_typed,
    S6.SourceExport.boundFunction "S6.Pilot.templateEndText"
      _root_.S6.Pilot.templateEndText _root_.S6.Pilot.templateEnd _root_.S6.Pilot.template_end_roundTrip
      _root_.S6.Surface.Typing.templateEnd_typed,
    S6.SourceExport.boundFunction "S6.Pilot.emitText"
      _root_.S6.Pilot.emitText _root_.S6.Pilot.emit _root_.S6.Pilot.emit_roundTrip
      _root_.S6.Surface.Typing.emit_typed,
    S6.SourceExport.boundDeclaration "S6.Pilot.tokenDeclText"
      _root_.S6.Pilot.tokenDeclText _root_.S6.Pilot.tokenDecl _root_.S6.Pilot.tokenDecl_roundTrip
      _root_.S6.Surface.Typing.tokenDecl_typed,
    S6.SourceExport.boundDeclaration "S6.Pilot.stateDeclText"
      _root_.S6.Pilot.stateDeclText _root_.S6.Pilot.stateDecl _root_.S6.Pilot.stateDecl_roundTrip
      _root_.S6.Surface.Typing.stateDecl_typed,
    S6.SourceExport.boundFunction "S6.Pilot.hexFnText"
      _root_.S6.Pilot.hexFnText _root_.S6.Pilot.hexFn _root_.S6.Pilot.hex_roundTrip
      _root_.S6.Surface.Typing.hexFn_typed,
    S6.SourceExport.boundFunction "S6.Pilot.spaceFnText"
      _root_.S6.Pilot.spaceFnText _root_.S6.Pilot.spaceFn _root_.S6.Pilot.space_roundTrip
      _root_.S6.Surface.Typing.spaceFn_typed,
    S6.SourceExport.boundFunction "S6.Pilot.declarationText"
      _root_.S6.Pilot.declarationText _root_.S6.Pilot.declaration _root_.S6.Pilot.declaration_roundTrip
      _root_.S6.Surface.Typing.declaration_typed,
    S6.SourceExport.boundFunction "S6.Pilot.vendorEndText"
      _root_.S6.Pilot.vendorEndText _root_.S6.Pilot.vendorEnd _root_.S6.Pilot.vendor_end_roundTrip
      _root_.S6.Surface.Typing.vendorEnd_typed,
    S6.SourceExport.boundFunction "S6.Pilot.trimmedEndText"
      _root_.S6.Pilot.trimmedEndText _root_.S6.Pilot.trimmedEnd _root_.S6.Pilot.trimmed_end_roundTrip
      _root_.S6.Surface.Typing.trimmedEnd_typed,
    S6.SourceExport.boundFunction "S6.Pilot.punctText"
      _root_.S6.Pilot.punctText _root_.S6.Pilot.punct _root_.S6.Pilot.punct_roundTrip
      _root_.S6.Surface.Typing.punct_typed,
    S6.SourceExport.boundFunction "S6.Pilot.thresholdDigitText"
      _root_.S6.Pilot.thresholdDigitText _root_.S6.Pilot.thresholdDigit _root_.S6.Pilot.threshold_digit_roundTrip
      _root_.S6.Surface.Typing.thresholdDigit_typed,
    S6.SourceExport.boundFunction "S6.Pilot.numberOverflowsText"
      _root_.S6.Pilot.numberOverflowsText _root_.S6.Pilot.numberOverflows _root_.S6.Pilot.number_overflows_roundTrip
      _root_.S6.Surface.Typing.numberOverflows_typed,
    S6.SourceExport.boundFunction "S6.Pilot.scanLineText"
      _root_.S6.Pilot.scanLineText _root_.S6.Pilot.scanLine _root_.S6.Pilot.scan_line_roundTrip
      _root_.S6.Surface.Typing.scanLine_typed,
    S6.SourceExport.boundFunction "S6.Pilot.lexSpansText"
      _root_.S6.Pilot.lexSpansText _root_.S6.Pilot.lexSpans _root_.S6.Pilot.lex_spans_roundTrip
      _root_.S6.Surface.Typing.lexSpans_typed,
    S6.SourceExport.boundDeclaration "S6.Pilot.refusalDeclText"
      _root_.S6.Pilot.refusalDeclText _root_.S6.Pilot.refusalDecl _root_.S6.Pilot.refusalDecl_roundTrip
      _root_.S6.Surface.Typing.refusalDecl_typed,
    S6.SourceExport.boundDeclaration "S6.Pilot.levelDeclText"
      _root_.S6.Pilot.levelDeclText _root_.S6.Pilot.levelDecl _root_.S6.Pilot.levelDecl_roundTrip
      _root_.S6.Surface.Typing.levelDecl_typed,
    S6.SourceExport.boundDeclaration "S6.Pilot.lexOutDeclText"
      _root_.S6.Pilot.lexOutDeclText _root_.S6.Pilot.lexOutDecl _root_.S6.Pilot.lexOutDecl_roundTrip
      _root_.S6.Surface.Typing.lexOutDecl_typed]
  IO.println (Lean.Json.compress (.arr (entries.map (fun (name,value) =>
    Lean.Json.mkObj [("constant",.str name),("value",.str value)])).toArray))
