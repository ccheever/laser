import Validator.Showcase.LexerCore.AtCall
import Validator.Showcase.LexerCore.CaptureBegin
import Validator.Showcase.LexerCore.ColumnArithmetic
import Validator.Showcase.LexerCore.ColumnChecked
import Validator.Showcase.LexerCore.ColumnCode
import Validator.Showcase.LexerCore.ColumnConversion
import Validator.Showcase.LexerCore.CommentArguments
import Validator.Showcase.LexerCore.CommentArm
import Validator.Showcase.LexerCore.CommentBody
import Validator.Showcase.LexerCore.CommentBranch
import Validator.Showcase.LexerCore.CommentCode
import Validator.Showcase.LexerCore.CommentCompare
import Validator.Showcase.LexerCore.CommentExit
import Validator.Showcase.LexerCore.CommentTest
import Validator.Showcase.LexerCore.CommentWhitespace
import Validator.Showcase.LexerCore.Contracts
import Validator.Showcase.LexerCore.Effects
import Validator.Showcase.LexerCore.EmitCall
import Validator.Showcase.LexerCore.EmitEffect
import Validator.Showcase.LexerCore.EmitInputs
import Validator.Showcase.LexerCore.EmitLayout
import Validator.Showcase.LexerCore.EmitMetadata
import Validator.Showcase.LexerCore.EmitReady
import Validator.Showcase.LexerCore.EmitReturn
import Validator.Showcase.LexerCore.EndpointCall
import Validator.Showcase.LexerCore.EndpointMetadata
import Validator.Showcase.LexerCore.EndpointReturn
import Validator.Showcase.LexerCore.FrameReadyThree
import Validator.Showcase.LexerCore.FrameReadyTwo
import Validator.Showcase.LexerCore.LiveFrame
import Validator.Showcase.LexerCore.MemoryFacts
import Validator.Showcase.LexerCore.MutableEffect
import Validator.Showcase.LexerCore.NumberCall
import Validator.Showcase.LexerCore.NumberMetadata
import Validator.Showcase.LexerCore.NumberReturn
import Validator.Showcase.LexerCore.NumberSlice
import Validator.Showcase.LexerCore.PunctCall
import Validator.Showcase.LexerCore.RootBundles
import Validator.Showcase.LexerCore.Rules.Arithmetic
import Validator.Showcase.LexerCore.Rules.Atomic
import Validator.Showcase.LexerCore.Rules.ByteRead
import Validator.Showcase.LexerCore.Rules.Calls
import Validator.Showcase.LexerCore.Rules.Certificates
import Validator.Showcase.LexerCore.Rules.Clauses
import Validator.Showcase.LexerCore.Rules.Control
import Validator.Showcase.LexerCore.Rules.ControlRead
import Validator.Showcase.LexerCore.Rules.EnvFacts
import Validator.Showcase.LexerCore.Rules.FrameLayout
import Validator.Showcase.LexerCore.Rules.Frames
import Validator.Showcase.LexerCore.Rules.FreshReads
import Validator.Showcase.LexerCore.Rules.Immutable
import Validator.Showcase.LexerCore.Rules.LocalRestrict
import Validator.Showcase.LexerCore.Rules.Locals
import Validator.Showcase.LexerCore.Rules.LoopSteps
import Validator.Showcase.LexerCore.Rules.Loops
import Validator.Showcase.LexerCore.Rules.Names
import Validator.Showcase.LexerCore.Rules.Paths
import Validator.Showcase.LexerCore.Rules.Pure
import Validator.Showcase.LexerCore.Rules.PureCertificates
import Validator.Showcase.LexerCore.Rules.PureIf
import Validator.Showcase.LexerCore.Rules.ReadExec
import Validator.Showcase.LexerCore.Rules.ReadOnly
import Validator.Showcase.LexerCore.Rules.SizeInt
import Validator.Showcase.LexerCore.Rules.Structured
import Validator.Showcase.LexerCore.Rules.Symbolic
import Validator.Showcase.LexerCore.ScanAtSites
import Validator.Showcase.LexerCore.ScanContinue
import Validator.Showcase.LexerCore.ScanEmitSite
import Validator.Showcase.LexerCore.ScanEndpointSites
import Validator.Showcase.LexerCore.ScanHeader
import Validator.Showcase.LexerCore.ScanInitialization
import Validator.Showcase.LexerCore.ScanLocal
import Validator.Showcase.LexerCore.ScanLoop
import Validator.Showcase.LexerCore.ScanNumberSite
import Validator.Showcase.LexerCore.ScanPrefixCode
import Validator.Showcase.LexerCore.ScanPunctSite
import Validator.Showcase.LexerCore.ScanRead
import Validator.Showcase.LexerCore.ScanResources
import Validator.Showcase.LexerCore.ScanReturn
import Validator.Showcase.LexerCore.ScanScalar
import Validator.Showcase.LexerCore.ScanState
import Validator.Showcase.LexerCore.ScanStateBundle
import Validator.Showcase.LexerCore.ScanSyntax
import Validator.Showcase.LexerCore.ScanTemplateSite
import Validator.Showcase.LexerCore.ScanWhitespace
import Validator.Showcase.LexerCore.SourceFacts
import Validator.Showcase.LexerCore.StateBundleReads
import Validator.Showcase.LexerCore.StateBundleTransport
import Validator.Showcase.LexerCore.StateFacts
import Validator.Showcase.LexerCore.TemplateBuffers
import Validator.Showcase.LexerCore.TemplateCall
import Validator.Showcase.LexerCore.TemplateMetadata
import Validator.Showcase.LexerCore.TemplateReturn
import Validator.Showcase.LexerCore.TwoResults

/-!
[observed] Built phase-2 components of the scan_line composition proof.
The two headline summaries remain open in Composition.lean.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit boundary of the completed composition components.
-/
open Validator.Showcase.FragmentV1.Lexer
#print axioms Scan.initialization_checked
#print axioms Scan.loop_admission
#print axioms Scan.whitespace_back_edge
#print axioms Scan.Comment.body_exit
#print axioms Scan.lookahead_preserves_scan
#print axioms Scan.endpoint_preserves_scan
#print axioms Scan.number_preserves_scan
#print axioms Scan.template_preserves_scan
#print axioms Scan.punctuation_preserves_scan
#print axioms Scan.emission_checked
#print axioms Scan.success_return_checked
#print axioms Scan.Column.checked
#print axioms Scan.initialize_begin_checked
#print axioms Scan.capture_begin_checked
