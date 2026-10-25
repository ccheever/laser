import Validator.Showcase.LexerCore.ScanDecimal.Fraction

/-!
[inferred] Compose the whole and optional fractional scans, then execute the
frozen exponent initialization. The numeric caller retains canonical reads.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — mantissa path and exponent initialization.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def mantissa : Stmt := left arm
 theorem mantissa_shape : mantissa = .seq (.seq whole fraction) exponentInit := rfl

def initializedEnv (e : Env) : Env :=
  ("exponent@2293",.bool false) :: ("$initializer136",.bool false) :: e

 theorem mantissa_certificate (a : EntryInput) (m : Mem) (begin finish : Nat)
    (hn : a.n ≤ 16777214) (hb : begin ≤ finish) (hf : finish ≤ a.n) :
    ∃ e, numberExec a m (numberEnv begin begin finish) mantissa = .ok (e,.normal) ∧
      Symbolic.read e "i@1393" = .ok (u64 (fractionEnd a m (endpoint a m begin finish) finish)) ∧
      Symbolic.read e "end@1289" = .ok (u64 finish) ∧
      Symbolic.read e "begin@1610" = .ok (u64 begin) ∧
      Symbolic.read e "exponent@2293" = .ok (.bool false) := by
  have wholeSpec := endpoint_spec a m begin finish hb
  have wholeRun : numberExec a m (numberEnv begin begin finish) whole =
      .ok (numberEnv begin (endpoint a m begin finish) finish,.normal) := by
    have run := number_loop_certificate .whole a m (numberEnv begin begin finish) begin finish
      (by simp [sizeRead,numberEnv,Symbolic.read,List.find?,Option.toExcept,u64,Width.bits,BitVec.toNat_ofNat,
        Nat.mod_eq_of_lt (show begin < 2^64 from by omega)])
      (by simp [sizeRead,numberEnv,Symbolic.read,List.find?,Option.toExcept,u64,Width.bits,BitVec.toNat_ofNat,
        Nat.mod_eq_of_lt (show finish < 2^64 from by omega)]) ⟨hb,hf⟩
    simpa [loopCode,loopOutput,numberEnv,keep,Scan.scanReadonly] using run
  obtain ⟨ef,fracRun,fracCursor,fracFinish,fracBegin⟩ :=
    fraction_certificate a m begin (endpoint a m begin finish) finish hn wholeSpec.2.1 hf
  have initRun : numberExec a m ef exponentInit = .ok (initializedEnv ef,.normal) := by
    change execControl _ _ _ _ _ _ = _
    number_cert
  have pairRun : numberExec a m (numberEnv begin begin finish) (.seq whole fraction) = .ok (ef,.normal) :=
    Hoare.Symbolic.exec_seq wholeRun fracRun
  have allRun : numberExec a m (numberEnv begin begin finish) mantissa = .ok (initializedEnv ef,.normal) := by
    rw [mantissa_shape]
    exact Hoare.Symbolic.exec_seq pairRun initRun
  refine ⟨initializedEnv ef,allRun,?_,?_,?_,?_⟩
  · simpa only [initializedEnv,read_cons,show "exponent@2293" ≠ "i@1393" from by decide,
      show "$initializer136" ≠ "i@1393" from by decide,↓reduceIte] using fracCursor
  · simpa only [initializedEnv,read_cons,show "exponent@2293" ≠ "end@1289" from by decide,
      show "$initializer136" ≠ "end@1289" from by decide,↓reduceIte] using fracFinish
  · simpa only [initializedEnv,read_cons,show "exponent@2293" ≠ "begin@1610" from by decide,
      show "$initializer136" ≠ "begin@1610" from by decide,↓reduceIte] using fracBegin
  · simp only [initializedEnv,read_cons,↓reduceIte]

#print axioms mantissa_certificate
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
