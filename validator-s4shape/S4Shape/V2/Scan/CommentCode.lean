import S4Shape.V2.Scan.Whitespace
import S4Shape.V2.IdentReadExec
import S4Shape.V2.Scan.LiteralControl

/-!
[inferred] Evaluate the literal comment prefix with the existing checked at
call model. This is a single quoted-function instance, not an optimizer check.
-- @ref LLP 0002.003#118-s4-the-route — lockstep replay of the actual comment route.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

open S4Shape.V2.IdentProof

def commentReadonly : List Name := LaserFragment.fn_934.params.flatMap paramNames ++ ["i@1393"]

def commentSite : Site := ⟨"lexer.lsr",68,19,[]⟩

def commentCode : Stmt := match afterWhite with
  | .seq first _ => first | _ => .skip

def commentPrep : Stmt := match commentCode with
  | .ite prep _ _ _ => prep | _ => .skip

def commentLook : Stmt := match commentPrep with
  | .seq _ (.seq _ (.seq _ last)) => last | _ => .skip

def commentArm : Stmt := match commentLook with
  | .ite _ _ yes _ => yes | _ => .skip

theorem comment_shape : commentCode =
    .ite commentPrep (.local "$shortCircuitResult18") .breakLoop .skip := rfl

theorem comment_look_shape : commentLook = .ite .skip
    (.binary .eq .unsigned (.local "c@1484") (.lit (u8 47))) commentArm .skip := rfl

theorem comment_prep_shape : commentPrep = .seq (.seq .skip .skip)
    (.seq .skip (.seq (.assign "$shortCircuitResult18"
      (.binary .eq .unsigned (.local "c@1484") (.lit (u8 47)))) commentLook)) := rfl

theorem comment_arm_shape : commentArm =
    .seq (.seq (.seq .skip .skip)
      (.seq (.guard (.safe .add .unsigned (.local "i@1393") (.lit (u64 1)) 0 9007199254740991)
        ⟨"lexer.lsr",68,25,[]⟩ "E_OVERFLOW") .skip))
      (.seq (.seq (.call ["$callResult22"] "at" [.buffer "b",
        .value (.binary .add .unsigned (.local "i@1393") (.lit (u64 1)))] commentSite) .skip)
        (.seq .skip (.assign "$shortCircuitResult18"
          (.binary .eq .unsigned (.local "$callResult22") (.lit (u8 47)))))) := rfl

def commentEnv (cursor : Nat) : Hoare.Symbolic.Env :=
  [("$shortCircuitResult18",.bool true),("$callResult22",u8 47),
    ("$shortCircuitResult18",.bool true)] ++ literalReadEnv cursor 47

noncomputable def commentAtom (a : EntryInput) (m : Mem) :=
  rangeReadAtom shapeScan.locals commentReadonly a m
    "i@1393" "$callResult22" commentSite (byteFetch "b" a.source (a.n+64) m)

noncomputable def commentExec (a : EntryInput) (m : Mem) (env : Hoare.Symbolic.Env) (stmt : Stmt) :=
  execControl (commentAtom a m) shapeScan.locals commentReadonly
    (Scan.sourceLengths a) env stmt

def commentArguments : Stmt := .seq (.seq .skip .skip)
  (.seq (.guard (.safe .add .unsigned (.local "i@1393") (.lit (u64 1)) 0 9007199254740991)
    ⟨"lexer.lsr",68,25,[]⟩ "E_OVERFLOW") .skip)

def commentCall : Stmt := .call ["$callResult22"] "at" [.buffer "b",
  .value (.binary .add .unsigned (.local "i@1393") (.lit (u64 1)))] commentSite

def commentComparison : Stmt := .seq .skip (.assign "$shortCircuitResult18"
  (.binary .eq .unsigned (.local "$callResult22") (.lit (u8 47))))

theorem comment_arm_parts : commentArm = .seq commentArguments
    (.seq (.seq commentCall .skip) commentComparison) := rfl

