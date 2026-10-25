import Validator.Showcase.LexerLeaf.Scanners.AtCall
import Validator.Showcase.LexerLeaf.Scanners.AtInvoke
import Validator.Showcase.LexerLeaf.Scanners.Common
import Validator.Showcase.LexerLeaf.Scanners.FrameCall
import Validator.Showcase.LexerLeaf.Scanners.FrameInvoke
import Validator.Showcase.LexerLeaf.Scanners.FramePrepare
import Validator.Showcase.LexerLeaf.Scanners.IdentAllocate
import Validator.Showcase.LexerLeaf.Scanners.IdentCall
import Validator.Showcase.LexerLeaf.Scanners.IdentEnd
import Validator.Showcase.LexerLeaf.Scanners.IdentFacts
import Validator.Showcase.LexerLeaf.Scanners.IdentFrame
import Validator.Showcase.LexerLeaf.Scanners.IdentInvoke
import Validator.Showcase.LexerLeaf.Scanners.IdentLocals
import Validator.Showcase.LexerLeaf.Scanners.IdentLoop
import Validator.Showcase.LexerLeaf.Scanners.IdentParts
import Validator.Showcase.LexerLeaf.Scanners.IdentPrep
import Validator.Showcase.LexerLeaf.Scanners.IdentReady
import Validator.Showcase.LexerLeaf.Scanners.NumberBounds
import Validator.Showcase.LexerLeaf.Scanners.NumberGuards
import Validator.Showcase.LexerLeaf.Scanners.NumberOverflows
import Validator.Showcase.LexerLeaf.Scanners.NumberSyntax
import Validator.Showcase.LexerLeaf.Scanners.ReadCall
import Validator.Showcase.LexerLeaf.Scanners.ReadExec
import Validator.Showcase.LexerLeaf.Scanners.SourceSnapshot
import Validator.Showcase.LexerLeaf.Scanners.TemplateActionEval
import Validator.Showcase.LexerLeaf.Scanners.TemplateActions
import Validator.Showcase.LexerLeaf.Scanners.TemplateAtStep
import Validator.Showcase.LexerLeaf.Scanners.TemplateAtomic
import Validator.Showcase.LexerLeaf.Scanners.TemplateBodyProgress
import Validator.Showcase.LexerLeaf.Scanners.TemplateCertificates
import Validator.Showcase.LexerLeaf.Scanners.TemplateChecks
import Validator.Showcase.LexerLeaf.Scanners.TemplateCommon
import Validator.Showcase.LexerLeaf.Scanners.TemplateDepths
import Validator.Showcase.LexerLeaf.Scanners.TemplateEnd
import Validator.Showcase.LexerLeaf.Scanners.TemplateEnv
import Validator.Showcase.LexerLeaf.Scanners.TemplateEscape
import Validator.Showcase.LexerLeaf.Scanners.TemplateExec
import Validator.Showcase.LexerLeaf.Scanners.TemplateFrameStep
import Validator.Showcase.LexerLeaf.Scanners.TemplateInit
import Validator.Showcase.LexerLeaf.Scanners.TemplateLengths
import Validator.Showcase.LexerLeaf.Scanners.TemplateLoadSteps
import Validator.Showcase.LexerLeaf.Scanners.TemplateLocals
import Validator.Showcase.LexerLeaf.Scanners.TemplateLoop
import Validator.Showcase.LexerLeaf.Scanners.TemplateLoopFacts
import Validator.Showcase.LexerLeaf.Scanners.TemplateMemory
import Validator.Showcase.LexerLeaf.Scanners.TemplateModel
import Validator.Showcase.LexerLeaf.Scanners.TemplateParts
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathBraceDown
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathBracePop
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathBraceUp
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathClose
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathDepthPlain
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathDollarPlain
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathDollarPush
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathFacts
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathPop
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathQuoteNext
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathQuoteNone
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathTickPush
import Validator.Showcase.LexerLeaf.Scanners.TemplatePathZeroPlain
import Validator.Showcase.LexerLeaf.Scanners.TemplatePaths
import Validator.Showcase.LexerLeaf.Scanners.TemplateQuoteBounds
import Validator.Showcase.LexerLeaf.Scanners.TemplateQuoteFacts
import Validator.Showcase.LexerLeaf.Scanners.TemplateQuoteLoop
import Validator.Showcase.LexerLeaf.Scanners.TemplateQuoteStep
import Validator.Showcase.LexerLeaf.Scanners.TemplateRelation
import Validator.Showcase.LexerLeaf.Scanners.TemplateStoreSteps
import Validator.Showcase.LexerLeaf.Scanners.ThresholdCall
import Validator.Showcase.LexerLeaf.Scanners.ThresholdInvoke
import Validator.Showcase.LexerLeaf.Scanners.ThresholdReadExec
import Validator.Showcase.LexerLeaf.Scanners.TokenFrame
import Validator.Showcase.LexerLeaf.Scanners.VendorAfter
import Validator.Showcase.LexerLeaf.Scanners.VendorBefore
import Validator.Showcase.LexerLeaf.Scanners.VendorBefore0
import Validator.Showcase.LexerLeaf.Scanners.VendorBefore7
import Validator.Showcase.LexerLeaf.Scanners.VendorBefore8
import Validator.Showcase.LexerLeaf.Scanners.VendorBeforeCommon
import Validator.Showcase.LexerLeaf.Scanners.VendorCallParts
import Validator.Showcase.LexerLeaf.Scanners.VendorEnd
import Validator.Showcase.LexerLeaf.Scanners.VendorFacts
import Validator.Showcase.LexerLeaf.Scanners.VendorLocals
import Validator.Showcase.LexerLeaf.Scanners.VendorLoop
import Validator.Showcase.LexerLeaf.Scanners.VendorParts
import Validator.Showcase.LexerLeaf.Scanners.WriteCall

/-!
[observed] All four exact scanner summaries are proved.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — lane C2 proof entry point and axiom audit.
-/
#print axioms Validator.Showcase.FragmentV1.Lexer.Scanners.ident_end
#print axioms Validator.Showcase.FragmentV1.Lexer.Scanners.vendor_end
#print axioms Validator.Showcase.FragmentV1.Lexer.Scanners.template_end
#print axioms Validator.Showcase.FragmentV1.Lexer.Scanners.number_overflows
#print axioms Validator.Showcase.FragmentV1.Lexer.Scanners.call_threshold_digit
