import Validator.Showcase.LexerLeaf.Simple.DeclarationParts

/-!
[inferred] Checked condition, annotations, and increment for the frozen word loop.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual condition preparation and rank checks.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
instance (a : EntryInput) (m : Mem) (i : Nat) : Decidable (Alpha a m i) :=
  inferInstanceAs (Decidable (letterByte (byteAt a m i) = true ∨ digitByte (byteAt a m i) = true))

variable {a : EntryInput} {start limit cursor : Nat} {c : Config}

private theorem declaration_invariants_symbolic (a : EntryInput) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (hcursor : cursor ≤ limit) (hlimit : limit ≤ a.n) :
    clauses (declarationEnv start limit cursor) (sourceLengths a) declarationAnnCode.invariants = .ok none := by
  have hbound : limit ≤ a.n+64 := by omega
  simp (disch := omega) [declarationAnnCode,declarationEnv,sourceLengths,clauses,
    Symbolic.eval,Symbolic.read,List.find?,unsigned_le,Value.asBool,Option.toExcept,Bind.bind,Except.bind,
    Pure.pure,Except.pure,u64,Width.bits,Nat.mod_eq_of_lt,hcursor,hbound]

private theorem declaration_rankchecks_symbolic (a : EntryInput) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (hcursor : cursor ≤ limit) (hlimit : limit ≤ a.n) :
    clauses (declarationEnv start limit cursor) (sourceLengths a) declarationAnnCode.rankChecks = .ok none := by
  simp (disch := omega) [declarationAnnCode,declarationEnv,sourceLengths,clauses,
    Symbolic.eval,Symbolic.read,List.find?,safe_size_sub,Value.asBool,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,u64,Width.bits]

private theorem declaration_rank_symbolic (a : EntryInput) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (hcursor : cursor ≤ limit) (hlimit : limit ≤ a.n) :
    Symbolic.eval (declarationEnv start limit cursor) (sourceLengths a) declarationAnnCode.rank =
      .ok (u64 (limit-cursor)) := by
  simp (disch := omega) [declarationAnnCode,declarationEnv,Symbolic.eval,Symbolic.read,List.find?,
    unsigned_sub,ofNat64_sub,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,u64]
  exact ofNat64_sub limit cursor (by omega) hcursor

theorem declaration_invariants (facts : DeclarationFrame a start limit c cursor)
    (hcursor : cursor ≤ limit) (hlimit : limit ≤ a.n) :
    checkClauses c.frame c.state declarationAnnCode.invariants = .ok none :=
  clauses_sound (agrees_of_inputs facts.2.2.2) (source_lengths facts.1) _ none
    (declaration_invariants_symbolic a start limit cursor facts.1.1.1.1 hcursor hlimit)

theorem declaration_rankchecks (facts : DeclarationFrame a start limit c cursor)
    (hcursor : cursor ≤ limit) (hlimit : limit ≤ a.n) :
    checkClauses c.frame c.state declarationAnnCode.rankChecks = .ok none :=
  clauses_sound (agrees_of_inputs facts.2.2.2) (source_lengths facts.1) _ none
    (declaration_rankchecks_symbolic a start limit cursor facts.1.1.1.1 hcursor hlimit)

theorem declaration_rank_value (facts : DeclarationFrame a start limit c cursor)
    (hcursor : cursor ≤ limit) (hlimit : limit ≤ a.n) :
    FragmentV1.eval c.frame c.state declarationAnnCode.rank = .ok (u64 (limit-cursor)) :=
  eval_sound (agrees_of_inputs facts.2.2.2) (source_lengths facts.1) _ _
    (declaration_rank_symbolic a start limit cursor facts.1.1.1.1 hcursor hlimit)

theorem declaration_rank_sign (f : Frame) : rankSign f declarationAnnCode.rank = .ok .unsigned := rfl

def declarationBodyEnv (start limit cursor : Nat) : Env :=
  [("end@2895",u64 (cursor+1)),("$assignmentRhs34",u64 1),("$compoundPlace33",u64 cursor)] ++
    declarationEnv start limit cursor

