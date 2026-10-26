import S4Shape.V2.Prep.ScanCommentCoverage
import S4Shape.V2.Prep.ScanDecimalRoute
import S4Shape.V2.Prep.ScanIdentRoute

-- @ref LLP 0002.003#118-s4-the-route — assemble the closed comment, decimal, identifier and common emit paths with the shared quoted route.
namespace S4Shape.Callee.ScanCoverage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Scan ScanSplit
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

 theorem source_number (a : EntryInput) (entry : Config) (initial : LexState)
    (start finish available : Nat)
    (entryReady : Entry LaserFragment.fn_934 entry entry)
    (ready : ScanReady a entry initial start finish available)
    (inputs : Inputs entry (initial.values "s@1319" ++
      [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)])) :
    RoutingCovered (Accept a entry) a (fun byte => digitByte byte = true) initial start finish available := by
  have pre : ScanPre a entry := ⟨initial,start,finish,available,entryReady,ready,inputs⟩
  exact Decimal.covered (ordinary := accept_ordinary) a (helper_summaries a) initial start finish available
    (size_admission pre .number (Or.inr (Or.inr rfl)))
    (Commit.covered a (helper_summaries a) initial start finish available accept_ordinary
      (emit_admission entryReady ready inputs))

 theorem source_ident (a : EntryInput) (entry : Config) (initial : LexState)
    (start finish available : Nat)
    (entryReady : Entry LaserFragment.fn_934 entry entry)
    (ready : ScanReady a entry initial start finish available)
    (inputs : Inputs entry (initial.values "s@1319" ++
      [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)])) :
    RoutingCovered (Accept a entry) a IdentifierPunctuation initial start finish available := by
  have pre : ScanPre a entry := ⟨initial,start,finish,available,entryReady,ready,inputs⟩
  apply Ident.covered (ordinary := accept_ordinary) a (helper_summaries a) initial start finish available
  · intro which
    cases which
    · exact size_admission pre .ident (Or.inr (Or.inl rfl))
    · exact size_admission pre .vendor (Or.inl rfl)
  · exact Commit.covered a (helper_summaries a) initial start finish available accept_ordinary
      (emit_admission entryReady ready inputs)

 def QuotedSource : Prop :=
  ∀ a entry initial start finish available,
    Entry LaserFragment.fn_934 entry entry → ScanReady a entry initial start finish available →
    Inputs entry (initial.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]) →
    RoutingCovered (Accept a entry) a QuotedColor initial start finish available

 theorem routes_of_quoted (quoted : QuotedSource) : RouteSources :=
   ⟨Comment.source_comments,source_ident,source_number,quoted⟩
 theorem resources_of_quoted (quoted : QuotedSource) : ScanSourceResources :=
   source_resources (routes_of_quoted quoted)

#print axioms source_number
#print axioms source_ident
#print axioms resources_of_quoted
end S4Shape.Callee.ScanCoverage
