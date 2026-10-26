import S4Shape.V2.RootJoint.DeclarationCode
import Validator.Showcase.LexerCore.RootSnapshot.ManualModel
import Validator.Showcase.LexerCore.RootSnapshot.Equation

/-! [inferred] Kernel-checked execution of the explicit recovery newline stores.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — every frozen packed arithmetic guard remains checked.
-/
namespace S4Shape.V2.RootJoint.SnapshotCopy.Declaration
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open RootSplit RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def manualCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.seq
          (Stmt.skip)
          (Stmt.seq
            (Stmt.skip)
            (Stmt.guard
              (Expr.safe
                (BinOp.sub)
                (Signedness.unsigned)
                (Expr.local "s@5117.ntok")
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000001#64))
                0
                9007199254740991)
              { file := "lexer.lsr", line := 232, column := 25, inlineFrames := [] }
              "E_OVERFLOW")))
        (Stmt.seq
          (Stmt.seq
            (Stmt.skip)
            (Stmt.guard
              (Expr.binary
                (BinOp.lt)
                (Signedness.unsigned)
                (Expr.binary
                  (BinOp.sub)
                  (Signedness.unsigned)
                  (Expr.local "s@5117.ntok")
                  (Expr.lit
                    (Value.bits
                      (Width.w64)
                      0x0000000000000001#64)))
                (Expr.len "toks"))
              { file := "lexer.lsr", line := 232, column := 20, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.load
              "$loadField134"
              "toks"
              (Expr.binary
                (BinOp.sub)
                (Signedness.unsigned)
                (Expr.local "s@5117.ntok")
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000001#64)))
              "start"
              (Check.guard
                { file := "lexer.lsr", line := 232, column := 20, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.load
              "$loadField135"
              "toks"
              (Expr.binary
                (BinOp.sub)
                (Signedness.unsigned)
                (Expr.local "s@5117.ntok")
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000001#64)))
              "end"
              (Check.guard
                { file := "lexer.lsr", line := 232, column := 20, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE")))))
      (Stmt.seq
        (Stmt.seq
          (Stmt.load
            "$loadField136"
            "toks"
            (Expr.binary
              (BinOp.sub)
              (Signedness.unsigned)
              (Expr.local "s@5117.ntok")
              (Expr.lit
                (Value.bits
                  (Width.w64)
                  0x0000000000000001#64)))
            "line"
            (Check.guard
              { file := "lexer.lsr", line := 232, column := 20, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.load
              "$loadField137"
              "toks"
              (Expr.binary
                (BinOp.sub)
                (Signedness.unsigned)
                (Expr.local "s@5117.ntok")
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000001#64)))
              "col_kind"
              (Check.guard
                { file := "lexer.lsr", line := 232, column := 20, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.skip)))
        (Stmt.seq
          (Stmt.seq
            (Stmt.skip)
            (Stmt.skip))
          (Stmt.seq
            (Stmt.skip)
            (Stmt.assign
              "last@6248.start"
              (Expr.local "$loadField134"))))))
    (Stmt.seq
      (Stmt.seq
        (Stmt.seq
          (Stmt.assign
            "last@6248.end"
            (Expr.local "$loadField135"))
          (Stmt.seq
            (Stmt.assign
              "last@6248.line"
              (Expr.local "$loadField136"))
            (Stmt.assign
              "last@6248.col_kind"
              (Expr.local "$loadField137"))))
        (Stmt.seq
          (Stmt.seq
            (Stmt.skip)
            (Stmt.guard
              (Expr.binary
                (BinOp.lt)
                (Signedness.unsigned)
                (Expr.local "s@5117.ntok")
                (Expr.len "toks"))
              { file := "lexer.lsr", line := 233, column := 9, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.checkAccess
              "toks"
              (Expr.local "s@5117.ntok")
              ["start"]
              true
              (Check.guard
                { file := "lexer.lsr", line := 233, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.skip))))
      (Stmt.seq
        (Stmt.seq
          (Stmt.seq
            (Stmt.store
              "toks"
              (Expr.local "s@5117.ntok")
              "start"
              (Expr.local "last@6248.end")
              (Check.guard
                { file := "lexer.lsr", line := 233, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.skip))
          (Stmt.seq
            (Stmt.guard
              (Expr.binary
                (BinOp.lt)
                (Signedness.unsigned)
                (Expr.local "s@5117.ntok")
                (Expr.len "toks"))
              { file := "lexer.lsr", line := 234, column := 9, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE")
            (Stmt.checkAccess
              "toks"
              (Expr.local "s@5117.ntok")
              ["end"]
              true
              (Check.guard
                { file := "lexer.lsr", line := 234, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))))
        (Stmt.seq
          (Stmt.seq
            (Stmt.skip)
            (Stmt.store
              "toks"
              (Expr.local "s@5117.ntok")
              "end"
              (Expr.local "last@6248.end")
              (Check.guard
                { file := "lexer.lsr", line := 234, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE")))
          (Stmt.seq
            (Stmt.skip)
            (Stmt.guard
              (Expr.binary
                (BinOp.lt)
                (Signedness.unsigned)
                (Expr.local "s@5117.ntok")
                (Expr.len "toks"))
              { file := "lexer.lsr", line := 235, column := 9, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))))))
  (Stmt.seq
    (Stmt.seq
      (Stmt.seq
        (Stmt.seq
          (Stmt.checkAccess
            "toks"
            (Expr.local "s@5117.ntok")
            ["line"]
            true
            (Check.guard
              { file := "lexer.lsr", line := 235, column := 9, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.skip)
            (Stmt.store
              "toks"
              (Expr.local "s@5117.ntok")
              "line"
              (Expr.local "last@6248.line")
              (Check.guard
                { file := "lexer.lsr", line := 235, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))))
        (Stmt.seq
          (Stmt.seq
            (Stmt.skip)
            (Stmt.guard
              (Expr.binary
                (BinOp.lt)
                (Signedness.unsigned)
                (Expr.local "s@5117.ntok")
                (Expr.len "toks"))
              { file := "lexer.lsr", line := 236, column := 9, inlineFrames := [] }
              "E_INDEX_OUT_OF_RANGE"))
          (Stmt.seq
            (Stmt.checkAccess
              "toks"
              (Expr.local "s@5117.ntok")
              ["col_kind"]
              true
              (Check.guard
                { file := "lexer.lsr", line := 236, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))
            (Stmt.skip))))
      (Stmt.seq
        (Stmt.seq
          (Stmt.skip)
          (Stmt.seq
            (Stmt.guard
              (Expr.inRange
                (Signedness.signed)
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000008#64))
                0
                31)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.guard
              (Expr.safe
                (BinOp.shr)
                (Signedness.unsigned)
                (Expr.local "last@6248.col_kind")
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000008#64))
                0
                4294967295)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW")))
        (Stmt.seq
          (Stmt.seq
            (Stmt.skip)
            (Stmt.skip))
          (Stmt.seq
            (Stmt.guard
              (Expr.safe
                (BinOp.add)
                (Signedness.unsigned)
                (Expr.binary
                  (BinOp.shr)
                  (Signedness.unsigned)
                  (Expr.local "last@6248.col_kind")
                  (Expr.lit
                    (Value.bits
                      (Width.w64)
                      0x0000000000000008#64)))
                (Expr.local "last@6248.end")
                0
                4294967295)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.skip)))))
    (Stmt.seq
      (Stmt.seq
        (Stmt.seq
          (Stmt.skip)
          (Stmt.seq
            (Stmt.guard
              (Expr.safe
                (BinOp.sub)
                (Signedness.unsigned)
                (Expr.binary
                  (BinOp.add)
                  (Signedness.unsigned)
                  (Expr.binary
                    (BinOp.shr)
                    (Signedness.unsigned)
                    (Expr.local "last@6248.col_kind")
                    (Expr.lit
                      (Value.bits
                        (Width.w64)
                        0x0000000000000008#64)))
                  (Expr.local "last@6248.end"))
                (Expr.local "last@6248.start")
                0
                4294967295)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.skip)))
        (Stmt.seq
          (Stmt.seq
            (Stmt.skip)
            (Stmt.guard
              (Expr.inRange
                (Signedness.signed)
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000008#64))
                0
                31)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW"))
          (Stmt.seq
            (Stmt.guard
              (Expr.safe
                (BinOp.shl)
                (Signedness.unsigned)
                (Expr.binary
                  (BinOp.sub)
                  (Signedness.unsigned)
                  (Expr.binary
                    (BinOp.add)
                    (Signedness.unsigned)
                    (Expr.binary
                      (BinOp.shr)
                      (Signedness.unsigned)
                      (Expr.local "last@6248.col_kind")
                      (Expr.lit
                        (Value.bits
                          (Width.w64)
                          0x0000000000000008#64)))
                    (Expr.local "last@6248.end"))
                  (Expr.local "last@6248.start"))
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000008#64))
                0
                4294967295)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.skip))))
      (Stmt.seq
        (Stmt.seq
          (Stmt.seq
            (Stmt.skip)
            (Stmt.guard
              (Expr.inRange
                (Signedness.unsigned)
                (Expr.binary
                  (BinOp.or)
                  (Signedness.unsigned)
                  (Expr.binary
                    (BinOp.shl)
                    (Signedness.unsigned)
                    (Expr.binary
                      (BinOp.sub)
                      (Signedness.unsigned)
                      (Expr.binary
                        (BinOp.add)
                        (Signedness.unsigned)
                        (Expr.binary
                          (BinOp.shr)
                          (Signedness.unsigned)
                          (Expr.local "last@6248.col_kind")
                          (Expr.lit
                            (Value.bits
                              (Width.w64)
                              0x0000000000000008#64)))
                        (Expr.local "last@6248.end"))
                      (Expr.local "last@6248.start"))
                    (Expr.lit
                      (Value.bits
                        (Width.w64)
                        0x0000000000000008#64)))
                  (Expr.lit
                    (Value.bits (Width.w32) 0x00000006#32)))
                0
                4294967295)
              { file := "lexer.lsr", line := 236, column := 33, inlineFrames := [] }
              "E_OVERFLOW"))
          (Stmt.seq
            (Stmt.skip)
            (Stmt.store
              "toks"
              (Expr.local "s@5117.ntok")
              "col_kind"
              (Expr.binary
                (BinOp.or)
                (Signedness.unsigned)
                (Expr.binary
                  (BinOp.shl)
                  (Signedness.unsigned)
                  (Expr.binary
                    (BinOp.sub)
                    (Signedness.unsigned)
                    (Expr.binary
                      (BinOp.add)
                      (Signedness.unsigned)
                      (Expr.binary
                        (BinOp.shr)
                        (Signedness.unsigned)
                        (Expr.local "last@6248.col_kind")
                        (Expr.lit
                          (Value.bits
                            (Width.w64)
                            0x0000000000000008#64)))
                      (Expr.local "last@6248.end"))
                    (Expr.local "last@6248.start"))
                  (Expr.lit
                    (Value.bits
                      (Width.w64)
                      0x0000000000000008#64)))
                (Expr.lit
                  (Value.bits (Width.w32) 0x00000006#32)))
              (Check.guard
                { file := "lexer.lsr", line := 236, column := 9, inlineFrames := [] }
                "E_INDEX_OUT_OF_RANGE"))))
        (Stmt.seq
          (Stmt.seq
            (Stmt.skip)
            (Stmt.skip))
          (Stmt.seq
            (Stmt.guard
              (Expr.safe
                (BinOp.add)
                (Signedness.unsigned)
                (Expr.local "s@5117.ntok")
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000001#64))
                0
                9007199254740991)
              { file := "lexer.lsr", line := 237, column := 9, inlineFrames := [] }
              "E_OVERFLOW")
            (Stmt.assign
              "s@5117.ntok"
              (Expr.binary
                (BinOp.add)
                (Signedness.unsigned)
                (Expr.local "s@5117.ntok")
                (Expr.lit
                  (Value.bits
                    (Width.w64)
                    0x0000000000000001#64)))))))))

theorem manual_code : manual = manualCode := rfl

def manualNames : List Name := ["$loadField134", "$loadField135", "$loadField136", "$loadField137", "last@6248.start", "last@6248.end", "last@6248.line", "last@6248.col_kind", "s@5117.ntok"]
def manualOut (count st en line packed : Nat) : Symbolic.Env :=
  (Snapshot.manualAfter count st en line packed).filter (fun nv => nv.1 ∈ manualNames)

@[simp] private theorem decl_loadField134 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField134")) = some ⟨"$loadField134",.int .w32 .unsigned .machine,"$loadField134"⟩ := rfl
@[simp] private theorem decl_loadField135 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField135")) = some ⟨"$loadField135",.int .w32 .unsigned .machine,"$loadField135"⟩ := rfl
@[simp] private theorem decl_loadField136 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField136")) = some ⟨"$loadField136",.int .w32 .unsigned .machine,"$loadField136"⟩ := rfl
@[simp] private theorem decl_loadField137 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField137")) = some ⟨"$loadField137",.int .w32 .unsigned .machine,"$loadField137"⟩ := rfl
@[simp] private theorem decl_last_6248_start : shapeRoot.locals.find? (fun d => decide (d.name = "last@6248.start")) = some ⟨"last@6248.start",.int .w32 .unsigned .machine,"last@6248"⟩ := rfl
@[simp] private theorem decl_last_6248_end : shapeRoot.locals.find? (fun d => decide (d.name = "last@6248.end")) = some ⟨"last@6248.end",.int .w32 .unsigned .machine,"last@6248"⟩ := rfl
@[simp] private theorem decl_last_6248_line : shapeRoot.locals.find? (fun d => decide (d.name = "last@6248.line")) = some ⟨"last@6248.line",.int .w32 .unsigned .machine,"last@6248"⟩ := rfl
@[simp] private theorem decl_last_6248_col_kind : shapeRoot.locals.find? (fun d => decide (d.name = "last@6248.col_kind")) = some ⟨"last@6248.col_kind",.int .w32 .unsigned .machine,"last@6248"⟩ := rfl
@[simp] private theorem decl_s_5117_ntok : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.ntok")) = some ⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩ := rfl

theorem manual_exec (a : EntryInput) (model : Showcase.FragmentV1.State) (count st en line packed : Nat)
    (hn : a.n ≤ 16777214) (positive : 0 < count) (capacity : count < a.tokenCapacity)
    (cap : a.tokenCapacity < 9007199254740992)
    (ordered : st ≤ en) (endBound : en ≤ a.n) (lineBound : line ≤ a.n+1)
    (packedBound : packed < 2^32) (colPositive : 1 ≤ packed/256)
    (colBound : packed/256+en-st ≤ a.n+1)
    (initialized : ∀ off ∈ [0,4,8,12], initializedRange model (Simple.tokenAddress a (count-1) off) 4 = true)
    (readStart : (Simple.tokenField "start" 0).ty.read model.mem (Simple.tokenAddress a (count-1) 0) = .bits .w32 (BitVec.ofNat 32 st))
    (readEnd : (Simple.tokenField "end" 4).ty.read model.mem (Simple.tokenAddress a (count-1) 4) = .bits .w32 (BitVec.ofNat 32 en))
    (readLine : (Simple.tokenField "line" 8).ty.read model.mem (Simple.tokenAddress a (count-1) 8) = .bits .w32 (BitVec.ofNat 32 line))
    (readPacked : (Simple.tokenField "col_kind" 12).ty.read model.mem (Simple.tokenAddress a (count-1) 12) = .bits .w32 (BitVec.ofNat 32 packed)) :
    execTracked (readStoreAtom (Simple.tokenLookup a) shapeRoot.locals manualKeep (Simple.tokenLengths a))
      shapeRoot.locals manualKeep (Simple.tokenLengths a) ([("s@5117.ntok",u64 count)],model) manualCode =
      .ok ((manualOut count st en line packed,manualModel a model count (tokenFields st en line packed)),none) := by
  have countBound : count < 2^64 := by omega
  have lastBound : count-1 < 2^64 := by omega
  have lastInside : count-1 < a.tokenCapacity := by omega
  have subSafe := safe_size_sub count 1 (by omega) (by omega)
  have addSafe := safe_size_add count 1 (by omega)
  have add32Safe := safe_u32_add (packed/256) en (by omega)
  have sub32Safe := safe_u32_sub (packed/256+en) st (by omega) (by omega)
  have shiftSafe := safe_shl8 (BitVec.ofNat 32 (packed/256+en-st)) (by
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show packed/256+en-st < 2^32 by omega)]; omega)
  have shifted := shr8_ofNat32 packed packedBound
  have addCount : evalBinary .add .unsigned (u64 count) (u64 1) = .ok (u64 (count+1)) := by
    simp only [u64,unsigned_add,← BitVec.ofNat_add]
  have subCount : evalBinary .sub .unsigned (u64 count) (u64 1) = .ok (u64 (count-1)) := by
    simp only [u64,unsigned_sub,ofNat64_sub count 1 countBound (by omega)]
  have add32 : evalBinary .add .unsigned (.bits .w32 (BitVec.ofNat 32 (packed/256))) (.bits .w32 (BitVec.ofNat 32 en)) =
      .ok (.bits .w32 (BitVec.ofNat 32 (packed/256+en))) := by simp only [unsigned_add,← BitVec.ofNat_add]
  have sub32 : evalBinary .sub .unsigned (.bits .w32 (BitVec.ofNat 32 (packed/256+en))) (.bits .w32 (BitVec.ofNat 32 st)) =
      .ok (.bits .w32 (BitVec.ofNat 32 (packed/256+en-st))) := by
    simp only [unsigned_sub,ofNat32_sub (packed/256+en) st (by omega) (by omega)]
  have packedNat := packed32_toNat (packed/256+en-st) 6 (by omega) (by omega)
  have packLo : (0 : Int) ≤ 256*(packed/256+en-st : Nat)+6 := by omega
  have packHi : (256*(packed/256+en-st : Nat)+6 : Int) ≤ 4294967295 := by omega
  have column : newlineColumn (tokenFields st en line packed) = packed/256+en-st := by
    simp [newlineColumn,tokenFields,Nat.mod_eq_of_lt packedBound,
      Nat.mod_eq_of_lt (show en < 2^32 by omega),Nat.mod_eq_of_lt (show st < 2^32 by omega)]
  dsimp only [tokenFields] at column
  have i0 := initialized 0 (by simp)
  have i4 := initialized 4 (by simp)
  have i8 := initialized 8 (by simp)
  have i12 := initialized 12 (by simp)
  simp only [initializedRange] at i0 i4 i8 i12
  dsimp only [Simple.tokenField,Ty.read,Width.bits] at readStart readEnd readLine readPacked
  simp only [BitVec.setWidth_eq] at readStart readEnd readLine readPacked
  simp only [manualCode]

  repeat' first
  | record_step
  | solve | simp (config := {maxSteps := 2000000}) (disch := omega) [execTracked,readStoreAtom,storeAtom,Simple.tokenLookup,Simple.tokenLengths,
    tokenLayout,manualKeep,keep,stateKeep,LexState.names,sym_read_cons,
    Symbolic.eval,Symbolic.read,List.find?,Simple.tokenField,Ty.accepts,Ty.read,Ty.bytes,u64,Value.asNat,Value.asBool,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Check.site,recordAccess,initializedRange,
    show (Width.w64 == Width.w64) = true from rfl,show (Width.w32 == Width.w32) = true from rfl,
    BEq.beq,instBEqWidth.beq,instBEqSignedness.beq,Signedness.ctorIdx,Width.bits,BitVec.setWidth_eq,unsigned_lt,Nat.mod_eq_of_lt countBound,Nat.mod_eq_of_lt lastBound,
    Nat.mod_eq_of_lt (show a.tokenCapacity < 2^64 by omega),
    capacity,lastInside,subSafe,addSafe,subCount,addCount,unsigned_sub,unsigned_add,
    ofNat64_sub count 1 countBound (by omega),← BitVec.ofNat_add,ofNat32_sub (packed/256+en) st (by omega) (by omega),i0,i4,i8,i12,readStart,readEnd,readLine,readPacked,
    unsigned_shr8,safe_shr8,shifted,add32Safe,sub32Safe,add32,sub32,shiftSafe,unsigned_shl8,shift8_ofNat32,
    unsigned_or32,Value.asInt,integer,packedNat,packLo,packHi,manualModel,manualRead,Simple.storeToken,recoveredToken,column,
    manualOut,Snapshot.manualAfter,manualNames,u32,tokenFields,show (Signedness.unsigned == Signedness.signed) = false from rfl,
    show (Signedness.signed == Signedness.signed) = true from rfl,show Value.asInt .signed (.bits .w64 (BitVec.ofNat 64 8)) = .ok 8 from rfl] <;>
      (first | omega | rfl | constructor <;> first | rfl | omega)

#print axioms manual_exec
end S4Shape.V2.RootJoint.SnapshotCopy.Declaration
