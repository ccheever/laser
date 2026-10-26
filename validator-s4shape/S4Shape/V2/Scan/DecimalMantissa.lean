import S4Shape.V2.Scan.DecimalFraction

/-!
[inferred] Literal V2 instance of S3's decimal composition; frozen numerical
models and actual interpreter execution remain the boundary.
-- @ref LLP 0002.003#118-s4-the-route — per-instance decimal replay over quoted statements.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open ScanDecimal (Loop left admit endpoint endpoint_spec endpoint_unique fractionEnd fractionOK numberEnd exponentOK exponentBegin signOK markerOK)
open S4Shape.V2.IdentProof
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def mantissa : Stmt := left arm
 theorem mantissa_shape : mantissa = .seq (.seq whole fraction) exponentInit := rfl

def initializedEnv (e : Hoare.Symbolic.Env) : Hoare.Symbolic.Env :=
  ("exponent@2293",.bool false) :: e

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
    simpa [loopCode,loopOutput,numberEnv,keep,ScanDecimal.keep,Scan.scanReadonly] using run
  obtain ⟨ef,fracRun,fracCursor,fracFinish,fracBegin⟩ :=
    fraction_certificate a m begin (endpoint a m begin finish) finish hn wholeSpec.2.1 hf
  have initRun : numberExec a m ef exponentInit = .ok (initializedEnv ef,.normal) := by
    change execControl _ _ _ _ _ _ = _
    v2_scan_progress_number_cert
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
end S4Shape.V2.ScanProgress.Decimal
