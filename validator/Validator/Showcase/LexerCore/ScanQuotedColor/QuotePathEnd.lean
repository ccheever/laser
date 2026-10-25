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

def envEnd (a : EntryInput) (snapshot : Mem) (pos finish : Nat) : Symbolic.Env :=
  [("$equalityRight226",u64 (finish)),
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

theorem quote_case_End (a : EntryInput) (snapshot : Mem) (pos finish : Nat)
    (inside : pos < finish) (bound : finish ≤ a.n) (maxInput : a.n ≤ 16777214)
    (slash : snapshot (a.source+BitVec.ofNat 64 pos) = 92)
    (atEnd : pos+1 = finish) :
    Symbolic.execControl (Symbolic.controlReadAtom LaserFragment.fn_934.locals quoteKeep (sourceLengths a)
      (Symbolic.byteFetch "b" a.source (a.n+64) snapshot)) LaserFragment.fn_934.locals quoteKeep
        (sourceLengths a) (quoteEnv pos finish) quoteBody = .ok (envEnd a snapshot pos finish,.returned [u32 4]) := by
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
            apply control_seq_exit
            ·
              apply control_seq_exit
              ·
                apply control_seq_exit
                ·
                  apply control_ite (b := true)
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
                    apply and_expr (a := true) (b := true)
                    ·
                      rfl
                    ·
                      apply binary_expr (by rfl) (by rfl)
                      simpa only [atEnd,decide_true] using size_eq (pos+1) finish (by omega) (by omega)
                  ·
                    rfl
                · intro impossible; cases impossible
              · intro impossible; cases impossible
            · intro impossible; cases impossible

theorem quote_case_End_reads (a : EntryInput) (snapshot : Mem) (pos finish : Nat) :
    Symbolic.read (envEnd a snapshot pos finish) "i@1393" = .ok (u64 ((pos+1))) ∧
    Symbolic.read (envEnd a snapshot pos finish) "closed@2835" = .ok (.bool false) := by exact ⟨rfl,rfl⟩

#print axioms quote_case_End
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
