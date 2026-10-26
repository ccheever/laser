import S4Shape.Callee.ReplaySyntax
import S4Shape.Callee.Lite

-- @ref LLP 0002.003#118-s4-the-route — evaluate syntax certificates for the five unchanged helpers and V2-lite callers.
namespace S4Shape.Callee.Round2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem punct_supported : BodySupported LaserFragment.fn_951 := by
  apply bodySupported_of_no_return_buffers
  exact returnBuffers_empty_of_direct _ (by decide +kernel)
theorem number_supported : BodySupported LaserFragment.fn_938 := by
  apply bodySupported_of_no_return_buffers
  simp only [LaserFragment.fn_938,returnBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append]

theorem template_supported : BodySupported LaserFragment.fn_947 := by
  apply bodySupported_of_no_return_buffers
  simp only [LaserFragment.fn_947,returnBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append]

theorem trimmed_supported : BodySupported LaserFragment.fn_950 := by
  apply bodySupported_of_no_return_buffers
  exact returnBuffers_empty_of_direct _ (by decide +kernel)
theorem declaration_supported : BodySupported LaserFragment.fn_948 := by
  apply bodySupported_of_no_return_buffers
  exact returnBuffers_empty_of_direct _ (by decide +kernel)
theorem vendor_supported : BodySupported LaserFragment.fn_949 := Lite.vendor_head_supported
theorem scan_supported : BodySupported LaserFragment.fn_934 := Lite.scan_head_supported
theorem root_supported : BodySupported LaserFragment.fn_935 := by
  apply bodySupported_of_no_return_buffers
  exact returnBuffers_empty_of_direct _ (by decide +kernel)

theorem punct_syntax : ordinarySyntaxSupported LaserFragment.fn_951 [] = true := by
  simp only [ordinarySyntaxSupported,LaserFragment.fn_951,syntaxBuffers,ordinaryWrites,
    annotationBuffers,clauseBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel
theorem number_syntax : ordinarySyntaxSupported LaserFragment.fn_938 [] = true := by
  simp only [ordinarySyntaxSupported,LaserFragment.fn_938,syntaxBuffers,ordinaryWrites,
    annotationBuffers,clauseBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel
theorem template_syntax : ordinarySyntaxSupported LaserFragment.fn_947 [] = true := by
  simp only [ordinarySyntaxSupported,LaserFragment.fn_947,syntaxBuffers,ordinaryWrites,
    annotationBuffers,clauseBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel
theorem trimmed_syntax : ordinarySyntaxSupported LaserFragment.fn_950 [] = true := by
  simp only [ordinarySyntaxSupported,LaserFragment.fn_950,syntaxBuffers,ordinaryWrites,
    annotationBuffers,clauseBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel
theorem declaration_syntax : ordinarySyntaxSupported LaserFragment.fn_948 [] = true := by
  simp only [ordinarySyntaxSupported,LaserFragment.fn_948,syntaxBuffers,ordinaryWrites,
    annotationBuffers,clauseBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel
theorem vendor_syntax : ordinarySyntaxSupported LaserFragment.fn_949 [] = true := by
  simp only [ordinarySyntaxSupported,LaserFragment.fn_949,syntaxBuffers,ordinaryWrites,
    annotationBuffers,clauseBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel
theorem scan_syntax : ordinarySyntaxSupported LaserFragment.fn_934 scanMutable = true := by
  simp only [ordinarySyntaxSupported,LaserFragment.fn_934,LaserFragment.stmt_934_0,syntaxBuffers,ordinaryWrites,
    annotationBuffers,clauseBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel
theorem root_syntax : ordinarySyntaxSupported LaserFragment.fn_935 [] = true := by
  simp only [ordinarySyntaxSupported,LaserFragment.fn_935,LaserFragment.stmt_935_0,syntaxBuffers,ordinaryWrites,
    annotationBuffers,clauseBuffers,V2.ScanValues.exprBuffers,
    List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel

theorem local_returns :
    hasLocalReturn LaserFragment.fn_951.body = true ∧
    hasLocalReturn LaserFragment.fn_938.body = true ∧
    hasLocalReturn LaserFragment.fn_947.body = true ∧
    hasLocalReturn LaserFragment.fn_950.body = true ∧
    hasLocalReturn LaserFragment.fn_948.body = true ∧
    hasLocalReturn LaserFragment.fn_949.body = true ∧
    hasLocalReturn LaserFragment.fn_934.body = true ∧
    hasLocalReturn LaserFragment.fn_935.body = true := by decide +kernel

theorem punct_buffers : bufferUses LaserFragment.fn_951 [] = true := by
  simp only [bufferUses,LaserFragment.fn_951,syntaxBuffers,annotationBuffers,
    clauseBuffers,V2.ScanValues.exprBuffers,List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel

theorem number_buffers : bufferUses LaserFragment.fn_938 ["b"] = true := by
  simp only [bufferUses,LaserFragment.fn_938,syntaxBuffers,annotationBuffers,
    clauseBuffers,V2.ScanValues.exprBuffers,List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel

theorem template_buffers : bufferUses LaserFragment.fn_947 ["b","toks"] = true := by
  simp only [bufferUses,LaserFragment.fn_947,syntaxBuffers,annotationBuffers,
    clauseBuffers,V2.ScanValues.exprBuffers,List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel

theorem trimmed_buffers : bufferUses LaserFragment.fn_950 ["b"] = true := by
  simp only [bufferUses,LaserFragment.fn_950,syntaxBuffers,annotationBuffers,
    clauseBuffers,V2.ScanValues.exprBuffers,List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel

theorem declaration_buffers : bufferUses LaserFragment.fn_948 ["b"] = true := by
  simp only [bufferUses,LaserFragment.fn_948,syntaxBuffers,annotationBuffers,
    clauseBuffers,V2.ScanValues.exprBuffers,List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel

theorem vendor_buffers : bufferUses LaserFragment.fn_949 ["b"] = true := by
  simp only [bufferUses,LaserFragment.fn_949,syntaxBuffers,annotationBuffers,
    clauseBuffers,V2.ScanValues.exprBuffers,List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel

theorem scan_buffers : bufferUses LaserFragment.fn_934 ["b","toks"] = true := by
  simp only [bufferUses,LaserFragment.fn_934,LaserFragment.stmt_934_0,syntaxBuffers,annotationBuffers,
    clauseBuffers,V2.ScanValues.exprBuffers,List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel

theorem root_buffers : bufferUses LaserFragment.fn_935 ["b","toks","refs","levels","saved"] = true := by
  simp only [bufferUses,LaserFragment.fn_935,LaserFragment.stmt_935_0,syntaxBuffers,annotationBuffers,
    clauseBuffers,V2.ScanValues.exprBuffers,List.flatMap_cons,List.flatMap_nil,List.nil_append]
  decide +kernel

#print axioms punct_syntax
#print axioms template_syntax
#print axioms scan_syntax
#print axioms root_syntax
end S4Shape.Callee.Round2
