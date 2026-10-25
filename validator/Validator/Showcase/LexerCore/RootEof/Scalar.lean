import Validator.Showcase.LexerCore.RootEof.Execute
import Validator.Showcase.LexerCore.Rules.PureCertificates
import Validator.Showcase.FragmentV1Rules.Arithmetic32

/-!
[inferred] Small certificates for the scalar EOF groups. The arithmetic guard
uses the generic 32-bit rule; the other groups only copy initialized scalars.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — finite scalar execution certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

private theorem scalar_params : LaserFragment.fn_935.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
private theorem decl320 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityLeft320")) =
    some ⟨"$equalityLeft320",.int .w64 .unsigned .size,"$equalityLeft320"⟩ := rfl
private theorem decl321 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$equalityRight321")) =
    some ⟨"$equalityRight321",.int .w64 .unsigned .size,"$equalityRight321"⟩ := rfl
private theorem decl322 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$compoundPlace322")) =
    some ⟨"$compoundPlace322",.int .w32 .unsigned .machine,"$compoundPlace322"⟩ := rfl
private theorem decl323 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$assignmentRhs323")) =
    some ⟨"$assignmentRhs323",.int .w32 .unsigned .machine,"$assignmentRhs323"⟩ := rfl
private theorem declLine : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "s@5117.line")) =
    some ⟨"s@5117.line",.int .w32 .unsigned .machine,"s@5117"⟩ := rfl
private theorem decl324 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rangeStart324")) =
    some ⟨"$rangeStart324",.int .w64 .unsigned .size,"$rangeStart324"⟩ := rfl
private theorem decl325 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rangeEnd325")) =
    some ⟨"$rangeEnd325",.int .w64 .unsigned .size,"$rangeEnd325"⟩ := rfl
private theorem decl8779 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "j@8779")) =
    some ⟨"j@8779",.int .w64 .unsigned .size,"j@8779"⟩ := rfl
private theorem decl327 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callArgument327")) =
    some ⟨"$callArgument327",.int .w32 .unsigned .machine,"$callArgument327"⟩ := rfl
private theorem decl328 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callArgument328")) =
    some ⟨"$callArgument328",.int .w64 .unsigned .size,"$callArgument328"⟩ := rfl
private theorem decl329 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callArgument329")) =
    some ⟨"$callArgument329",.int .w64 .unsigned .size,"$callArgument329"⟩ := rfl
private theorem decl330 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callArgument330")) =
    some ⟨"$callArgument330",.int .w64 .unsigned .size,"$callArgument330"⟩ := rfl
private theorem decl326 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rangeCursor326")) =
    some ⟨"$rangeCursor326",.int .w64 .unsigned .size,"$rangeCursor326"⟩ := rfl
private theorem decl332 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callArgument332")) =
    some ⟨"$callArgument332",.int .w64 .unsigned .size,"$callArgument332"⟩ := rfl
private theorem decl333 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callArgument333")) =
    some ⟨"$callArgument333",.int .w64 .unsigned .size,"$callArgument333"⟩ := rfl
private theorem decl334 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callArgument334")) =
    some ⟨"$callArgument334",.int .w64 .unsigned .size,"$callArgument334"⟩ := rfl
private theorem decl331 : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$callArgument331")) =
    some ⟨"$callArgument331",.int .w32 .unsigned .machine,"$callArgument331"⟩ := rfl

abbrev scalarKeep := LaserFragment.fn_935.params.flatMap paramNames

def preparedEnv (a : EntryInput) (s : LexState) (count consumed : Nat) : CoreRules.Symbolic.Env :=
  ("$equalityRight321",u64 0)::("$equalityLeft320",u64 s.nref)::inputs a s count consumed

def leadEnv (a : EntryInput) (s : LexState) (count consumed : Nat) : CoreRules.Symbolic.Env :=
  [("j@8779",u64 1),("$rangeEnd325",u64 count),("$rangeStart324",u64 1),
   ("s@5117.line",u32 (s.line+1)),("$assignmentRhs323",u32 1),
   ("$compoundPlace322",u32 s.line)] ++ inputs a s count consumed

def loopEnv (a : EntryInput) (s : LexState) (count consumed i : Nat) : CoreRules.Symbolic.Env :=
  [("$rangeCursor326",u64 i),("$rangeStart324",u64 1),("$rangeEnd325",u64 count)] ++ inputs a s count consumed

