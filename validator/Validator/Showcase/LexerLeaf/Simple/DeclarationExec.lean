import Validator.Showcase.LexerLeaf.Simple.DeclarationAtom
import Validator.Showcase.LexerLeaf.Simple.DeclarationKeywords

/-!
[inferred] Compositional execution of the frozen declaration keyword tests.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact short-circuit comparisons.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 20000000
set_option linter.unusedSimpArgs false

 theorem declaration_program_load (a : EntryInput) (m : Mem) (start limit finish : Nat)
    (env : Env) (dst buf : Name) (idx : Expr) (field : Name) (check : Check) :
    declarationAtom a m start limit finish env (.load dst buf idx field check) =
      declarationReadAtom a m env (.load dst buf idx field check) := by
  classical
  have h : Stmt.load dst buf idx field check ≠ declarationLoopCode := by intro h; cases h
  simp only [declarationAtom,if_neg h]

theorem declaration_program_loop (a : EntryInput) (m : Mem) (start limit finish : Nat)
    (env : Env) (hs : Symbolic.read env "start@2849" = .ok (u64 start))
    (hl : Symbolic.read env "limit@2862" = .ok (u64 limit))
    (he : Symbolic.read env "end@2895" = .ok (u64 start)) :
    declarationAtom a m start limit finish env declarationLoopCode =
      .ok (declarationEnv start limit finish,.normal) := by
  classical
  simp [declarationAtom,hs,hl,he]

