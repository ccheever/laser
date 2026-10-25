import Validator.Showcase.LexerCore.ScanQuotedColor.ControlCertificates

/-!
[inferred] One finite quote-body path, checked through small control certificates.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual quote-body control path.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def envInvalid (a : EntryInput) (snapshot : Mem) (pos finish : Nat) : Symbolic.Env :=
  [("$shortCircuitResult251",.bool true),
   ("$equalityRight253",u8 (36)),
   ("$equalityLeft252",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1)))),
   ("$shortCircuitResult251",.bool true),
   ("$shortCircuitLeft250",.bool true),
   ("$shortCircuitResult247",.bool true),
   ("$equalityRight249",u8 (96)),
   ("$equalityLeft248",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1)))),
   ("$shortCircuitResult247",.bool true),
   ("$shortCircuitLeft246",.bool true),
   ("$shortCircuitResult243",.bool true),
   ("$equalityRight245",u8 (92)),
   ("$equalityLeft244",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1)))),
   ("$shortCircuitResult243",.bool true),
   ("$shortCircuitLeft242",.bool true),
   ("$shortCircuitResult239",.bool true),
   ("$equalityRight241",u8 (34)),
   ("$equalityLeft240",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1)))),
   ("$shortCircuitResult239",.bool true),
   ("$shortCircuitLeft238",.bool true),
   ("$shortCircuitResult235",.bool true),
   ("$equalityRight237",u8 (116)),
   ("$equalityLeft236",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1)))),
   ("$shortCircuitResult235",.bool true),
   ("$shortCircuitLeft234",.bool true),
   ("$equalityRight233",u8 (110)),
   ("$equalityLeft232",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1)))),
   ("i@1393",u64 (((pos+1)+1))),
   ("$assignmentRhs231",u64 (1)),
   ("$compoundPlace230",u64 ((pos+1))),
   ("escaped@3129",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1)))),
   ("$initializer229",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1)))),
   ("$loadField228",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1)))),
   ("$index227",u64 ((pos+1))),
   ("$equalityRight226",u64 (finish)),
   ("$equalityLeft225",u64 ((pos+1))),
   ("$equalityRight224",u8 (92)),
   ("$equalityLeft223",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$equalityRight221",u8 (34)),
   ("$equalityLeft220",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("i@1393",u64 ((pos+1))),
   ("$assignmentRhs219",u64 (1)),
   ("$compoundPlace218",u64 (pos)),
   ("ch@2939",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$initializer217",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$loadField216",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$index215",u64 (pos)),
   ("i@1393",u64 (pos)),
   ("end@1289",u64 (finish)),
   ("closed@2835",.bool false)]

theorem quote_case_Invalid (a : EntryInput) (snapshot : Mem) (pos finish : Nat)
    (inside : pos < finish) (bound : finish ≤ a.n) (maxInput : a.n ≤ 16777214)
    (slash : snapshot (a.source+BitVec.ofNat 64 pos) = 92)
    (more : pos+1 < finish)
    (e110 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) ≠ 110) (e116 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) ≠ 116) (e34 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) ≠ 34) (e92 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) ≠ 92) (e96 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) ≠ 96) (e36 : snapshot (a.source+BitVec.ofNat 64 (pos+1)) ≠ 36) :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a)
      (Symbolic.byteFetch "b" a.source (a.n+64) snapshot)) LaserFragment.fn_934.locals quoteKeep
        (sourceLengths a) (quoteEnv pos finish) quoteBody = .ok (envInvalid a snapshot pos finish,.returned [u32 4]) := by
  rw [quote_body_code]
  apply Symbolic.cert_seq
  ·
    apply Symbolic.cert_seq
    ·
      apply Symbolic.cert_seq
      ·
        apply Symbolic.cert_assign (value := u64 (pos))
        ·
          rfl
        · exact quote_decl_0
        · decide
        · rfl
      ·
        apply Symbolic.cert_guard
        apply binary_expr (by rfl) (by rfl)
        simpa only [show pos < (a.n+64) from by omega,decide_true] using size_lt pos (a.n+64) (by omega) (by omega)
    ·
      apply Symbolic.cert_seq
      ·
        apply control_load (i := pos) (vi := u64 (pos)) (v := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
        · rfl
        · simp (disch := omega) [u64,Value.asNat,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt,Pure.pure,Except.pure]
        · simp (disch := omega) [Symbolic.byteFetch] <;> omega
        · exact quote_decl_1
        · decide
        · rfl
      ·
        apply Symbolic.cert_seq
        ·
          apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
          ·
            rfl
          · exact quote_decl_2
          · decide
          · rfl
        ·
          apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
          ·
            rfl
          · exact quote_decl_3
          · decide
          · rfl
  ·
    apply Symbolic.cert_seq
    ·
      apply Symbolic.cert_seq
      ·
        apply Symbolic.cert_assign (value := u64 (pos))
        ·
          rfl
        · exact quote_decl_4
        · decide
        · rfl
      ·
        apply Symbolic.cert_seq
        ·
          apply Symbolic.cert_assign (value := u64 (1))
          ·
            rfl
          · exact quote_decl_5
          · decide
          · rfl
        ·
          apply Symbolic.cert_guard
          exact safe_expr (by rfl) (by rfl) (safe_size_add pos 1 (by omega))
    ·
      apply Symbolic.cert_seq
      ·
        apply Symbolic.cert_assign (value := u64 ((pos+1)))
        ·
          exact binary_expr (by rfl) (by rfl) (add_eval pos 1)
        · exact quote_decl_6
        · decide
        · rfl
      ·
        apply Symbolic.cert_seq
        ·
          apply control_ite (b := false)
          ·
            apply Symbolic.cert_seq
            ·
              apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
              ·
                rfl
              · exact quote_decl_7
              · decide
              · rfl
            ·
              apply Symbolic.cert_assign (value := u8 (34))
              ·
                rfl
              · exact quote_decl_8
              · decide
              · rfl
          ·
            apply and_expr (a := true) (b := false)
            ·
              rfl
            ·
              apply binary_expr (by rfl) (by rfl)
              simp_all [unsigned_eq .w8,u8,Width.bits]
          ·
            rfl
        ·
          apply control_ite (b := true)
          ·
            apply Symbolic.cert_seq
            ·
              apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
              ·
                rfl
              · exact quote_decl_11
              · decide
              · rfl
            ·
              apply Symbolic.cert_assign (value := u8 (92))
              ·
                rfl
              · exact quote_decl_12
              · decide
              · rfl
          ·
            apply and_expr (a := true) (b := true)
            ·
              rfl
            ·
              apply binary_expr (by rfl) (by rfl)
              simp_all [unsigned_eq .w8,u8,Width.bits]
          ·
            apply Symbolic.cert_seq
            ·
              apply Symbolic.cert_seq
              ·
                apply Symbolic.cert_seq
                ·
                  apply control_ite (b := false)
                  ·
                    apply Symbolic.cert_seq
                    ·
                      apply Symbolic.cert_assign (value := u64 ((pos+1)))
                      ·
                        rfl
                      · exact quote_decl_13
                      · decide
                      · rfl
                    ·
                      apply Symbolic.cert_assign (value := u64 (finish))
                      ·
                        rfl
                      · exact quote_decl_14
                      · decide
                      · rfl
                  ·
                    apply and_expr (a := true) (b := false)
                    ·
                      rfl
                    ·
                      apply binary_expr (by rfl) (by rfl)
                      simpa only [show (pos+1) ≠ finish from by omega,decide_false] using size_eq (pos+1) finish (by omega) (by omega)
                  ·
                    rfl
                ·
                  apply Symbolic.cert_assign (value := u64 ((pos+1)))
                  ·
                    rfl
                  · exact quote_decl_15
                  · decide
                  · rfl
              ·
                apply Symbolic.cert_seq
                ·
                  apply Symbolic.cert_guard
                  apply binary_expr (by rfl) (by rfl)
                  simpa only [show (pos+1) < (a.n+64) from by omega,decide_true] using size_lt (pos+1) (a.n+64) (by omega) (by omega)
                ·
                  apply Symbolic.cert_seq
                  ·
                    apply control_load (i := (pos+1)) (vi := u64 ((pos+1))) (v := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1))))
                    · rfl
                    · simp (disch := omega) [u64,Value.asNat,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt,Pure.pure,Except.pure]
                    · simp (disch := omega) [Symbolic.byteFetch] <;> omega
                    · exact quote_decl_16
                    · decide
                    · rfl
                  ·
                    apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1))))
                    ·
                      rfl
                    · exact quote_decl_17
                    · decide
                    · rfl
            ·
              apply Symbolic.cert_seq
              ·
                apply Symbolic.cert_seq
                ·
                  apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1))))
                  ·
                    rfl
                  · exact quote_decl_18
                  · decide
                  · rfl
                ·
                  apply Symbolic.cert_seq
                  ·
                    apply Symbolic.cert_assign (value := u64 ((pos+1)))
                    ·
                      rfl
                    · exact quote_decl_19
                    · decide
                    · rfl
                  ·
                    apply Symbolic.cert_assign (value := u64 (1))
                    ·
                      rfl
                    · exact quote_decl_20
                    · decide
                    · rfl
              ·
                apply Symbolic.cert_seq
                ·
                  apply Symbolic.cert_guard
                  exact safe_expr (by rfl) (by rfl) (safe_size_add (pos+1) 1 (by omega))
                ·
                  apply Symbolic.cert_seq
                  ·
                    apply Symbolic.cert_assign (value := u64 (((pos+1)+1)))
                    ·
                      exact binary_expr (by rfl) (by rfl) (add_eval (pos+1) 1)
                    · exact quote_decl_6
                    · decide
                    · rfl
                  ·
                    apply control_ite (b := true)
                    ·
                      apply Symbolic.cert_seq
                      ·
                        apply Symbolic.cert_seq
                        ·
                          apply Symbolic.cert_seq
                          ·
                            apply Symbolic.cert_seq
                            ·
                              apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1))))
                              ·
                                rfl
                              · exact quote_decl_21
                              · decide
                              · rfl
                            ·
                              apply Symbolic.cert_assign (value := u8 (110))
                              ·
                                rfl
                              · exact quote_decl_22
                              · decide
                              · rfl
                          ·
                            apply Symbolic.cert_seq
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                apply not_expr (a := false)
                                apply and_expr (a := true) (b := false)
                                ·
                                  rfl
                                ·
                                  apply binary_expr (by rfl) (by rfl)
                                  simp_all [unsigned_eq .w8,u8,Width.bits]
                              · exact quote_decl_23
                              · decide
                              · rfl
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                rfl
                              · exact quote_decl_24
                              · decide
                              · rfl
                        ·
                          apply Symbolic.cert_seq
                          ·
                            apply Symbolic.cert_seq
                            ·
                              apply control_ite (b := true)
                              ·
                                rfl
                              ·
                                rfl
                              ·
                                apply Symbolic.cert_seq
                                ·
                                  apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1))))
                                  ·
                                    rfl
                                  · exact quote_decl_25
                                  · decide
                                  · rfl
                                ·
                                  apply Symbolic.cert_seq
                                  ·
                                    apply Symbolic.cert_assign (value := u8 (116))
                                    ·
                                      rfl
                                    · exact quote_decl_26
                                    · decide
                                    · rfl
                                  ·
                                    apply Symbolic.cert_assign (value := .bool true)
                                    ·
                                      apply not_expr (a := false)
                                      apply and_expr (a := true) (b := false)
                                      ·
                                        rfl
                                      ·
                                        apply binary_expr (by rfl) (by rfl)
                                        simp_all [unsigned_eq .w8,u8,Width.bits]
                                    · exact quote_decl_24
                                    · decide
                                    · rfl
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                rfl
                              · exact quote_decl_27
                              · decide
                              · rfl
                          ·
                            apply Symbolic.cert_seq
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                rfl
                              · exact quote_decl_28
                              · decide
                              · rfl
                            ·
                              apply control_ite (b := true)
                              ·
                                rfl
                              ·
                                rfl
                              ·
                                apply Symbolic.cert_seq
                                ·
                                  apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1))))
                                  ·
                                    rfl
                                  · exact quote_decl_29
                                  · decide
                                  · rfl
                                ·
                                  apply Symbolic.cert_seq
                                  ·
                                    apply Symbolic.cert_assign (value := u8 (34))
                                    ·
                                      rfl
                                    · exact quote_decl_30
                                    · decide
                                    · rfl
                                  ·
                                    apply Symbolic.cert_assign (value := .bool true)
                                    ·
                                      apply not_expr (a := false)
                                      apply and_expr (a := true) (b := false)
                                      ·
                                        rfl
                                      ·
                                        apply binary_expr (by rfl) (by rfl)
                                        simp_all [unsigned_eq .w8,u8,Width.bits]
                                    · exact quote_decl_28
                                    · decide
                                    · rfl
                      ·
                        apply Symbolic.cert_seq
                        ·
                          apply Symbolic.cert_seq
                          ·
                            apply Symbolic.cert_seq
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                rfl
                              · exact quote_decl_31
                              · decide
                              · rfl
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                rfl
                              · exact quote_decl_32
                              · decide
                              · rfl
                          ·
                            apply Symbolic.cert_seq
                            ·
                              apply control_ite (b := true)
                              ·
                                rfl
                              ·
                                rfl
                              ·
                                apply Symbolic.cert_seq
                                ·
                                  apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1))))
                                  ·
                                    rfl
                                  · exact quote_decl_33
                                  · decide
                                  · rfl
                                ·
                                  apply Symbolic.cert_seq
                                  ·
                                    apply Symbolic.cert_assign (value := u8 (92))
                                    ·
                                      rfl
                                    · exact quote_decl_34
                                    · decide
                                    · rfl
                                  ·
                                    apply Symbolic.cert_assign (value := .bool true)
                                    ·
                                      apply not_expr (a := false)
                                      apply and_expr (a := true) (b := false)
                                      ·
                                        rfl
                                      ·
                                        apply binary_expr (by rfl) (by rfl)
                                        simp_all [unsigned_eq .w8,u8,Width.bits]
                                    · exact quote_decl_32
                                    · decide
                                    · rfl
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                rfl
                              · exact quote_decl_35
                              · decide
                              · rfl
                        ·
                          apply Symbolic.cert_seq
                          ·
                            apply Symbolic.cert_seq
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                rfl
                              · exact quote_decl_36
                              · decide
                              · rfl
                            ·
                              apply control_ite (b := true)
                              ·
                                rfl
                              ·
                                rfl
                              ·
                                apply Symbolic.cert_seq
                                ·
                                  apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1))))
                                  ·
                                    rfl
                                  · exact quote_decl_37
                                  · decide
                                  · rfl
                                ·
                                  apply Symbolic.cert_seq
                                  ·
                                    apply Symbolic.cert_assign (value := u8 (96))
                                    ·
                                      rfl
                                    · exact quote_decl_38
                                    · decide
                                    · rfl
                                  ·
                                    apply Symbolic.cert_assign (value := .bool true)
                                    ·
                                      apply not_expr (a := false)
                                      apply and_expr (a := true) (b := false)
                                      ·
                                        rfl
                                      ·
                                        apply binary_expr (by rfl) (by rfl)
                                        simp_all [unsigned_eq .w8,u8,Width.bits]
                                    · exact quote_decl_36
                                    · decide
                                    · rfl
                          ·
                            apply Symbolic.cert_seq
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                rfl
                              · exact quote_decl_39
                              · decide
                              · rfl
                            ·
                              apply Symbolic.cert_seq
                              ·
                                apply Symbolic.cert_assign (value := .bool true)
                                ·
                                  rfl
                                · exact quote_decl_40
                                · decide
                                · rfl
                              ·
                                apply control_ite (b := true)
                                ·
                                  rfl
                                ·
                                  rfl
                                ·
                                  apply Symbolic.cert_seq
                                  ·
                                    apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 (pos+1))))
                                    ·
                                      rfl
                                    · exact quote_decl_41
                                    · decide
                                    · rfl
                                  ·
                                    apply Symbolic.cert_seq
                                    ·
                                      apply Symbolic.cert_assign (value := u8 (36))
                                      ·
                                        rfl
                                      · exact quote_decl_42
                                      · decide
                                      · rfl
                                    ·
                                      apply Symbolic.cert_assign (value := .bool true)
                                      ·
                                        apply not_expr (a := false)
                                        apply and_expr (a := true) (b := false)
                                        ·
                                          rfl
                                        ·
                                          apply binary_expr (by rfl) (by rfl)
                                          simp_all [unsigned_eq .w8,u8,Width.bits]
                                      · exact quote_decl_40
                                      · decide
                                      · rfl
                    ·
                      rfl
                    ·
                      rfl

theorem quote_case_Invalid_reads (a : EntryInput) (snapshot : Mem) (pos finish : Nat) :
    Symbolic.read (envInvalid a snapshot pos finish) "i@1393" = .ok (u64 (((pos+1)+1))) ∧
    Symbolic.read (envInvalid a snapshot pos finish) "closed@2835" = .ok (.bool false) := by exact ⟨rfl,rfl⟩

#print axioms quote_case_Invalid
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
