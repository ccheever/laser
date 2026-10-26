import S4Shape.V2.Scan.DecimalMantissa

/-!
[inferred] Literal V2 instance of S3's decimal composition; frozen numerical
models and actual interpreter execution remain the boundary.
-- @ref LLP 0002.003#118-s4-the-route — per-instance decimal replay over quoted statements.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open ScanDecimal (Loop admit endpoint endpoint_spec endpoint_unique fractionEnd fractionOK numberEnd exponentOK exponentBegin signOK markerOK)
open S4Shape.V2.IdentProof
set_option maxRecDepth 16384
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

macro "v2_scan_progress_exponent_finish" : tactic => `(tactic| (
  refine ⟨_,(by change execControl _ _ _ _ _ _ = _; v2_scan_progress_number_cert),?_,?_,?_,?_⟩
  all_goals simp [*,numberEnd,exponentOK,exponentBegin,signOK,markerOK,digitByte,byteAt,
    numberEnv,loopOutput,numberKeep,keep,ScanDecimal.keep,Scan.scanReadonly,Symbolic.read,List.find?,Option.toExcept,u64]))

macro "v2_scan_progress_exponent_digits" "(" a:term "," m:term "," idx:term "," finish:term ")" : tactic => `(tactic| (
  by_cases digitInside : $idx < $finish
  · have scanned := endpoint_spec $a $m ($idx+1) $finish (by omega)
    by_cases low : 48 ≤ ($m (($a).source+BitVec.ofNat 64 $idx)).toNat <;> (try omega) <;>
      by_cases high : ($m (($a).source+BitVec.ofNat 64 $idx)).toNat ≤ 57 <;> (try omega)
    all_goals v2_scan_progress_exponent_finish
  · first | omega | v2_scan_progress_exponent_finish))

macro "v2_scan_progress_exponent_signs" "(" a:term "," m:term "," marker:term "," finish:term ")" : tactic => `(tactic| (
  by_cases signInside : $marker+1 < $finish
  · by_cases plus : ($m (($a).source+BitVec.ofNat 64 ($marker+1))).toNat = 43
    · v2_scan_progress_exponent_digits($a,$m,($marker+2),$finish)
    · by_cases minus : ($m (($a).source+BitVec.ofNat 64 ($marker+1))).toNat = 45
      · v2_scan_progress_exponent_digits($a,$m,($marker+2),$finish)
      · v2_scan_progress_exponent_digits($a,$m,($marker+1),$finish)
  · v2_scan_progress_exponent_digits($a,$m,($marker+1),$finish)))

 theorem exponent_certificate (a : EntryInput) (m : Mem) (begin marker finish : Nat)
    (hn : a.n ≤ 16777214) (hm : marker ≤ finish) (hf : finish ≤ a.n) :
    ∃ e, numberExec a m (("exponent@2293",.bool false)::numberEnv begin marker finish) exponent = .ok (e,.normal) ∧
      Symbolic.read e "i@1393" = .ok (u64 (numberEnd a m marker finish)) ∧
      Symbolic.read e "end@1289" = .ok (u64 finish) ∧
      Symbolic.read e "begin@1610" = .ok (u64 begin) ∧
      Symbolic.read e "exponent@2293" = .ok (.bool (exponentOK a m marker finish)) := by
  have idx : marker < a.n+64 := by omega
  have idx1 : marker+1 < a.n+64 := by omega
  have idx2 : marker+2 < a.n+64 := by omega
  have safe0 := safe_size_add marker 1 (by omega)
  have safe1 := safe_size_add (marker+1) 1 (by omega)
  have safe2 := safe_size_add (marker+2) 1 (by omega)
  have add0 : BitVec.ofNat 64 marker + BitVec.ofNat 64 1 = BitVec.ofNat 64 (marker+1) :=
    (BitVec.ofNat_add marker 1).symm
  have add1 : BitVec.ofNat 64 (marker+1) + BitVec.ofNat 64 1 = BitVec.ofNat 64 (marker+2) :=
    (BitVec.ofNat_add (marker+1) 1).symm
  have add2 : BitVec.ofNat 64 (marker+2) + BitVec.ofNat 64 1 = BitVec.ofNat 64 (marker+3) :=
    (BitVec.ofNat_add (marker+2) 1).symm
  by_cases markerInside : marker < finish
  · by_cases lowerE : (m (a.source+BitVec.ofNat 64 marker)).toNat = 101
    · v2_scan_progress_exponent_signs(a,m,marker,finish)
    · by_cases upperE : (m (a.source+BitVec.ofNat 64 marker)).toNat = 69
      · v2_scan_progress_exponent_signs(a,m,marker,finish)
      · v2_scan_progress_exponent_finish
  · v2_scan_progress_exponent_finish

#print axioms exponent_certificate
end S4Shape.V2.ScanProgress.Decimal
