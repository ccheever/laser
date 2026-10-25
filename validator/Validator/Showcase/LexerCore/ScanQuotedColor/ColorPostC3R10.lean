import Validator.Showcase.LexerCore.ScanQuotedColor.ColorPostCode
import Validator.Showcase.LexerCore.ScanQuotedColor.ColorCode

/-!
[inferred] Bounded count and byte acceptance path, using the two allowed lookahead sites.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — color acceptance continuation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def envPostC3R10 (a : EntryInput) (snapshot : Mem) (begin next finish count : Nat) : Symbolic.Env :=
 [("kind@1773",u32 (5)),
  ("$assignmentRhs365",u32 (5)),
  ("$shortCircuitResult360",.bool true),
  ("$equalityRight364",u8 (45)),
  ("$equalityLeft363",u8 ((byteAt a snapshot next))),
  ("$callResult362",u8 ((byteAt a snapshot next))),
  ("$callArgument361",u64 (next)),
  ("$shortCircuitResult360",.bool true),
  ("$shortCircuitLeft359",.bool true),
  ("$shortCircuitResult327",.bool true),
  ("$shortCircuitResult356",.bool false),
  ("$equalityRight358",u8 (95)),
  ("$equalityLeft357",u8 ((byteAt a snapshot next))),
  ("$shortCircuitResult356",.bool false),
  ("$shortCircuitLeft355",.bool false),
  ("$shortCircuitResult347",.bool false),
  ("$shortCircuitResult352",.bool false),
  ("$rhs354",u8 (57)),
  ("$lhs353",u8 ((byteAt a snapshot next))),
  ("$shortCircuitResult352",.bool true),
  ("$shortCircuitLeft351",.bool true),
  ("$rhs350",u8 (48)),
  ("$lhs349",u8 ((byteAt a snapshot next))),
  ("$eagerPredicateArgument348",u8 ((byteAt a snapshot next))),
  ("$shortCircuitResult347",.bool false),
  ("$shortCircuitLeft346",.bool false),
  ("$shortCircuitResult339",.bool false),
  ("$shortCircuitResult343",.bool false),
  ("$rhs345",u8 (122)),
  ("$lhs344",u8 ((byteAt a snapshot next))),
  ("$shortCircuitResult343",.bool true),
  ("$shortCircuitLeft342",.bool true),
  ("$rhs341",u8 (97)),
  ("$lhs340",u8 ((byteAt a snapshot next))),
  ("$shortCircuitResult339",.bool false),
  ("$shortCircuitLeft338",.bool false),
  ("$shortCircuitResult335",.bool false),
  ("$rhs337",u8 (90)),
  ("$lhs336",u8 ((byteAt a snapshot next))),
  ("$shortCircuitResult335",.bool true),
  ("$shortCircuitLeft334",.bool true),
  ("$rhs333",u8 (65)),
  ("$lhs332",u8 ((byteAt a snapshot next))),
  ("$eagerPredicateArgument331",u8 ((byteAt a snapshot next))),
  ("$eagerPredicateArgument330",u8 ((byteAt a snapshot next))),
  ("$callResult329",u8 ((byteAt a snapshot next))),
  ("$callArgument328",u64 (next)),
  ("$shortCircuitResult327",.bool true),
  ("$shortCircuitLeft326",.bool true),
  ("$shortCircuitResult323",.bool true),
  ("$equalityRight325",u64 (8)),
  ("$equalityLeft324",u64 (count)),
  ("$shortCircuitResult323",.bool false),
  ("$shortCircuitLeft322",.bool false),
  ("$shortCircuitResult319",.bool false),
  ("$equalityRight321",u64 (6)),
  ("$equalityLeft320",u64 (count)),
  ("$shortCircuitResult319",.bool false),
  ("$shortCircuitLeft318",.bool false),
  ("$shortCircuitResult315",.bool false),
  ("$equalityRight317",u64 (4)),
  ("$equalityLeft316",u64 (count)),
  ("$shortCircuitResult315",.bool false),
  ("$shortCircuitLeft314",.bool false),
  ("$equalityRight313",u64 (3)),
  ("$equalityLeft312",u64 (count)),
  ("count@3768",u64 (count)),
  ("$initializer311",u64 (count)),
  ("$rhs310",u64 (1)),
  ("$lhs309",u64 ((next-begin))),
  ("$lhs307",u64 (next)),
  ("$rhs308",u64 (begin)),
  ("i@1393",u64 (next)),
  ("end@1289",u64 (finish))]

