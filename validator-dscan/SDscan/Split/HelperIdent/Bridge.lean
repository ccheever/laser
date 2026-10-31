import SDscan.Split.HelperIdent.GateZero

/-! [inferred] Actual caller fragments compose without inspecting machine
state representations. Each appended fragment consumes the remaining source
execution and retains its one target path.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compose exact execution witnesses.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure Bridge (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (left right rest : List Instr) : Prop where
  split : code = left++rest
  sourceTail : Tail run rest (Word.execute left source)
  sourceLocated : Word.Located SShape.shapedImage left source
  targetLocated : Word.Located localImage right target
  targetSafe : Word.Safe right target

 theorem Bridge.append (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (left right middle nextLeft nextRight rest : List Instr)
    (first : Bridge run code source target left right middle)
    (second : Bridge run middle (Word.execute left source) (Word.execute right target) nextLeft nextRight rest) :
    Bridge run code source target (left++nextLeft) (right++nextRight) rest := by
  refine ⟨?_,?_,(Word.located_append _ _ _ _).mpr ⟨first.sourceLocated,second.sourceLocated⟩,
    (Word.located_append _ _ _ _).mpr ⟨first.targetLocated,second.targetLocated⟩,
    (Word.safe_append _ _ _).mpr ⟨first.targetSafe,second.targetSafe⟩⟩
  · rw [first.split,second.split,List.append_assoc]
  · simpa only [Word.execute_append] using second.sourceTail

 theorem Bridge.finish (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (left right rest : List Instr) (bridge : Bridge run code source target left right rest)
    (point : Nat) (join : point ∈ [2195,2245])
    (pair : Pair run point (Word.execute left source) (Word.execute right target))
    (positive : 0 < left.length) : GateTransferResult run code source target left right rest point := by
  refine ⟨bridge.split,bridge.sourceTail,bridge.sourceLocated,bridge.targetLocated,bridge.targetSafe,pair,join,?_⟩
  rw [bridge.split,List.length_append]
  omega

#print axioms Bridge.append
end SDscan.Split.HelperIdent.Contextual
