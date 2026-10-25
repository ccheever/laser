import Validator.Showcase.LexerCore.RootSnapshot.ManualCode
import Validator.Showcase.LexerCore.RootSnapshot.ManualModel
import Validator.Showcase.LexerCore.RootSnapshot.Equation

/-! [inferred] Kernel-checked execution of the explicit recovery newline stores.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — every frozen packed arithmetic guard remains checked.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic Structural
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def manualAfter (count st en line packed : Nat) : Env :=
  let col := packed/256+en-st
  let v := Value.bits .w32 (BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 6)
  [("s@5117.ntok",u64 (count+1)),("$assignmentRhs161",u64 1),("$compoundPlace160",u64 count),
   ("$assignmentRhs159",v),("$rhs158",u32 6),("$lhs157",u32 (256*col)),("$rhs156",u64 8),
   ("$lhs155",u32 col),("$rhs154",u32 st),("$lhs153",u32 (packed/256+en)),("$rhs152",u32 en),
   ("$lhs151",u32 (packed/256)),("$rhs150",u64 8),("$lhs149",u32 packed),("$index148",u64 count),
   ("$assignmentRhs147",u32 line),("$index146",u64 count),("$assignmentRhs145",u32 en),("$index144",u64 count),
   ("$assignmentRhs143",u32 en),("$index142",u64 count),("last@6248.col_kind",u32 packed),("last@6248.line",u32 line),
   ("last@6248.end",u32 en),("last@6248.start",u32 st),("$initializer141",u32 packed),("$initializer140",u32 line),
   ("$initializer139",u32 en),("$initializer138",u32 st),("$loadField137",u32 packed),("$loadField136",u32 line),
   ("$loadField135",u32 en),("$loadField134",u32 st),("$index133",u64 (count-1)),("$rhs132",u64 1),
   ("$lhs131",u64 count),("s@5117.ntok",u64 count)]

theorem manual_exec (a : EntryInput) (model : State) (count st en line packed : Nat)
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
    execTracked (readStoreAtom (Simple.tokenLookup a) LaserFragment.fn_935.locals manualKeep (Simple.tokenLengths a))
      LaserFragment.fn_935.locals manualKeep (Simple.tokenLengths a) ([("s@5117.ntok",u64 count)],model) manualCode =
      .ok ((manualAfter count st en line packed,manualModel a model count (tokenFields st en line packed)),none) := by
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
    tokenLayout,LaserFragment.fn_935,manualKeep,keep,stateKeep,LexState.names,sym_read_cons,
    Symbolic.eval,Symbolic.read,List.find?,Simple.tokenField,Ty.accepts,Ty.read,Ty.bytes,u64,Value.asNat,Value.asBool,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Check.site,recordAccess,initializedRange,
    show (Width.w64 == Width.w64) = true from rfl,show (Width.w32 == Width.w32) = true from rfl,
    BEq.beq,instBEqWidth.beq,instBEqSignedness.beq,Signedness.ctorIdx,Width.bits,BitVec.setWidth_eq,unsigned_lt,Nat.mod_eq_of_lt countBound,Nat.mod_eq_of_lt lastBound,
    Nat.mod_eq_of_lt (show a.tokenCapacity < 2^64 by omega),
    capacity,lastInside,subSafe,addSafe,subCount,addCount,unsigned_sub,unsigned_add,
    ofNat64_sub count 1 countBound (by omega),← BitVec.ofNat_add,ofNat32_sub (packed/256+en) st (by omega) (by omega),i0,i4,i8,i12,readStart,readEnd,readLine,readPacked,
    unsigned_shr8,safe_shr8,shifted,add32Safe,sub32Safe,add32,sub32,shiftSafe,unsigned_shl8,shift8_ofNat32,
    unsigned_or32,Value.asInt,integer,packedNat,packLo,packHi,manualModel,manualRead,Simple.storeToken,recoveredToken,column,
    manualAfter,u32,tokenFields,show (Signedness.unsigned == Signedness.signed) = false from rfl,
    show (Signedness.signed == Signedness.signed) = true from rfl,show Value.asInt .signed (.bits .w64 (BitVec.ofNat 64 8)) = .ok 8 from rfl] <;>
      (first | omega | rfl | constructor <;> first | rfl | omega)

#print axioms manual_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
