import S4Shape.V2.Scan.CommentCode

/-!
[inferred] Finite literal replay up to the comment break. The capture and token
routing suffixes are skipped by the actual nearest-loop transfer.
-- @ref LLP 0002.003#118-s4-the-route — certify literal comment control prefixes separately.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape.V2.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem comment_read_exec (a : EntryInput) (m : Mem) (cursor : Nat)
    (hn : a.n ≤ 16777214) (inside : cursor < a.n+64) :
    commentExec a m [("i@1393",u64 cursor)] readCode =
      .ok (literalReadEnv cursor (m (a.source+BitVec.ofNat 64 cursor)),.normal) := by
  classical
  have cursor64 : cursor < 2^64 := by omega
  have length64 : a.n+64 < 2^64 := by omega
  have loadDecl : shapeScan.locals.find? (fun d => d.name == "$loadField4") =
      some ⟨"$loadField4",.int .w8 .unsigned .machine,"$loadField4"⟩ := rfl
  have byteDecl : shapeScan.locals.find? (fun d => d.name == "c@1484") =
      some ⟨"c@1484",.int .w8 .unsigned .machine,"c@1484"⟩ := rfl
  rw [read_shape]
  simp [commentExec,commentAtom,rangeReadAtom,commentReadonly,commentSite,
    execControl,controlReadAtom,Hoare.Symbolic.eval,Hoare.Symbolic.read,List.find?,Scan.sourceLengths,
    byteFetch,literalReadEnv,Scan.scan_params,loadDecl,byteDecl,u64,Ty.accepts,show (Width.w8 == Width.w8) = true from rfl,
    Value.asNat,Value.asBool,unsigned_lt,Width.bits,Nat.mod_eq_of_lt,
    inside,cursor64,length64,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem comment_white_exec (a : EntryInput) (m : Mem) (cursor : Nat) :
    commentExec a m (literalReadEnv cursor 47) whiteCode = .ok (literalReadEnv cursor 47,.normal) := by
  have prep : commentExec a m (literalReadEnv cursor 47) whitePrep = .ok (literalReadEnv cursor 47,.normal) := rfl
  have condition : Hoare.Symbolic.eval (literalReadEnv cursor 47) (Scan.sourceLengths a) whiteCondition =
      .ok (.bool false) := rfl
  rw [white_shape]
  exact LiteralControl.ite_select false prep condition rfl

def commentSet : Stmt := .assign "$shortCircuitResult18"
  (.binary .eq .unsigned (.local "c@1484") (.lit (u8 47)))

theorem comment_set_exec (a : EntryInput) (m : Mem) (cursor : Nat) :
    commentExec a m (literalReadEnv cursor 47) commentSet =
      .ok (("$shortCircuitResult18",.bool true)::literalReadEnv cursor 47,.normal) := by
  have decl : shapeScan.locals.find? (fun d => d.name == "$shortCircuitResult18") =
      some ⟨"$shortCircuitResult18",.bool,"$shortCircuitResult18"⟩ := rfl
  simp [commentExec,commentSet,execControl,commentReadonly,Scan.scan_params,literalReadEnv,
    Hoare.Symbolic.eval,Hoare.Symbolic.read,List.find?,decl,u8,Ty.accepts,unsigned_eq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem comment_prep_exec (a : EntryInput) (m : Mem) (cursor : Nat)
    (hn : a.n ≤ 16777214) (inside : cursor < a.n)
    (look : m (a.source+BitVec.ofNat 64 (cursor+1)) = 47) :
    commentExec a m (literalReadEnv cursor 47) commentPrep = .ok (commentEnv cursor,.normal) := by
  have selected : commentExec a m (("$shortCircuitResult18",.bool true)::literalReadEnv cursor 47)
      commentLook = .ok (commentEnv cursor,.normal) := by
    rw [comment_look_shape]
    exact LiteralControl.ite_select true rfl rfl (comment_arm_exec a m cursor hn inside look)
  rw [comment_prep_shape]
  exact LiteralControl.seq_normal (LiteralControl.seq_normal rfl rfl)
    (LiteralControl.seq_normal rfl (LiteralControl.seq_normal (comment_set_exec a m cursor) selected))

theorem comment_branch_exec (a : EntryInput) (m : Mem) (cursor : Nat)
    (hn : a.n ≤ 16777214) (inside : cursor < a.n)
    (look : m (a.source+BitVec.ofNat 64 (cursor+1)) = 47) :
    commentExec a m (literalReadEnv cursor 47) commentCode = .ok (commentEnv cursor,.breakLoop) := by
  rw [comment_shape]
  exact LiteralControl.ite_select true (comment_prep_exec a m cursor hn inside look) rfl rfl

theorem comment_front_exec (a : EntryInput) (m : Mem) (cursor : Nat)
    (hn : a.n ≤ 16777214) (inside : cursor < a.n)
    (slash : m (a.source+BitVec.ofNat 64 cursor) = 47)
    (look : m (a.source+BitVec.ofNat 64 (cursor+1)) = 47) :
    commentExec a m [("i@1393",u64 cursor)] front = .ok (commentEnv cursor,.breakLoop) := by
  have read := comment_read_exec a m cursor hn (by omega)
  rw [slash] at read
  have after : commentExec a m (literalReadEnv cursor 47) afterWhite = .ok (commentEnv cursor,.breakLoop) := by
    have shape : afterWhite = .seq commentCode .skip := rfl
    rw [shape]
    exact LiteralControl.seq_break (comment_branch_exec a m cursor hn inside look)
  rw [front_shape]
  exact LiteralControl.seq_normal read
    (LiteralControl.seq_break (LiteralControl.seq_normal (comment_white_exec a m cursor) after))

#print axioms comment_front_exec
end S4Shape.V2.ScanProgress
