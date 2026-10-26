import S4Shape.V2.RootJoint.SnapshotModel

-- @ref LLP 0002.003#118-s4-the-route — bounded certificate for the literal live-to-saved copy body.
namespace S4Shape.V2.RootJoint.SnapshotCopy
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootMemory RootSplit Snapshot
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def bodyCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.skip)
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "j@6629")
            (Expr.len "saved"))
          { file := "lexer.lsr", line := 245, column := 7, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))
      (Stmt.seq
        (Stmt.checkAccess
          "saved"
          (Expr.local "j@6629")
          ["indent"]
          true
          (Check.guard
            { file := "lexer.lsr", line := 245, column := 7, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))
        (Stmt.skip)))
    (Stmt.seq
      (Stmt.seq
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "j@6629")
            (Expr.len "levels"))
          { file := "lexer.lsr", line := 245, column := 25, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE")
        (Stmt.load
          "$loadField173"
          "levels"
          (Expr.local "j@6629")
          "indent"
          (Check.guard
            { file := "lexer.lsr", line := 245, column := 25, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE")))
      (Stmt.seq
        (Stmt.skip)
        (Stmt.store
          "saved"
          (Expr.local "j@6629")
          "indent"
          (Expr.local "$loadField173")
          (Check.guard
            { file := "lexer.lsr", line := 245, column := 7, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE")))))
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.skip)
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "j@6629")
            (Expr.len "saved"))
          { file := "lexer.lsr", line := 246, column := 7, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))
      (Stmt.seq
        (Stmt.checkAccess
          "saved"
          (Expr.local "j@6629")
          ["attributes"]
          true
          (Check.guard
            { file := "lexer.lsr", line := 246, column := 7, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))
        (Stmt.skip)))
    (Stmt.seq
      (Stmt.seq
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "j@6629")
            (Expr.len "levels"))
          { file := "lexer.lsr", line := 246, column := 29, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE")
        (Stmt.load
          "$loadField177"
          "levels"
          (Expr.local "j@6629")
          "attributes"
          (Check.guard
            { file := "lexer.lsr", line := 246, column := 29, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE")))
      (Stmt.seq
        (Stmt.skip)
        (Stmt.seq
          (Stmt.store
            "saved"
            (Expr.local "j@6629")
            "attributes"
            (Expr.local "$loadField177")
            (Check.guard
              { file := "lexer.lsr", line := 246, column := 7, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.guard
              (Expr.safe
                (BinOp.add)
                (Signedness.unsigned)
                (Expr.local "$rangeCursor170")
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000001#64))
                0
                9007199254740991)
              { file := "lexer.lsr", line := 244, column := 5, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.assign
              "$rangeCursor170"
              (Expr.binary
                (BinOp.add)
                (Signedness.unsigned)
                (Expr.local "$rangeCursor170")
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000001#64)))))))))

theorem body_code : body = bodyCode := rfl

@[simp] private theorem decl173 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField173")) =
  some ⟨"$loadField173",.int .w64 .unsigned .size,"$loadField173"⟩ := rfl
@[simp] private theorem decl177 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField177")) =
  some ⟨"$loadField177",.bool,"$loadField177"⟩ := rfl
@[simp] private theorem decl170 : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeCursor170")) =
  some ⟨"$rangeCursor170",.int .w64 .unsigned .size,"$rangeCursor170"⟩ := rfl

def bodyOut (a : EntryInput) (model : Showcase.FragmentV1.State) (i : Nat) (env : Symbolic.Env) : Symbolic.Env :=
  [("$rangeCursor170",u64 (i+1)),
   ("$loadField177",attrField.ty.read (copyIndent a model i).mem (levelAddress a false i 8)),
   ("$loadField173",indentField.ty.read model.mem (levelAddress a false i 0))] ++ env

theorem body_exec (a : EntryInput) (model : Showcase.FragmentV1.State) (i : Nat) (env : Symbolic.Env)
    (inside : i < 5793) (hj : Symbolic.read env "j@6629" = .ok (u64 i))
    (hi : Symbolic.read env "$rangeCursor170" = .ok (u64 i))
    (initIndent : initializedRange model (levelAddress a false i 0) 8 = true)
    (initAttr : initializedRange (copyIndent a model i) (levelAddress a false i 8) 1 = true) :
    execTracked (readStoreAtom (copyLookup a) shapeRoot.locals Structural.keep copyLengths)
      shapeRoot.locals Structural.keep copyLengths (env,model) body =
      .ok ((bodyOut a model i env,copyModel a model i),none) := by
  have safe := CoreRules.safe_size_add i 1 (by omega)
  have sum : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simp only [u64,CoreRules.unsigned_add]
    rw [← BitVec.ofNat_add]
  dsimp only [u64] at sum
  simp only [copyIndent,indentField,Ty.read,Width.bits,BitVec.setWidth_eq] at initAttr
  rw [body_code]
  simp only [bodyCode]
  repeat' first
  | record_step
  | solve | simp [execTracked,readStoreAtom,storeAtom,copyLookup,levelLookup,levelName,copyLengths,
    bodyOut,copyModel,copyIndent,indentField,attrField,levelLayout,Structural.keep,Structural.sym_read_cons,hj,hi,
    Symbolic.eval,Ty.accepts,Ty.read,Ty.bytes,u64,Value.asNat,Value.asBool,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,Width.bits,Check.site,
    show (Width.w64 == Width.w64) = true from rfl,
    CoreRules.unsigned_lt,Nat.mod_eq_of_lt (show i < 2^64 by omega),inside,initIndent,initAttr,safe,sum] <;>
      (first | rfl | constructor <;> rfl)

#print axioms body_exec
end S4Shape.V2.RootJoint.SnapshotCopy
