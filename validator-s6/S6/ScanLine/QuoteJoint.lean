import S6.ScanLine.QuoteBody
import S6.ScanLine.Flow
import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteFrame

/-!
[inferred] One shared quote-body witness pairs the existing frozen S3
certificates with source construct paths, retaining the whole shared state.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired body certificates, without per-branch histories.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {a : EntryInput} {c : Config} {s : Scope} {pos finish : Nat}

def quoteSymbolic (a : EntryInput) (snapshot : Mem) (pos finish : Nat)
    (env : CoreRules.Symbolic.Env) (mode : CoreRules.Symbolic.Flow) : Prop :=
  CoreRules.Symbolic.execControl (CoreRules.Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (Scan.sourceLengths a)
    (CoreRules.Symbolic.byteFetch "b" a.source (a.n+64) snapshot)) LaserFragment.fn_934.locals quoteKeep
      (Scan.sourceLengths a) (quoteEnv pos finish) ScanSplit.Quoted.quoteBody = .ok (env,mode)

def QuoteBodyResult (a : EntryInput) (c : Config) (s : Scope) (pos finish : Nat) : Prop :=
  ∃ (t : Config) (final : Scope) (next : Nat) (irFlow : CoreRules.Symbolic.Flow) (sourceFlow : Surface.Flow) (flag : Bool),
    Checked lexerS3 a ScanSplit.Quoted.quoteBody c irFlow.exit irFlow.values t ∧
    t.frame = c.frame ∧ t.callers = c.callers ∧
    CoreRules.ReadEffect quoteKeep c.frame c.state t.state ∧
    CoreRules.Symbolic.ExitStack irFlow c t ∧
    BodyPath fullLayouts fullProgram S6.ScanLine.quoteBody s sourceFlow final ∧
    Flows irFlow sourceFlow ∧
    SharedStateAgree scanLineFn c.frame t.state final.context ∧
    pos < next ∧ next ≤ finish ∧
    t.frame.read t.state "i@1393" = .ok (u64 next) ∧
    t.frame.read t.state "closed@2835" = .ok (.bool flag) ∧
    QuoteScope a final next finish flag ∧
    ((irFlow = .normal ∧ flag = false) ∨ (irFlow = .breakLoop ∧ flag = true) ∨ irFlow = .returned [u32 4]) ∧ LocalEffect quotePrivate s final