macro "declaration_finish" : tactic => `(tactic| (
  simp only [Nat.add_zero] at *
  refine ⟨_,(by
    change execControl _ _ _ _ _ declarationFullCode = _
    repeat' first
    | control_step
    | control_loop_step
    | solve | apply declaration_program_loop <;> rfl
    | solve | simp (disch := omega) [*,declarationEnv,declaration_program_load,declaration_atom_load,
        Symbolic.eval,Symbolic.evalList,Symbolic.read,List.find?,sourceLengths,Value.asBool,Value.asNat,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Ty.accepts,
        show (Width.w64 == Width.w64) = true from rfl,
        show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,bits_beq,
        unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,unsigned_add,unsigned_sub,Nat.mod_eq_of_lt,
        keywordCode,byteAt,BitVec.toNat_eq] <;> (first | rfl | omega | constructor <;> rfl))⟩))

theorem declaration_exec (a : EntryInput) (m : Mem) (start limit finish : Nat)
    (hn : a.n ≤ 16777214) (hs : start ≤ finish) (hf : finish ≤ limit) (hl : limit ≤ a.n) :
    ∃ env, execControl (declarationAtom a m start limit finish) LaserFragment.fn_948.locals
      ["start@2849","limit@2862"] (sourceLengths a)
      [("start@2849",u64 start),("limit@2862",u64 limit)] declarationFullCode =
      .ok (env,.returned [.bool (keywordCode a m start finish)]) := by
  classical
  have hindex0 : start < a.n+64 := by omega
  have hindex1 : start+1 < a.n+64 := by omega
  have hindex2 : start+2 < a.n+64 := by omega
  have hindex3 : start+3 < a.n+64 := by omega
  have hindex4 : start+4 < a.n+64 := by omega
  have hindex5 : start+5 < a.n+64 := by omega
  have hindex6 : start+6 < a.n+64 := by omega
  have hindex7 : start+7 < a.n+64 := by omega
  have hindex8 : start+8 < a.n+64 := by omega
  have hsub := ofNat64_sub finish start (by omega) hs
  have hsafe := safe_size_sub finish start hs (by omega)
  have hadd0 : BitVec.ofNat 64 start + BitVec.ofNat 64 0 = BitVec.ofNat 64 (start+0) := (BitVec.ofNat_add start 0).symm
  have hsafe0 := safe_size_add start 0 (by omega)
  have hadd1 : BitVec.ofNat 64 start + BitVec.ofNat 64 1 = BitVec.ofNat 64 (start+1) := (BitVec.ofNat_add start 1).symm
  have hsafe1 := safe_size_add start 1 (by omega)
  have hadd2 : BitVec.ofNat 64 start + BitVec.ofNat 64 2 = BitVec.ofNat 64 (start+2) := (BitVec.ofNat_add start 2).symm
  have hsafe2 := safe_size_add start 2 (by omega)
  have hadd3 : BitVec.ofNat 64 start + BitVec.ofNat 64 3 = BitVec.ofNat 64 (start+3) := (BitVec.ofNat_add start 3).symm
  have hsafe3 := safe_size_add start 3 (by omega)
  have hadd4 : BitVec.ofNat 64 start + BitVec.ofNat 64 4 = BitVec.ofNat 64 (start+4) := (BitVec.ofNat_add start 4).symm
  have hsafe4 := safe_size_add start 4 (by omega)
  have hadd5 : BitVec.ofNat 64 start + BitVec.ofNat 64 5 = BitVec.ofNat 64 (start+5) := (BitVec.ofNat_add start 5).symm
  have hsafe5 := safe_size_add start 5 (by omega)
  have hadd6 : BitVec.ofNat 64 start + BitVec.ofNat 64 6 = BitVec.ofNat 64 (start+6) := (BitVec.ofNat_add start 6).symm
  have hsafe6 := safe_size_add start 6 (by omega)
  have hadd7 : BitVec.ofNat 64 start + BitVec.ofNat 64 7 = BitVec.ofNat 64 (start+7) := (BitVec.ofNat_add start 7).symm
  have hsafe7 := safe_size_add start 7 (by omega)
  have hadd8 : BitVec.ofNat 64 start + BitVec.ofNat 64 8 = BitVec.ofNat 64 (start+8) := (BitVec.ofNat_add start 8).symm
  have hsafe8 := safe_size_add start 8 (by omega)
  by_cases h9 : finish-start = 9
  · by_cases hbyte29 : (m (a.source+BitVec.ofNat 64 (start+0))).toNat = 99
    · by_cases hbyte30 : (m (a.source+BitVec.ofNat 64 (start+1))).toNat = 111
      · by_cases hbyte31 : (m (a.source+BitVec.ofNat 64 (start+2))).toNat = 109
        · by_cases hbyte32 : (m (a.source+BitVec.ofNat 64 (start+3))).toNat = 112
          · by_cases hbyte33 : (m (a.source+BitVec.ofNat 64 (start+4))).toNat = 111
            · by_cases hbyte34 : (m (a.source+BitVec.ofNat 64 (start+5))).toNat = 110
              · by_cases hbyte35 : (m (a.source+BitVec.ofNat 64 (start+6))).toNat = 101
                · by_cases hbyte36 : (m (a.source+BitVec.ofNat 64 (start+7))).toNat = 110
                  · by_cases hbyte37 : (m (a.source+BitVec.ofNat 64 (start+8))).toNat = 116
                    · declaration_finish
                    · declaration_finish
                  · declaration_finish
                · declaration_finish
              · declaration_finish
            · declaration_finish
          · declaration_finish
        · declaration_finish
      · declaration_finish
    · declaration_finish
  · by_cases h4 : finish-start = 4
    · by_cases hbyte38 : (m (a.source+BitVec.ofNat 64 (start+0))).toNat = 102
      · by_cases hbyte39 : (m (a.source+BitVec.ofNat 64 (start+1))).toNat = 111
        · by_cases hbyte40 : (m (a.source+BitVec.ofNat 64 (start+2))).toNat = 110
          · by_cases hbyte41 : (m (a.source+BitVec.ofNat 64 (start+3))).toNat = 116
            · declaration_finish
            · declaration_finish
          · declaration_finish
        · declaration_finish
      · by_cases hbyte42 : (m (a.source+BitVec.ofNat 64 (start+0))).toNat = 116
        · by_cases hbyte43 : (m (a.source+BitVec.ofNat 64 (start+1))).toNat = 101
          · by_cases hbyte44 : (m (a.source+BitVec.ofNat 64 (start+2))).toNat = 115
            · by_cases hbyte45 : (m (a.source+BitVec.ofNat 64 (start+3))).toNat = 116
              · declaration_finish
              · declaration_finish
            · declaration_finish
          · declaration_finish
        · declaration_finish
    · by_cases h5 : finish-start = 5
      · by_cases hbyte46 : (m (a.source+BitVec.ofNat 64 (start+0))).toNat = 115
        · by_cases hbyte47 : (m (a.source+BitVec.ofNat 64 (start+1))).toNat = 104
          · by_cases hbyte48 : (m (a.source+BitVec.ofNat 64 (start+2))).toNat = 97
            · by_cases hbyte49 : (m (a.source+BitVec.ofNat 64 (start+3))).toNat = 112
              · by_cases hbyte50 : (m (a.source+BitVec.ofNat 64 (start+4))).toNat = 101
                · declaration_finish
                · declaration_finish
              · declaration_finish
            · declaration_finish
          · by_cases hbyte51 : (m (a.source+BitVec.ofNat 64 (start+1))).toNat = 116
            · by_cases hbyte52 : (m (a.source+BitVec.ofNat 64 (start+2))).toNat = 121
              · by_cases hbyte53 : (m (a.source+BitVec.ofNat 64 (start+3))).toNat = 108
                · by_cases hbyte54 : (m (a.source+BitVec.ofNat 64 (start+4))).toNat = 101
                  · declaration_finish
                  · declaration_finish
                · declaration_finish
              · declaration_finish
            · declaration_finish
        · declaration_finish
      · by_cases h2 : finish-start = 2
        · by_cases hbyte55 : (m (a.source+BitVec.ofNat 64 (start+0))).toNat = 102
          · by_cases hbyte56 : (m (a.source+BitVec.ofNat 64 (start+1))).toNat = 110
            · declaration_finish
            · declaration_finish
          · declaration_finish
        · declaration_finish

end Validator.Showcase.FragmentV1.Lexer.Simple