theorem declaration_body_exec (a : EntryInput) (m : Mem) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (hcursor : cursor < limit) (hlimit : limit ≤ a.n) :
    declarationExec a m (declarationEnv start limit cursor) declarationBodyCode =
      .ok (declarationBodyEnv start limit cursor,.normal) := by
  have hadd : BitVec.ofNat 64 cursor + BitVec.ofNat 64 1 = BitVec.ofNat 64 (cursor+1) :=
    (BitVec.ofNat_add cursor 1).symm
  have hsafe := safe_size_add cursor 1 (by omega)
  change execControl _ _ _ _ _ declarationBodyCode = _
  repeat' first
  | control_step
  | solve | simp (disch := omega) [*,declarationBodyEnv,declarationEnv,Symbolic.eval,Symbolic.read,List.find?,
      sourceLengths,Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,Width.bits,u64,
      unsigned_add] <;> (first | rfl | constructor <;> rfl)

theorem declaration_body_cursor (start limit cursor : Nat) :
    Symbolic.read (declarationBodyEnv start limit cursor) "end@2895" = .ok (u64 (cursor+1)) := rfl

theorem declaration_prep (a : EntryInput) (m : Mem) (start limit cursor : Nat)
    (hn : a.n ≤ 16777214) (hcursor : cursor ≤ limit) (hlimit : limit ≤ a.n) :
    ∃ env, declarationExec a m (declarationEnv start limit cursor) declarationPrepCode = .ok (env,.normal) ∧
      Symbolic.read env "$shortCircuitResult4" = .ok (.bool (decide (cursor < limit ∧ Alpha a m cursor))) ∧
      Symbolic.read env "end@2895" = .ok (u64 cursor) := by
  have hindex : cursor < a.n+64 := by omega
  by_cases hgap : cursor < limit
  · by_cases h0 : 65 ≤ (m (a.source+BitVec.ofNat 64 cursor)).toNat <;> (try omega) <;>
      by_cases h1 : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≤ 90 <;> (try omega) <;>
      by_cases h2 : 97 ≤ (m (a.source+BitVec.ofNat 64 cursor)).toNat <;> (try omega) <;>
      by_cases h3 : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≤ 122 <;> (try omega) <;>
      by_cases h4 : 48 ≤ (m (a.source+BitVec.ofNat 64 cursor)).toNat <;> (try omega) <;>
      by_cases h5 : (m (a.source+BitVec.ofNat 64 cursor)).toNat ≤ 57 <;> (try omega)
    all_goals
      refine ⟨_,(by
        change execControl _ _ _ _ _ declarationPrepCode = _
        repeat' first
        | control_step
        | solve | simp (disch := omega) [*,declarationEnv,declaration_atom_load,Symbolic.eval,Symbolic.read,
            List.find?,sourceLengths,Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,
            Pure.pure,Except.pure,Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,
            show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,bits_beq,
            unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,Nat.mod_eq_of_lt] <;>
            (first | rfl | constructor <;> rfl)),?_,?_⟩
      · simp [*,Alpha,byteAt,letterByte,digitByte,declarationEnv,Symbolic.read,List.find?,Option.toExcept,u64]
      · simp [declarationEnv,Symbolic.read,List.find?,Option.toExcept,u64]
  · refine ⟨_,(by
      change execControl _ _ _ _ _ declarationPrepCode = _
      repeat' first
      | control_step
      | solve | simp (disch := omega) [*,declarationEnv,declaration_atom_load,Symbolic.eval,Symbolic.read,
          List.find?,sourceLengths,Value.asBool,Value.asNat,Option.toExcept,Bind.bind,Except.bind,
          Pure.pure,Except.pure,Ty.accepts,show (Width.w64 == Width.w64) = true from rfl,
          show (Width.w8 == Width.w8) = true from rfl,Width.bits,u64,byteFetch,bits_beq,
          unsigned_eq,unsigned_lt,unsigned_le,unsigned_ge,Nat.mod_eq_of_lt] <;>
          (first | rfl | constructor <;> rfl)),?_,?_⟩
    · simp [hgap,declarationEnv,Symbolic.read,List.find?,Option.toExcept,u64]
    · simp [declarationEnv,Symbolic.read,List.find?,Option.toExcept,u64]

def declarationCurrent (c : Config) : Nat :=
  match c.frame.read c.state "end@2895" with
  | .ok (.bits .w64 value) => value.toNat
  | _ => 0

theorem declaration_current (facts : DeclarationFrame a start limit c cursor) (hcursor : cursor ≤ limit)
    (hlimit : limit ≤ a.n) : declarationCurrent c = cursor := by
  have hn : a.n ≤ 16777214 := facts.1.1.1.1
  simp only [declarationCurrent,declaration_input_cursor facts.2.2.2,u64,BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt (by omega)

end Validator.Showcase.FragmentV1.Lexer.Simple