theorem quote_body_joint (facts : QuoteFrame a finish c pos) (header : QuoteScope a s pos finish)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (inside : pos < finish) (bound : finish ≤ a.n) : QuoteBodyResult a c s pos finish := by
  have lift (env : CoreRules.Symbolic.Env) (irFlow : CoreRules.Symbolic.Flow) (sourceFlow : Surface.Flow)
      (final : Scope) (next : Nat) (flag : Bool)
      (run : quoteSymbolic a s.context.heap.mem pos finish env irFlow)
      (sourceRun : Prefix fullLayouts fullProgram S6.ScanLine.quoteBody s sourceFlow final)
      (sourceState : SharedStateAgree scanLineFn c.frame c.state final.context)
      (sourceHeader : QuoteScope a final next finish flag)
      (progress : pos < next) (upper : next ≤ finish)
      (cursor : CoreRules.Symbolic.read env "i@1393" = .ok (u64 next))
      (closed : CoreRules.Symbolic.read env "closed@2835" = .ok (.bool flag))
      (flags : (irFlow = .normal ∧ flag = false) ∨ (irFlow = .breakLoop ∧ flag = true) ∨ irFlow = .returned [u32 4])
      (flows : Flows irFlow sourceFlow) (scopeEffect : LocalEffect quotePrivate s final) : QuoteBodyResult a c s pos finish := by
    have run' : quoteSymbolic a c.state.mem pos finish env irFlow := by simpa only [shared.1] using run
    obtain ⟨t,checked,frame,effect,agree,stack⟩ := quote_exec facts facts.inputs run'
    have readonlyEffect : ReadEffect Scan.scanReadonly c.frame c.state t.state :=
      restrict_read effect (fun _ member => List.mem_append_left _ member)
    exact ⟨t,final,next,irFlow,sourceFlow,flag,checked,frame,quote_scope checked,effect,stack,sourceRun.to_path,flows,
      shared_read_effect sourceState readonlyEffect,progress,upper,agree _ _ cursor,agree _ _ closed,sourceHeader,flags,scopeEffect⟩
  by_cases close : s.context.heap.mem (a.source+BitVec.ofNat 64 pos) = 34
  · exact lift _ .breakLoop .breakLoop _ (pos+1) true
      (quote_case_Close a s.context.heap.mem pos finish inside bound header.view.maxInput close)
      (quote_close_source header inside bound (by simpa only [byteAt,close] using (show (34 : BitVec 8).toNat = 34 from rfl)))
      (shared_set_local (quote_step_shared shared) (by decide) (by decide))
      (quote_closed_header (quote_step_header header _) true) (by omega) (by omega)
      (quote_case_Close_reads a s.context.heap.mem pos finish).1 (quote_case_Close_reads a s.context.heap.mem pos finish).2 (Or.inr (Or.inl ⟨rfl,rfl⟩)) .breakLoop (quote_step_effect.trans quote_closed_effect)
  by_cases slash : s.context.heap.mem (a.source+BitVec.ofNat 64 pos) = 92
  · have slashNat : byteAt a s.context.heap.mem pos = 92 := by simp only [byteAt,slash]; rfl
    by_cases atEnd : pos+1 = finish
    · exact lift _ (.returned [u32 4]) (.returned (Val.nat .u32 4)) _ (pos+1) false
        (quote_case_End a s.context.heap.mem pos finish inside bound header.view.maxInput slash atEnd)
        (quote_at_end_source header inside bound slashNat atEnd) (quote_step_shared shared)
        (quote_step_header header _) (by omega) (by omega)
        (quote_case_End_reads a s.context.heap.mem pos finish).1 (quote_case_End_reads a s.context.heap.mem pos finish).2 (Or.inr (Or.inr rfl)) (.returned rfl) quote_step_effect
    have more : pos+1 < finish := by omega
    have sourceRun := quote_escaped_source header inside bound slashNat more
    have escaped (env : CoreRules.Symbolic.Env)
        (run : quoteSymbolic a s.context.heap.mem pos finish env .normal)
        (cursor : CoreRules.Symbolic.read env "i@1393" = .ok (u64 (pos+1+1)))
        (closed : CoreRules.Symbolic.read env "closed@2835" = .ok (.bool false))
        (valid : invalidByte (byteAt a s.context.heap.mem (pos+1)) = false) : QuoteBodyResult a c s pos finish := by
      exact lift env .normal .normal _ (pos+1+1) false run
        (by simpa only [valid,Bool.false_eq_true,↓reduceIte] using sourceRun)
        (quote_escaped_shared shared) (quote_escaped_header header _ _) (by omega) (by omega)
        cursor closed (Or.inl ⟨rfl,rfl⟩) .normal quote_escaped_effect
    by_cases e0 : s.context.heap.mem (a.source+BitVec.ofNat 64 (pos+1)) = 110
    · exact escaped _ (quote_case_Escape110 a s.context.heap.mem pos finish inside bound header.view.maxInput slash more e0)
        (quote_case_Escape110_reads a s.context.heap.mem pos finish).1 (quote_case_Escape110_reads a s.context.heap.mem pos finish).2 (by simp [invalidByte,byteAt,e0])
    by_cases e1 : s.context.heap.mem (a.source+BitVec.ofNat 64 (pos+1)) = 116
    · exact escaped _ (quote_case_Escape116 a s.context.heap.mem pos finish inside bound header.view.maxInput slash more e1)
        (quote_case_Escape116_reads a s.context.heap.mem pos finish).1 (quote_case_Escape116_reads a s.context.heap.mem pos finish).2 (by simp [invalidByte,byteAt,e1])
    by_cases e2 : s.context.heap.mem (a.source+BitVec.ofNat 64 (pos+1)) = 34
    · exact escaped _ (quote_case_Escape34 a s.context.heap.mem pos finish inside bound header.view.maxInput slash more e2)
        (quote_case_Escape34_reads a s.context.heap.mem pos finish).1 (quote_case_Escape34_reads a s.context.heap.mem pos finish).2 (by simp [invalidByte,byteAt,e2])
    by_cases e3 : s.context.heap.mem (a.source+BitVec.ofNat 64 (pos+1)) = 92
    · exact escaped _ (quote_case_Escape92 a s.context.heap.mem pos finish inside bound header.view.maxInput slash more e3)
        (quote_case_Escape92_reads a s.context.heap.mem pos finish).1 (quote_case_Escape92_reads a s.context.heap.mem pos finish).2 (by simp [invalidByte,byteAt,e3])
    by_cases e4 : s.context.heap.mem (a.source+BitVec.ofNat 64 (pos+1)) = 96
    · exact escaped _ (quote_case_Escape96 a s.context.heap.mem pos finish inside bound header.view.maxInput slash more e4)
        (quote_case_Escape96_reads a s.context.heap.mem pos finish).1 (quote_case_Escape96_reads a s.context.heap.mem pos finish).2 (by simp [invalidByte,byteAt,e4])
    by_cases e5 : s.context.heap.mem (a.source+BitVec.ofNat 64 (pos+1)) = 36
    · exact escaped _ (quote_case_Escape36 a s.context.heap.mem pos finish inside bound header.view.maxInput slash more e5)
        (quote_case_Escape36_reads a s.context.heap.mem pos finish).1 (quote_case_Escape36_reads a s.context.heap.mem pos finish).2 (by simp [invalidByte,byteAt,e5])
    have invalid : invalidByte (byteAt a s.context.heap.mem (pos+1)) = true := by
      have different (n : Nat) (h : s.context.heap.mem (a.source+BitVec.ofNat 64 (pos+1)) ≠ BitVec.ofNat 8 n)
          (small : n < 256) : byteAt a s.context.heap.mem (pos+1) ≠ n := by
        intro equal
        apply h
        apply BitVec.eq_of_toNat_eq
        simpa only [byteAt,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small] using equal
      simp [invalidByte,different 110 e0 (by decide),different 116 e1 (by decide),
        different 34 e2 (by decide),different 92 e3 (by decide),different 96 e4 (by decide),different 36 e5 (by decide)]
    exact lift _ (.returned [u32 4]) (.returned (Val.nat .u32 4)) _ (pos+1+1) false
      (quote_case_Invalid a s.context.heap.mem pos finish inside bound header.view.maxInput slash more e0 e1 e2 e3 e4 e5)
      (by simpa only [invalid,↓reduceIte] using sourceRun) (quote_escaped_shared shared)
      (quote_escaped_header header _ _) (by omega) (by omega)
      (quote_case_Invalid_reads a s.context.heap.mem pos finish).1 (quote_case_Invalid_reads a s.context.heap.mem pos finish).2 (Or.inr (Or.inr rfl)) (.returned rfl) quote_escaped_effect
  have different (n : Nat) (h : s.context.heap.mem (a.source+BitVec.ofNat 64 pos) ≠ BitVec.ofNat 8 n)
      (small : n < 256) : byteAt a s.context.heap.mem pos ≠ n := by
    intro equal
    apply h
    apply BitVec.eq_of_toNat_eq
    simpa only [byteAt,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small] using equal
  exact lift _ .normal .normal _ (pos+1) false
    (quote_case_Plain a s.context.heap.mem pos finish inside bound header.view.maxInput close slash)
    (quote_plain_source header inside bound (different 34 close (by decide)) (different 92 slash (by decide)))
    (quote_step_shared shared) (quote_step_header header _) (by omega) (by omega)
    (quote_case_Plain_reads a s.context.heap.mem pos finish).1 (quote_case_Plain_reads a s.context.heap.mem pos finish).2 (Or.inl ⟨rfl,rfl⟩) .normal quote_step_effect

#print axioms quote_body_joint
end S6.ScanLine
