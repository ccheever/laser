import Validator.Showcase.LexerCore.ScanQuotedColor.QuotePathClose
import Validator.Showcase.LexerCore.ScanQuotedColor.QuotePathPlain
import Validator.Showcase.LexerCore.ScanQuotedColor.QuotePathEnd
import Validator.Showcase.LexerCore.ScanQuotedColor.QuotePathEscape110
import Validator.Showcase.LexerCore.ScanQuotedColor.QuotePathEscape116
import Validator.Showcase.LexerCore.ScanQuotedColor.QuotePathEscape34
import Validator.Showcase.LexerCore.ScanQuotedColor.QuotePathEscape92
import Validator.Showcase.LexerCore.ScanQuotedColor.QuotePathEscape96
import Validator.Showcase.LexerCore.ScanQuotedColor.QuotePathEscape36
import Validator.Showcase.LexerCore.ScanQuotedColor.QuotePathInvalid

/-!
[inferred] The ten finite quote-body paths cover every source byte and permitted escape.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounded cursor progress and exact refusal 4.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def QuoteBodyOutcome (env : Symbolic.Env) (flow : Symbolic.Flow) (pos finish : Nat) : Prop :=
  ∃ next, pos < next ∧ next ≤ finish ∧ Symbolic.read env "i@1393" = .ok (u64 next) ∧
    ((flow = .normal ∧ Symbolic.read env "closed@2835" = .ok (.bool false)) ∨
     (flow = .breakLoop ∧ Symbolic.read env "closed@2835" = .ok (.bool true)) ∨
     flow = .returned [u32 4])

theorem quote_body_total (a : EntryInput) (snapshot : Mem) (pos finish : Nat)
    (inside : pos < finish) (bound : finish ≤ a.n) (maxInput : a.n ≤ 16777214) :
    ∃ env flow,
      Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a)
        (Symbolic.byteFetch "b" a.source (a.n+64) snapshot)) LaserFragment.fn_934.locals quoteKeep
          (sourceLengths a) (quoteEnv pos finish) quoteBody = .ok (env,flow) ∧
      QuoteBodyOutcome env flow pos finish := by
  by_cases close : snapshot (a.source+BitVec.ofNat 64 pos) = 34
  · refine ⟨_,.breakLoop,quote_case_Close a snapshot pos finish inside bound maxInput close,?_⟩
    exact ⟨pos+1,by omega,by omega,(quote_case_Close_reads a snapshot pos finish).1,
      Or.inr (Or.inl ⟨rfl,(quote_case_Close_reads a snapshot pos finish).2⟩)⟩
  · by_cases slash : snapshot (a.source+BitVec.ofNat 64 pos) = 92
    · by_cases atEnd : pos+1 = finish
      · refine ⟨_,.returned [u32 4],quote_case_End a snapshot pos finish inside bound maxInput slash atEnd,?_⟩
        exact ⟨pos+1,by omega,by omega,(quote_case_End_reads a snapshot pos finish).1,Or.inr (Or.inr rfl)⟩
      · have more : pos+1 < finish := by omega
        by_cases e0 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) = 110
        · refine ⟨_,.normal,quote_case_Escape110 a snapshot pos finish inside bound maxInput slash more e0,?_⟩
          exact ⟨pos+1+1,by omega,by omega,(quote_case_Escape110_reads a snapshot pos finish).1,
            Or.inl ⟨rfl,(quote_case_Escape110_reads a snapshot pos finish).2⟩⟩
        ·
          by_cases e1 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) = 116
          · refine ⟨_,.normal,quote_case_Escape116 a snapshot pos finish inside bound maxInput slash more e1,?_⟩
            exact ⟨pos+1+1,by omega,by omega,(quote_case_Escape116_reads a snapshot pos finish).1,
              Or.inl ⟨rfl,(quote_case_Escape116_reads a snapshot pos finish).2⟩⟩
          ·
            by_cases e2 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) = 34
            · refine ⟨_,.normal,quote_case_Escape34 a snapshot pos finish inside bound maxInput slash more e2,?_⟩
              exact ⟨pos+1+1,by omega,by omega,(quote_case_Escape34_reads a snapshot pos finish).1,
                Or.inl ⟨rfl,(quote_case_Escape34_reads a snapshot pos finish).2⟩⟩
            ·
              by_cases e3 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) = 92
              · refine ⟨_,.normal,quote_case_Escape92 a snapshot pos finish inside bound maxInput slash more e3,?_⟩
                exact ⟨pos+1+1,by omega,by omega,(quote_case_Escape92_reads a snapshot pos finish).1,
                  Or.inl ⟨rfl,(quote_case_Escape92_reads a snapshot pos finish).2⟩⟩
              ·
                by_cases e4 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) = 96
                · refine ⟨_,.normal,quote_case_Escape96 a snapshot pos finish inside bound maxInput slash more e4,?_⟩
                  exact ⟨pos+1+1,by omega,by omega,(quote_case_Escape96_reads a snapshot pos finish).1,
                    Or.inl ⟨rfl,(quote_case_Escape96_reads a snapshot pos finish).2⟩⟩
                ·
                  by_cases e5 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) = 36
                  · refine ⟨_,.normal,quote_case_Escape36 a snapshot pos finish inside bound maxInput slash more e5,?_⟩
                    exact ⟨pos+1+1,by omega,by omega,(quote_case_Escape36_reads a snapshot pos finish).1,
                      Or.inl ⟨rfl,(quote_case_Escape36_reads a snapshot pos finish).2⟩⟩
                  ·
                    refine ⟨_,.returned [u32 4],quote_case_Invalid a snapshot pos finish inside bound maxInput slash more e0 e1 e2 e3 e4 e5,?_⟩
                    exact ⟨pos+1+1,by omega,by omega,(quote_case_Invalid_reads a snapshot pos finish).1,Or.inr (Or.inr rfl)⟩
    · refine ⟨_,.normal,quote_case_Plain a snapshot pos finish inside bound maxInput close slash,?_⟩
      exact ⟨pos+1,by omega,by omega,(quote_case_Plain_reads a snapshot pos finish).1,
        Or.inl ⟨rfl,(quote_case_Plain_reads a snapshot pos finish).2⟩⟩

#print axioms quote_body_total
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
