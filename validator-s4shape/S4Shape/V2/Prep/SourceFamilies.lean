import S4Shape.V2.Prep.SizeSites
import S4Shape.V2.Prep.WritingSites
import S4Shape.V2.Prep.RootResources
import S4Shape.V2.Prep.Lookups

/-!
[inferred] The remaining call rows quantify over the original source invocation
and its prefixes only. They ask for frozen site resources, with no prepared pair,
target configuration, resumption, callee execution, or call-budget premise.
-- @ref LLP 0002.003#118-s4-the-route — expose the precise source-only admission frontier for scan and root.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

structure ScanSiteFacts (a : EntryInput) (entry c : Config) : Prop where
  resources : ∃ (s : LexState) (start finish available : Nat) (site : Site) (rest tail : List Task),
    ScanReady a c s start finish available ∧ Inputs c (s.values "s@5117") ∧
    c.frame.read c.state "bad_col@6782" = .ok (u32 1) ∧
    c.frame.read c.state "$callArgument265" = .ok (u64 finish) ∧ c.frame.read c.state "$callArgument266" = .ok (u64 start) ∧
    c.todo = .stmt (RootSplit.IndentScan.scanStatement site) :: rest ∧ rest = tail ++ entry.todo ∧ tail ≠ []

def RootSiteFacts (key : Lite.RootCall) (a : EntryInput) (entry c : Config) : Prop :=
  match key with
  | .trimmed => SizeSiteFacts .trim LaserFragment.fn_935 [] a entry c
  | .at => AtInputSiteFacts LaserFragment.fn_935 [] entry c
  | .declaration => SizeSiteFacts .declaration LaserFragment.fn_935 [] a entry c
  | .scan => ScanSiteFacts a entry c
  | .emit => EmitSiteFacts .root a entry c (rootWrites a)

def ScanSourceSiteFacts (key : Lite.ScanCall) (a : EntryInput) (entry c : Config) : Prop :=
  match key with
  | .at => AtSiteFacts LaserFragment.fn_934 scanMutable entry c
  | .vendor => SizeSiteFacts .vendor LaserFragment.fn_934 scanMutable a entry c
  | .ident => SizeSiteFacts .ident LaserFragment.fn_934 scanMutable a entry c
  | .number => SizeSiteFacts .number LaserFragment.fn_934 scanMutable a entry c
  | .template => TemplateSiteFacts LaserFragment.fn_934 scanMutable a entry c (scanWritesFor a entry)
  | .punct => PunctSiteFacts LaserFragment.fn_934 scanMutable entry c
  | .emit => EmitSiteFacts .scan a entry c (scanWritesFor a entry)

def RootSourceCalls : Prop :=
  ∀ (a : EntryInput) (entry c : Config) count,
    RootPre a entry → Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c →
    c.frame = entry.frame → c.callers = entry.callers → CallHead c →
    ∃ key, RootSiteFacts key a entry c

def ScanSourceCalls : Prop :=
  ∀ (a : EntryInput) (entry c : Config) count,
    ScanPre a entry → Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} c →
    c.frame = entry.frame → c.callers = entry.callers → CallHead c →
    ∃ key, ScanSourceSiteFacts key a entry c

end S4Shape.Callee