theorem comment_arguments_exec (a : EntryInput) (m : Mem) (cursor : Nat)
    (bound : cursor+1 ≤ 9007199254740991) :
    commentExec a m (("$shortCircuitResult18",.bool true)::literalReadEnv cursor 47) commentArguments =
      .ok (("$shortCircuitResult18",.bool true)::literalReadEnv cursor 47,.normal) := by
  have guardEval : Hoare.Symbolic.eval (("$shortCircuitResult18",.bool true)::literalReadEnv cursor 47)
      (Scan.sourceLengths a)
      (.safe .add .unsigned (.local "i@1393") (.lit (u64 1)) 0 9007199254740991) = .ok (.bool true) := by
    simpa [Hoare.Symbolic.eval,Hoare.Symbolic.read,List.find?,literalReadEnv,u64,Except.map,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure] using
      congrArg (fun x => x.map Value.bool) (safe_size_add cursor 1 bound)
  unfold commentExec
  rw [commentArguments]
  apply LiteralControl.seq_normal (LiteralControl.seq_normal rfl rfl)
  exact LiteralControl.seq_normal (LiteralControl.guard_true guardEval) rfl

theorem comment_call_exec (a : EntryInput) (m : Mem) (cursor : Nat)
    (hn : a.n ≤ 16777214) (inside : cursor < a.n)
    (look : m (a.source+BitVec.ofNat 64 (cursor+1)) = 47) :
    commentExec a m (("$shortCircuitResult18",.bool true)::literalReadEnv cursor 47) commentCall =
      .ok (("$callResult22",u8 47)::("$shortCircuitResult18",.bool true)::literalReadEnv cursor 47,.normal) := by
  classical
  have cursor64 : cursor < 2^64 := by omega
  have next64 : cursor+1 < 2^64 := by omega
  have nextBound : cursor+1 < a.n+64 := by omega
  have next : nextIndex (BitVec.ofNat 64 cursor) = cursor+1 := by
    simp [nextIndex,BitVec.toNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt cursor64,Nat.mod_eq_of_lt next64]
  have decl : shapeScan.locals.find? (fun d => d.name == "$callResult22") =
      some ⟨"$callResult22",.int .w8 .unsigned .machine,"$callResult22"⟩ := rfl
  simp [commentExec,commentCall,execControl,commentAtom,rangeReadAtom,commentReadonly,commentSite,
    literalReadEnv,Scan.scan_params,Hoare.Symbolic.read,List.find?,decl,
    next,byteAt,nextBound,look,u64,u8,Width.bits,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem comment_comparison_exec (a : EntryInput) (m : Mem) (cursor : Nat) :
    commentExec a m (("$callResult22",u8 47)::("$shortCircuitResult18",.bool true)::literalReadEnv cursor 47)
      commentComparison = .ok (commentEnv cursor,.normal) := by
  have decl : shapeScan.locals.find? (fun d => d.name == "$shortCircuitResult18") =
      some ⟨"$shortCircuitResult18",.bool,"$shortCircuitResult18"⟩ := rfl
  simp [commentExec,commentComparison,execControl,commentEnv,commentReadonly,literalReadEnv,
    Scan.scan_params,Hoare.Symbolic.eval,Hoare.Symbolic.read,List.find?,decl,
    u8,Ty.accepts,unsigned_eq,Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

/-- The call model is discharged by range_read_exec_sound against actual at execution. -/
theorem comment_arm_exec (a : EntryInput) (m : Mem) (cursor : Nat)
    (hn : a.n ≤ 16777214) (inside : cursor < a.n)
    (look : m (a.source+BitVec.ofNat 64 (cursor+1)) = 47) :
    commentExec a m (("$shortCircuitResult18",.bool true)::literalReadEnv cursor 47) commentArm =
      .ok (commentEnv cursor,.normal) := by
  rw [comment_arm_parts]
  apply LiteralControl.seq_normal (comment_arguments_exec a m cursor (by omega))
  exact LiteralControl.seq_normal (LiteralControl.seq_normal (comment_call_exec a m cursor hn inside look) rfl)
    (comment_comparison_exec a m cursor)

#print axioms comment_call_exec
#print axioms comment_arm_exec
end S4Shape.V2.ScanProgress