theorem color_post_C3R10 (a : EntryInput) (snapshot : Mem) (begin next finish count : Nat)
    (relation : next = begin+count+1) (bound : next ≤ finish) (limit : finish ≤ a.n)
    (maxInput : a.n ≤ 16777214) (byteBound : byteAt a snapshot next < 256)
    (countCase : count = 8) (byteRange : 123 ≤ byteAt a snapshot next ∧ byteAt a snapshot next ≤ 255) :
    Symbolic.execControl (colorAtAtom a snapshot) LaserFragment.fn_934.locals routeKeep Symbolic.noLengths
      (colorPostInput begin next finish) colorPost = .ok (envPostC3R10 a snapshot begin next finish count,.normal) := by
  rw [color_post_code]
  apply Symbolic.cert_seq
  ·
    apply Symbolic.cert_seq
    ·
      apply Symbolic.cert_seq
      ·
        apply Symbolic.cert_assign (value := u64 ((next-begin)))
        ·
          apply binary_expr (by rfl) (by rfl)
          simpa only [show next-begin = (next-begin) from by omega] using sub_eval next begin (by omega) (by omega)
        · exact post_decl_0
        · decide
        · rfl
      ·
        apply Symbolic.cert_assign (value := u64 (1))
        ·
          rfl
        · exact post_decl_1
        · decide
        · rfl
    ·
      apply Symbolic.cert_seq
      ·
        apply Symbolic.cert_guard
        exact safe_expr (by rfl) (by rfl) (safe_size_sub (next-begin) 1 (by omega) (by omega))
      ·
        apply Symbolic.cert_assign (value := u64 (count))
        ·
          apply binary_expr (by rfl) (by rfl)
          simpa only [show (next-begin)-1 = count from by omega] using sub_eval (next-begin) 1 (by omega) (by omega)
        · exact post_decl_2
        · decide
        · rfl
  ·
    apply Symbolic.cert_seq
    ·
      apply Symbolic.cert_seq
      ·
        apply Symbolic.cert_assign (value := u64 (count))
        ·
          rfl
        · exact post_decl_3
        · decide
        · rfl
      ·
        apply control_ite (b := false)
        ·
          apply Symbolic.cert_seq
          ·
            apply Symbolic.cert_seq
            ·
              apply Symbolic.cert_seq
              ·
                apply Symbolic.cert_seq
                ·
                  apply Symbolic.cert_assign (value := u64 (count))
                  ·
                    rfl
                  · exact post_decl_4
                  · decide
                  · rfl
                ·
                  apply Symbolic.cert_assign (value := u64 (3))
                  ·
                    rfl
                  · exact post_decl_5
                  · decide
                  · rfl
              ·
                apply Symbolic.cert_seq
                ·
                  apply Symbolic.cert_assign (value := .bool false)
                  ·
                    apply and_expr (a := true) (b := false)
                    ·
                      rfl
                    ·
                      apply binary_expr (by rfl) (by rfl)
                      simpa only [show count ≠ 3 from by omega,decide_false] using size_eq count 3 (by omega) (by omega)
                  · exact post_decl_6
                  · decide
                  · rfl
                ·
                  apply Symbolic.cert_assign (value := .bool false)
                  ·
                    rfl
                  · exact post_decl_7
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
                      apply Symbolic.cert_assign (value := u64 (count))
                      ·
                        rfl
                      · exact post_decl_8
                      · decide
                      · rfl
                    ·
                      apply Symbolic.cert_seq
                      ·
                        apply Symbolic.cert_assign (value := u64 (4))
                        ·
                          rfl
                        · exact post_decl_9
                        · decide
                        · rfl
                      ·
                        apply Symbolic.cert_assign (value := .bool false)
                        ·
                          apply and_expr (a := true) (b := false)
                          ·
                            rfl
                          ·
                            apply binary_expr (by rfl) (by rfl)
                            simpa only [show count ≠ 4 from by omega,decide_false] using size_eq count 4 (by omega) (by omega)
                        · exact post_decl_7
                        · decide
                        · rfl
                ·
                  apply Symbolic.cert_assign (value := .bool false)
                  ·
                    rfl
                  · exact post_decl_10
                  · decide
                  · rfl
              ·
                apply Symbolic.cert_seq
                ·
                  apply Symbolic.cert_assign (value := .bool false)
                  ·
                    rfl
                  · exact post_decl_11
                  · decide
                  · rfl
                ·
                  apply control_ite (b := false)
                  ·
                    rfl
                  ·
                    rfl
                  ·
                    apply Symbolic.cert_seq
                    ·
                      apply Symbolic.cert_assign (value := u64 (count))
                      ·
                        rfl
                      · exact post_decl_12
                      · decide
                      · rfl
                    ·
                      apply Symbolic.cert_seq
                      ·
                        apply Symbolic.cert_assign (value := u64 (6))
                        ·
                          rfl
                        · exact post_decl_13
                        · decide
                        · rfl
                      ·
                        apply Symbolic.cert_assign (value := .bool false)
                        ·
                          apply and_expr (a := true) (b := false)
                          ·
                            rfl
                          ·
                            apply binary_expr (by rfl) (by rfl)
                            simpa only [show count ≠ 6 from by omega,decide_false] using size_eq count 6 (by omega) (by omega)
                        · exact post_decl_11
                        · decide
                        · rfl
          ·
            apply Symbolic.cert_seq
            ·
              apply Symbolic.cert_seq
              ·
                apply Symbolic.cert_seq
                ·
                  apply Symbolic.cert_assign (value := .bool false)
                  ·
                    rfl
                  · exact post_decl_14
                  · decide
                  · rfl
                ·
                  apply Symbolic.cert_assign (value := .bool false)
                  ·
                    rfl
                  · exact post_decl_15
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
                      apply Symbolic.cert_assign (value := u64 (count))
                      ·
                        rfl
                      · exact post_decl_16
                      · decide
                      · rfl
                    ·
                      apply Symbolic.cert_seq
                      ·
                        apply Symbolic.cert_assign (value := u64 (8))
                        ·
                          rfl
                        · exact post_decl_17
                        · decide
                        · rfl
                      ·
                        apply Symbolic.cert_assign (value := .bool true)
                        ·
                          apply and_expr (a := true) (b := true)
                          ·
                            rfl
                          ·
                            apply binary_expr (by rfl) (by rfl)
                            simpa only [show count = 8 from by omega,decide_true] using size_eq count 8 (by omega) (by omega)
                        · exact post_decl_15
                        · decide
                        · rfl
                ·
                  apply Symbolic.cert_assign (value := .bool true)
                  ·
                    rfl
                  · exact post_decl_18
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
                  · exact post_decl_19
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
                            apply Symbolic.cert_assign (value := u64 (next))
                            ·
                              rfl
                            · exact post_decl_20
                            · decide
                            · rfl
                          ·
                            exact color_word_call (by rfl) (by omega) (by omega)
                        ·
                          apply Symbolic.cert_seq
                          ·
                            apply Symbolic.cert_assign (value := u8 ((byteAt a snapshot next)))
                            ·
                              rfl
                            · exact post_decl_21
                            · decide
                            · rfl
                          ·
                            apply Symbolic.cert_seq
                            ·
                              rfl
                            ·
                              apply Symbolic.cert_assign (value := u8 ((byteAt a snapshot next)))
                              ·
                                rfl
                              · exact post_decl_22
                              · decide
                              · rfl
                      ·
                        apply Symbolic.cert_seq
                        ·
                          apply Symbolic.cert_seq
                          ·
                            rfl
                          ·
                            apply Symbolic.cert_assign (value := u8 ((byteAt a snapshot next)))
                            ·
                              rfl
                            · exact post_decl_23
                            · decide
                            · rfl
                        ·
                          apply Symbolic.cert_seq
                          ·
                            apply Symbolic.cert_assign (value := u8 (65))
                            ·
                              rfl
                            · exact post_decl_24
                            · decide
                            · rfl
                          ·
                            apply Symbolic.cert_seq
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                apply binary_expr (by rfl) (by rfl)
                                simp only [unsigned_ge .w8,u8,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show (byteAt a snapshot next) < 256 from by omega),Nat.mod_eq_of_lt (show 65 < 256 from by omega)]
                                simp only [show ((byteAt a snapshot next) ≥ 65) from by omega,decide_true]
                              · exact post_decl_25
                              · decide
                              · rfl
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                rfl
                              · exact post_decl_26
                              · decide
                              · rfl
                    ·
                      apply Symbolic.cert_seq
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
                                apply Symbolic.cert_assign (value := u8 ((byteAt a snapshot next)))
                                ·
                                  rfl
                                · exact post_decl_27
                                · decide
                                · rfl
                              ·
                                apply Symbolic.cert_seq
                                ·
                                  apply Symbolic.cert_assign (value := u8 (90))
                                  ·
                                    rfl
                                  · exact post_decl_28
                                  · decide
                                  · rfl
                                ·
                                  apply Symbolic.cert_assign (value := .bool false)
                                  ·
                                    apply binary_expr (by rfl) (by rfl)
                                    simp only [unsigned_le .w8,u8,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show (byteAt a snapshot next) < 256 from by omega),Nat.mod_eq_of_lt (show 90 < 256 from by omega)]
                                    simp only [show ¬((byteAt a snapshot next) ≤ 90) from by omega,decide_false]
                                  · exact post_decl_26
                                  · decide
                                  · rfl
                          ·
                            apply Symbolic.cert_assign (value := .bool false)
                            ·
                              rfl
                            · exact post_decl_29
                            · decide
                            · rfl
                        ·
                          apply Symbolic.cert_seq
                          ·
                            apply Symbolic.cert_assign (value := .bool false)
                            ·
                              rfl
                            · exact post_decl_30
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
                                    apply Symbolic.cert_assign (value := u8 ((byteAt a snapshot next)))
                                    ·
                                      rfl
                                    · exact post_decl_31
                                    · decide
                                    · rfl
                                  ·
                                    apply Symbolic.cert_seq
                                    ·
                                      apply Symbolic.cert_assign (value := u8 (97))
                                      ·
                                        rfl
                                      · exact post_decl_32
                                      · decide
                                      · rfl
                                    ·
                                      apply Symbolic.cert_assign (value := .bool true)
                                      ·
                                        apply binary_expr (by rfl) (by rfl)
                                        simp only [unsigned_ge .w8,u8,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show (byteAt a snapshot next) < 256 from by omega),Nat.mod_eq_of_lt (show 97 < 256 from by omega)]
                                        simp only [show ((byteAt a snapshot next) ≥ 97) from by omega,decide_true]
                                      · exact post_decl_33
                                      · decide
                                      · rfl
                                ·
                                  apply Symbolic.cert_seq
                                  ·
                                    apply Symbolic.cert_assign (value := .bool true)
                                    ·
                                      rfl
                                    · exact post_decl_34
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
                                          apply Symbolic.cert_assign (value := u8 ((byteAt a snapshot next)))
                                          ·
                                            rfl
                                          · exact post_decl_35
                                          · decide
                                          · rfl
                                        ·
                                          apply Symbolic.cert_seq
                                          ·
                                            apply Symbolic.cert_assign (value := u8 (122))
                                            ·
                                              rfl
                                            · exact post_decl_36
                                            · decide
                                            · rfl
                                          ·
                                            apply Symbolic.cert_assign (value := .bool false)
                                            ·
                                              apply binary_expr (by rfl) (by rfl)
                                              simp only [unsigned_le .w8,u8,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show (byteAt a snapshot next) < 256 from by omega),Nat.mod_eq_of_lt (show 122 < 256 from by omega)]
                                              simp only [show ¬((byteAt a snapshot next) ≤ 122) from by omega,decide_false]
                                            · exact post_decl_34
                                            · decide
                                            · rfl
                                    ·
                                      apply Symbolic.cert_assign (value := .bool false)
                                      ·
                                        rfl
                                      · exact post_decl_30
                                      · decide
                                      · rfl
                            ·
                              apply Symbolic.cert_assign (value := .bool false)
                              ·
                                rfl
                              · exact post_decl_37
                              · decide
                              · rfl
                      ·
                        apply Symbolic.cert_seq
                        ·
                          apply Symbolic.cert_seq
                          ·
                            apply Symbolic.cert_assign (value := .bool false)
                            ·
                              rfl
                            · exact post_decl_38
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
                                    apply Symbolic.cert_seq
                                    ·
                                      apply Symbolic.cert_assign (value := u8 ((byteAt a snapshot next)))
                                      ·
                                        rfl
                                      · exact post_decl_39
                                      · decide
                                      · rfl
                                    ·
                                      rfl
                                  ·
                                    apply Symbolic.cert_seq
                                    ·
                                      apply Symbolic.cert_assign (value := u8 ((byteAt a snapshot next)))
                                      ·
                                        rfl
                                      · exact post_decl_40
                                      · decide
                                      · rfl
                                    ·
                                      apply Symbolic.cert_assign (value := u8 (48))
                                      ·
                                        rfl
                                      · exact post_decl_41
                                      · decide
                                      · rfl
                                ·
                                  apply Symbolic.cert_seq
                                  ·
                                    apply Symbolic.cert_seq
                                    ·
                                      apply Symbolic.cert_assign (value := .bool true)
                                      ·
                                        apply binary_expr (by rfl) (by rfl)
                                        simp only [unsigned_ge .w8,u8,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show (byteAt a snapshot next) < 256 from by omega),Nat.mod_eq_of_lt (show 48 < 256 from by omega)]
                                        simp only [show ((byteAt a snapshot next) ≥ 48) from by omega,decide_true]
                                      · exact post_decl_42
                                      · decide
                                      · rfl
                                    ·
                                      apply Symbolic.cert_assign (value := .bool true)
                                      ·
                                        rfl
                                      · exact post_decl_43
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
                                          apply Symbolic.cert_assign (value := u8 ((byteAt a snapshot next)))
                                          ·
                                            rfl
                                          · exact post_decl_44
                                          · decide
                                          · rfl
                                        ·
                                          apply Symbolic.cert_seq
                                          ·
                                            apply Symbolic.cert_assign (value := u8 (57))
                                            ·
                                              rfl
                                            · exact post_decl_45
                                            · decide
                                            · rfl
                                          ·
                                            apply Symbolic.cert_assign (value := .bool false)
                                            ·
                                              apply binary_expr (by rfl) (by rfl)
                                              simp only [unsigned_le .w8,u8,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show (byteAt a snapshot next) < 256 from by omega),Nat.mod_eq_of_lt (show 57 < 256 from by omega)]
                                              simp only [show ¬((byteAt a snapshot next) ≤ 57) from by omega,decide_false]
                                            · exact post_decl_43
                                            · decide
                                            · rfl
                                    ·
                                      apply Symbolic.cert_assign (value := .bool false)
                                      ·
                                        rfl
                                      · exact post_decl_38
                                      · decide
                                      · rfl
                            ·
                              apply Symbolic.cert_assign (value := .bool false)
                              ·
                                rfl
                              · exact post_decl_46
                              · decide
                              · rfl
                        ·
                          apply Symbolic.cert_seq
                          ·
                            apply Symbolic.cert_assign (value := .bool false)
                            ·
                              rfl
                            · exact post_decl_47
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
                                  apply Symbolic.cert_assign (value := u8 ((byteAt a snapshot next)))
                                  ·
                                    rfl
                                  · exact post_decl_48
                                  · decide
                                  · rfl
                                ·
                                  apply Symbolic.cert_seq
                                  ·
                                    apply Symbolic.cert_assign (value := u8 (95))
                                    ·
                                      rfl
                                    · exact post_decl_49
                                    · decide
                                    · rfl
                                  ·
                                    apply Symbolic.cert_assign (value := .bool false)
                                    ·
                                      apply and_expr (a := true) (b := false)
                                      ·
                                        rfl
                                      ·
                                        apply binary_expr (by rfl) (by rfl)
                                        simpa only [show (byteAt a snapshot next) ≠ 95 from by omega,decide_false] using byte_eq (byteAt a snapshot next) 95 (by omega) (by omega)
                                    · exact post_decl_47
                                    · decide
                                    · rfl
                            ·
                              apply Symbolic.cert_assign (value := .bool true)
                              ·
                                apply not_expr (a := false)
                                rfl
                              · exact post_decl_19
                              · decide
                              · rfl
              ·
                apply Symbolic.cert_seq
                ·
                  apply Symbolic.cert_assign (value := .bool true)
                  ·
                    rfl
                  · exact post_decl_50
                  · decide
                  · rfl
                ·
                  apply Symbolic.cert_seq
                  ·
                    apply Symbolic.cert_assign (value := .bool true)
                    ·
                      rfl
                    · exact post_decl_51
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
                          apply Symbolic.cert_assign (value := u64 (next))
                          ·
                            rfl
                          · exact post_decl_52
                          · decide
                          · rfl
                        ·
                          exact color_dash_call (by rfl) (by omega) (by omega)
                      ·
                        apply Symbolic.cert_seq
                        ·
                          apply Symbolic.cert_assign (value := u8 ((byteAt a snapshot next)))
                          ·
                            rfl
                          · exact post_decl_53
                          · decide
                          · rfl
                        ·
                          apply Symbolic.cert_seq
                          ·
                            apply Symbolic.cert_assign (value := u8 (45))
                            ·
                              rfl
                            · exact post_decl_54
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
                                simpa only [show (byteAt a snapshot next) ≠ 45 from by omega,decide_false] using byte_eq (byteAt a snapshot next) 45 (by omega) (by omega)
                            · exact post_decl_51
                            · decide
                            · rfl
        ·
          apply not_expr (a := true)
          rfl
        ·
          rfl
    ·
      apply Symbolic.cert_seq
      ·
        apply Symbolic.cert_assign (value := u32 (5))
        ·
          rfl
        · exact post_decl_55
        · decide
        · rfl
      ·
        apply Symbolic.cert_assign (value := u32 (5))
        ·
          rfl
        · exact post_decl_56
        · decide
        · rfl

theorem color_post_C3R10_kind (a : EntryInput) (snapshot : Mem) (begin next finish count : Nat) :
    Symbolic.read (envPostC3R10 a snapshot begin next finish count) "kind@1773" = .ok (u32 5) := rfl

#print axioms color_post_C3R10
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
