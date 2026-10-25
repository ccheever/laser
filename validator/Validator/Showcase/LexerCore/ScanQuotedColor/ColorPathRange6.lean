import Validator.Showcase.LexerCore.ScanQuotedColor.ColorCode

/-!
[inferred] One bounded hex-test path over the frozen color-loop preparation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — finite source-byte partition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def envColorRange6 (a : EntryInput) (snapshot : Mem) (pos finish : Nat) : Symbolic.Env :=
  [("$shortCircuitResult278",.bool false),
   ("$shortCircuitResult298",.bool false),
   ("$shortCircuitResult302",.bool false),
   ("$rhs304",u8 (102)),
   ("$lhs303",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$shortCircuitResult302",.bool true),
   ("$shortCircuitLeft301",.bool true),
   ("$rhs300",u8 (97)),
   ("$lhs299",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$shortCircuitResult298",.bool false),
   ("$shortCircuitLeft297",.bool false),
   ("$shortCircuitResult290",.bool false),
   ("$shortCircuitResult294",.bool false),
   ("$rhs296",u8 (70)),
   ("$lhs295",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$shortCircuitResult294",.bool true),
   ("$shortCircuitLeft293",.bool true),
   ("$rhs292",u8 (65)),
   ("$lhs291",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$shortCircuitResult290",.bool false),
   ("$shortCircuitLeft289",.bool false),
   ("$shortCircuitResult286",.bool false),
   ("$rhs288",u8 (57)),
   ("$lhs287",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$shortCircuitResult286",.bool true),
   ("$shortCircuitLeft285",.bool true),
   ("$rhs284",u8 (48)),
   ("$lhs283",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$eagerPredicateArgument282",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$eagerPredicateArgument281",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$loadField280",.bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos))),
   ("$index279",u64 (pos)),
   ("$shortCircuitResult278",.bool true),
   ("$shortCircuitLeft277",.bool true),
   ("$rhs276",u64 (finish)),
   ("$lhs275",u64 (pos)),
   ("i@1393",u64 (pos)),
   ("end@1289",u64 (finish))]

theorem color_prep_Range6 (a : EntryInput) (snapshot : Mem) (pos finish : Nat)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) (maxInput : a.n ≤ 16777214)
    (inside : pos < finish) (range : 103 ≤ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ∧ (snapshot (a.source+BitVec.ofNat 64 pos)).toNat ≤ 255) :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a)
      (Symbolic.byteFetch "b" a.source (a.n+64) snapshot)) LaserFragment.fn_934.locals quoteKeep
        (sourceLengths a) (colorEnv pos finish) colorPrep = .ok (envColorRange6 a snapshot pos finish,.normal) := by
  rw [color_prep_code]
  apply Symbolic.cert_seq
  ·
    apply Symbolic.cert_seq
    ·
      apply Symbolic.cert_assign (value := u64 (pos))
      ·
        rfl
      · exact color_decl_0
      · decide
      · rfl
    ·
      apply Symbolic.cert_assign (value := u64 (finish))
      ·
        rfl
      · exact color_decl_1
      · decide
      · rfl
  ·
    apply Symbolic.cert_seq
    ·
      apply Symbolic.cert_assign (value := .bool true)
      ·
        apply binary_expr (by rfl) (by rfl)
        simpa only [show pos < finish from by omega,decide_true] using size_lt pos finish (by omega) (by omega)
      · exact color_decl_2
      · decide
      · rfl
    ·
      apply Symbolic.cert_seq
      ·
        apply Symbolic.cert_assign (value := .bool true)
        ·
          rfl
        · exact color_decl_3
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
            apply Symbolic.cert_seq
            ·
              apply Symbolic.cert_seq
              ·
                apply Symbolic.cert_seq
                ·
                  apply Symbolic.cert_assign (value := u64 (pos))
                  ·
                    rfl
                  · exact color_decl_4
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
                  · exact color_decl_5
                  · decide
                  · rfl
                ·
                  apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
                  ·
                    rfl
                  · exact color_decl_6
                  · decide
                  · rfl
            ·
              apply Symbolic.cert_seq
              ·
                apply Symbolic.cert_seq
                ·
                  rfl
                ·
                  apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
                  ·
                    rfl
                  · exact color_decl_7
                  · decide
                  · rfl
              ·
                apply Symbolic.cert_seq
                ·
                  rfl
                ·
                  apply Symbolic.cert_seq
                  ·
                    apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
                    ·
                      rfl
                    · exact color_decl_8
                    · decide
                    · rfl
                  ·
                    apply Symbolic.cert_assign (value := u8 (48))
                    ·
                      rfl
                    · exact color_decl_9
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
                    apply binary_expr (by rfl) (by rfl)
                    simp [unsigned_ge .w8,u8,Width.bits]
                    omega
                  · exact color_decl_10
                  · decide
                  · rfl
                ·
                  apply Symbolic.cert_assign (value := .bool true)
                  ·
                    rfl
                  · exact color_decl_11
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
                      apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
                      ·
                        rfl
                      · exact color_decl_12
                      · decide
                      · rfl
                    ·
                      apply Symbolic.cert_seq
                      ·
                        apply Symbolic.cert_assign (value := u8 (57))
                        ·
                          rfl
                        · exact color_decl_13
                        · decide
                        · rfl
                      ·
                        apply Symbolic.cert_assign (value := .bool false)
                        ·
                          apply binary_expr (by rfl) (by rfl)
                          simp [unsigned_le .w8,u8,Width.bits]
                          omega
                        · exact color_decl_11
                        · decide
                        · rfl
                ·
                  apply Symbolic.cert_seq
                  ·
                    apply Symbolic.cert_assign (value := .bool false)
                    ·
                      rfl
                    · exact color_decl_14
                    · decide
                    · rfl
                  ·
                    apply Symbolic.cert_assign (value := .bool false)
                    ·
                      rfl
                    · exact color_decl_15
                    · decide
                    · rfl
            ·
              apply Symbolic.cert_seq
              ·
                apply Symbolic.cert_seq
                ·
                  apply control_ite (b := false)
                  ·
                    rfl
                  ·
                    rfl
                  ·
                    apply Symbolic.cert_seq
                    ·
                      apply Symbolic.cert_seq
                      ·
                        apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
                        ·
                          rfl
                        · exact color_decl_16
                        · decide
                        · rfl
                      ·
                        apply Symbolic.cert_seq
                        ·
                          apply Symbolic.cert_assign (value := u8 (65))
                          ·
                            rfl
                          · exact color_decl_17
                          · decide
                          · rfl
                        ·
                          apply Symbolic.cert_assign (value := .bool true)
                          ·
                            apply binary_expr (by rfl) (by rfl)
                            simp [unsigned_ge .w8,u8,Width.bits]
                            omega
                          · exact color_decl_18
                          · decide
                          · rfl
                    ·
                      apply Symbolic.cert_seq
                      ·
                        apply Symbolic.cert_assign (value := .bool true)
                        ·
                          rfl
                        · exact color_decl_19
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
                              apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
                              ·
                                rfl
                              · exact color_decl_20
                              · decide
                              · rfl
                            ·
                              apply Symbolic.cert_seq
                              ·
                                apply Symbolic.cert_assign (value := u8 (70))
                                ·
                                  rfl
                                · exact color_decl_21
                                · decide
                                · rfl
                              ·
                                apply Symbolic.cert_assign (value := .bool false)
                                ·
                                  apply binary_expr (by rfl) (by rfl)
                                  simp [unsigned_le .w8,u8,Width.bits]
                                  omega
                                · exact color_decl_19
                                · decide
                                · rfl
                        ·
                          apply Symbolic.cert_assign (value := .bool false)
                          ·
                            rfl
                          · exact color_decl_15
                          · decide
                          · rfl
                ·
                  apply Symbolic.cert_assign (value := .bool false)
                  ·
                    rfl
                  · exact color_decl_22
                  · decide
                  · rfl
              ·
                apply Symbolic.cert_seq
                ·
                  apply Symbolic.cert_assign (value := .bool false)
                  ·
                    rfl
                  · exact color_decl_23
                  · decide
                  · rfl
                ·
                  apply Symbolic.cert_seq
                  ·
                    apply control_ite (b := false)
                    ·
                      rfl
                    ·
                      rfl
                    ·
                      apply Symbolic.cert_seq
                      ·
                        apply Symbolic.cert_seq
                        ·
                          apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
                          ·
                            rfl
                          · exact color_decl_24
                          · decide
                          · rfl
                        ·
                          apply Symbolic.cert_seq
                          ·
                            apply Symbolic.cert_assign (value := u8 (97))
                            ·
                              rfl
                            · exact color_decl_25
                            · decide
                            · rfl
                          ·
                            apply Symbolic.cert_assign (value := .bool true)
                            ·
                              apply binary_expr (by rfl) (by rfl)
                              simp [unsigned_ge .w8,u8,Width.bits]
                              omega
                            · exact color_decl_26
                            · decide
                            · rfl
                      ·
                        apply Symbolic.cert_seq
                        ·
                          apply Symbolic.cert_assign (value := .bool true)
                          ·
                            rfl
                          · exact color_decl_27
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
                                apply Symbolic.cert_assign (value := .bits .w8 (snapshot (a.source+BitVec.ofNat 64 pos)))
                                ·
                                  rfl
                                · exact color_decl_28
                                · decide
                                · rfl
                              ·
                                apply Symbolic.cert_seq
                                ·
                                  apply Symbolic.cert_assign (value := u8 (102))
                                  ·
                                    rfl
                                  · exact color_decl_29
                                  · decide
                                  · rfl
                                ·
                                  apply Symbolic.cert_assign (value := .bool false)
                                  ·
                                    apply binary_expr (by rfl) (by rfl)
                                    simp [unsigned_le .w8,u8,Width.bits]
                                    omega
                                  · exact color_decl_27
                                  · decide
                                  · rfl
                          ·
                            apply Symbolic.cert_assign (value := .bool false)
                            ·
                              rfl
                            · exact color_decl_23
                            · decide
                            · rfl
                  ·
                    apply Symbolic.cert_assign (value := .bool false)
                    ·
                      rfl
                    · exact color_decl_3
                    · decide
                    · rfl

theorem color_prep_Range6_reads (a : EntryInput) (snapshot : Mem) (pos finish : Nat) :
    Symbolic.read (envColorRange6 a snapshot pos finish) "i@1393" = .ok (u64 pos) ∧
    Symbolic.read (envColorRange6 a snapshot pos finish) "$shortCircuitResult278" = .ok (.bool false) := by exact ⟨rfl,rfl⟩

#print axioms color_prep_Range6
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