theorem preparation_exec (a : EntryInput) (s : LexState) (count consumed : Nat) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths
      (inputs a s count consumed) preparation = .ok (preparedEnv a s count consumed,none) := by
  rw [prep_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,inputs,preparedEnv,LexState.values,
    scalarKeep,scalar_params,decl320,decl321,decl322,decl323,declLine,decl324,decl325,decl8779,decl327,decl328,decl329,decl330,decl326,decl332,decl333,decl334,decl331,u64,Ty.accepts,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem lead_exec (a : EntryInput) (s : LexState) (count consumed : Nat) (line : s.line ≤ 16777214) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths
      (inputs a s count consumed) lead = .ok (leadEnv a s count consumed,none) := by
  let e0 := inputs a s count consumed
  let e1 := ("$compoundPlace322",u32 s.line)::e0
  let e2 := ("$assignmentRhs323",u32 1)::e1
  let e3 := ("s@5117.line",u32 (s.line+1))::e2
  let e4 := ("$rangeStart324",u64 1)::e3
  let e5 := ("$rangeEnd325",u64 count)::e4
  have a0 : CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths e0
      (.assign "$compoundPlace322" (.local "s@5117.line")) = .ok (e1,none) := by
    apply CoreRules.Symbolic.pure_assign (value := u32 s.line) _ decl322 (by decide) rfl
    simp [e0,inputs,LexState.values,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,Option.toExcept]
  have a1 : CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths e1
      (.assign "$assignmentRhs323" (.lit (u32 1))) = .ok (e2,none) :=
    CoreRules.Symbolic.pure_assign rfl decl323 (by decide) rfl
  have guard : CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths e2
      (.guard (.safe .add .unsigned (.local "$compoundPlace322") (.local "$assignmentRhs323") 0 4294967295)
        ⟨"lexer.lsr",321,5,[]⟩ "E_OVERFLOW") = .ok (e2,none) := by
    apply CoreRules.Symbolic.pure_guard
    have safe := Hoare.safe_u32_add s.line 1 (by omega)
    simp [e2,e1,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,u32,safe,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have a2 : CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths e2
      (.assign "s@5117.line" (.binary .add .unsigned (.local "$compoundPlace322") (.local "$assignmentRhs323"))) =
        .ok (e3,none) := by
    apply CoreRules.Symbolic.pure_assign (value := u32 (s.line+1)) _ declLine (by decide) rfl
    have addition : evalBinary .add .unsigned (u32 s.line) (u32 1) = .ok (u32 (s.line+1)) := by
      simpa only [u32,BitVec.ofNat_add] using CoreRules.unsigned_add .w32 (BitVec.ofNat 32 s.line) (BitVec.ofNat 32 1)
    simp only [u32] at addition
    simp [e2,e1,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,u32,addition,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have a3 : CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths e3
      (.assign "$rangeStart324" (.lit (u64 1))) = .ok (e4,none) :=
    CoreRules.Symbolic.pure_assign rfl decl324 (by decide) rfl
  have a4 : CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths e4
      (.assign "$rangeEnd325" (.local "count@5214")) = .ok (e5,none) := by
    apply CoreRules.Symbolic.pure_assign (value := u64 count) _ decl325 (by decide) rfl
    simp [e4,e3,e2,e1,e0,inputs,LexState.values,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,Option.toExcept]
  have a5 : CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths e5
      (.assign "j@8779" (.local "$rangeStart324")) = .ok (leadEnv a s count consumed,none) := by
    apply CoreRules.Symbolic.pure_assign (value := u64 1) _ decl8779 (by decide) rfl
    simp [e5,e4,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,Option.toExcept]
  rw [lead_shape]
  exact CoreRules.Symbolic.pure_seq (CoreRules.Symbolic.pure_seq a0 (CoreRules.Symbolic.pure_seq a1 guard))
    (CoreRules.Symbolic.pure_seq (CoreRules.Symbolic.pure_seq a2 a3) (CoreRules.Symbolic.pure_seq a4 a5))

theorem cursor_exec (env : CoreRules.Symbolic.Env) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths
      (("$rangeStart324",u64 1)::env) cursorSetup =
        .ok (("$rangeCursor326",u64 1)::("$rangeStart324",u64 1)::env,none) := by
  rw [cursor_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,scalarKeep,scalar_params,decl320,decl321,decl322,decl323,declLine,decl324,decl325,decl8779,decl327,decl328,decl329,decl330,decl326,decl332,decl333,decl334,decl331,u64,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem loop_prep_exec (a : EntryInput) (s : LexState) (count consumed i : Nat) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths
      (loopEnv a s count consumed i) loopPrep =
        .ok (("j@8779",u64 i)::loopEnv a s count consumed i,none) := by
  rw [loop_prep_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,loopEnv,scalarKeep,scalar_params,decl320,decl321,decl322,decl323,declLine,decl324,decl325,decl8779,decl327,decl328,decl329,decl330,decl326,decl332,decl333,decl334,decl331,u64,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem args_exec (a : EntryInput) (s : LexState) (count consumed i : Nat) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths
      (loopEnv a s count consumed i) args =
        .ok ([("$callArgument329",u64 a.n),("$callArgument328",u64 a.n),("$callArgument327",u32 8)] ++
          loopEnv a s count consumed i,none) := by
  rw [args_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,loopEnv,inputs,LexState.values,
    scalarKeep,scalar_params,decl320,decl321,decl322,decl323,declLine,decl324,decl325,decl8779,decl327,decl328,decl329,decl330,decl326,decl332,decl333,decl334,decl331,u64,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,
    Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem col_exec (env : CoreRules.Symbolic.Env) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths env argCol =
      .ok (("$callArgument330",u64 1)::env,none) := by
  rw [col_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,scalarKeep,scalar_params,decl320,decl321,decl322,decl323,declLine,decl324,decl325,decl8779,decl327,decl328,decl329,decl330,decl326,decl332,decl333,decl334,decl331,u64,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem increment_exec (env : CoreRules.Symbolic.Env) (i : Nat) (bound : i ≤ 5793) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths
      (("$rangeCursor326",u64 i)::env) increment =
        .ok (("$rangeCursor326",u64 (i+1))::("$rangeCursor326",u64 i)::env,none) := by
  have guard : CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths
      (("$rangeCursor326",u64 i)::env)
      (.guard (.safe .add .unsigned (.local "$rangeCursor326") (.lit (u64 1)) 0 9007199254740991)
        ⟨"lexer.lsr",322,5,[]⟩ "E_OVERFLOW") = .ok (("$rangeCursor326",u64 i)::env,none) := by
    apply CoreRules.Symbolic.pure_guard
    have safe := CoreRules.safe_size_add i 1 (by omega)
    simp [CoreRules.Symbolic.eval,CoreRules.Symbolic.read,u64,safe,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have assigned : CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths
      (("$rangeCursor326",u64 i)::env)
      (.assign "$rangeCursor326" (.binary .add .unsigned (.local "$rangeCursor326") (.lit (u64 1)))) =
        .ok (("$rangeCursor326",u64 (i+1))::("$rangeCursor326",u64 i)::env,none) := by
    apply CoreRules.Symbolic.pure_assign (value := u64 (i+1)) _ decl326 (by decide) rfl
    have addition : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
      simpa only [u64,BitVec.ofNat_add] using CoreRules.unsigned_add .w64 (BitVec.ofNat 64 i) (BitVec.ofNat 64 1)
    simp only [u64] at addition
    simp [CoreRules.Symbolic.eval,CoreRules.Symbolic.read,u64,addition,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rw [increment_shape]
  exact CoreRules.Symbolic.pure_seq guard assigned

theorem kind_exec (env : CoreRules.Symbolic.Env) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths env eofKind =
      .ok (("$callArgument331",u32 9)::env,none) := by
  rw [kind_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,scalarKeep,scalar_params,decl320,decl321,decl322,decl323,declLine,decl324,decl325,decl8779,decl327,decl328,decl329,decl330,decl326,decl332,decl333,decl334,decl331,u32,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem last_args_exec (a : EntryInput) (s : LexState) (count consumed : Nat) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths
      (("$callArgument331",u32 9)::inputs a s count consumed) lastArgs =
        .ok ([("$callArgument333",u64 a.n),("$callArgument332",u64 a.n),("$callArgument331",u32 9)] ++
          inputs a s count consumed,none) := by
  rw [last_args_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,inputs,LexState.values,
    scalarKeep,scalar_params,decl320,decl321,decl322,decl323,declLine,decl324,decl325,decl8779,decl327,decl328,decl329,decl330,decl326,decl332,decl333,decl334,decl331,u64,u32,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,
    Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem last_col_exec (env : CoreRules.Symbolic.Env) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals scalarKeep CoreRules.Symbolic.noLengths env lastCol =
      .ok (("$callArgument334",u64 1)::env,none) := by
  rw [last_col_shape]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,scalarKeep,scalar_params,decl320,decl321,decl322,decl323,declLine,decl324,decl325,decl8779,decl327,decl328,decl329,decl330,decl326,decl332,decl333,decl334,decl331,u64,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
