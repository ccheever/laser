import Validator.Showcase.LexerLeaf.Scanners.IdentFrame
import Validator.Showcase.FragmentV1Rules.AllocateSteps

/-!
[inferred] Checked fold prefixes bound kernel reduction for all 68 fresh locals.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — small allocation certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def identAllocPrefix (k count : Nat) : List Binding := (identFrame k []).bindings.take count

theorem ident_alloc_prefix_00 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 0).foldl (allocBindingStep k) [] = identAllocPrefix k 0 := rfl

theorem ident_alloc_step_00 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 0) (⟨"start@811",(.int .w64 .unsigned .size),"start@811"⟩,0) = identAllocPrefix k 1 := rfl

theorem ident_alloc_prefix_01 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 1).foldl (allocBindingStep k) [] = identAllocPrefix k 1 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 1 =
    LaserFragment.fn_945.locals.zipIdx.take 0 ++ [(⟨"start@811",(.int .w64 .unsigned .size),"start@811"⟩,0)] from rfl,
    List.foldl_append,ident_alloc_prefix_00]
  exact ident_alloc_step_00 k

theorem ident_alloc_step_01 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 1) (⟨"limit@824",(.int .w64 .unsigned .size),"limit@824"⟩,1) = identAllocPrefix k 2 := rfl

theorem ident_alloc_prefix_02 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 2).foldl (allocBindingStep k) [] = identAllocPrefix k 2 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 2 =
    LaserFragment.fn_945.locals.zipIdx.take 1 ++ [(⟨"limit@824",(.int .w64 .unsigned .size),"limit@824"⟩,1)] from rfl,
    List.foldl_append,ident_alloc_prefix_01]
  exact ident_alloc_step_01 k

theorem ident_alloc_step_02 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 2) (⟨"$initializer0",(.int .w64 .unsigned .size),"$initializer0"⟩,2) = identAllocPrefix k 3 := rfl

theorem ident_alloc_prefix_03 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 3).foldl (allocBindingStep k) [] = identAllocPrefix k 3 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 3 =
    LaserFragment.fn_945.locals.zipIdx.take 2 ++ [(⟨"$initializer0",(.int .w64 .unsigned .size),"$initializer0"⟩,2)] from rfl,
    List.foldl_append,ident_alloc_prefix_02]
  exact ident_alloc_step_02 k

theorem ident_alloc_step_03 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 3) (⟨"i@857",(.int .w64 .unsigned .size),"i@857"⟩,3) = identAllocPrefix k 4 := rfl

theorem ident_alloc_prefix_04 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 4).foldl (allocBindingStep k) [] = identAllocPrefix k 4 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 4 =
    LaserFragment.fn_945.locals.zipIdx.take 3 ++ [(⟨"i@857",(.int .w64 .unsigned .size),"i@857"⟩,3)] from rfl,
    List.foldl_append,ident_alloc_prefix_03]
  exact ident_alloc_step_03 k

theorem ident_alloc_step_04 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 4) (⟨"$lhs1",(.int .w64 .unsigned .size),"$lhs1"⟩,4) = identAllocPrefix k 5 := rfl

theorem ident_alloc_prefix_05 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 5).foldl (allocBindingStep k) [] = identAllocPrefix k 5 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 5 =
    LaserFragment.fn_945.locals.zipIdx.take 4 ++ [(⟨"$lhs1",(.int .w64 .unsigned .size),"$lhs1"⟩,4)] from rfl,
    List.foldl_append,ident_alloc_prefix_04]
  exact ident_alloc_step_04 k

theorem ident_alloc_step_05 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 5) (⟨"$rhs2",(.int .w64 .unsigned .size),"$rhs2"⟩,5) = identAllocPrefix k 6 := rfl

theorem ident_alloc_prefix_06 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 6).foldl (allocBindingStep k) [] = identAllocPrefix k 6 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 6 =
    LaserFragment.fn_945.locals.zipIdx.take 5 ++ [(⟨"$rhs2",(.int .w64 .unsigned .size),"$rhs2"⟩,5)] from rfl,
    List.foldl_append,ident_alloc_prefix_05]
  exact ident_alloc_step_05 k

theorem ident_alloc_step_06 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 6) (⟨"$shortCircuitLeft3",.bool,"$shortCircuitLeft3"⟩,6) = identAllocPrefix k 7 := rfl

theorem ident_alloc_prefix_07 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 7).foldl (allocBindingStep k) [] = identAllocPrefix k 7 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 7 =
    LaserFragment.fn_945.locals.zipIdx.take 6 ++ [(⟨"$shortCircuitLeft3",.bool,"$shortCircuitLeft3"⟩,6)] from rfl,
    List.foldl_append,ident_alloc_prefix_06]
  exact ident_alloc_step_06 k

theorem ident_alloc_step_07 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 7) (⟨"$shortCircuitResult4",.bool,"$shortCircuitResult4"⟩,7) = identAllocPrefix k 8 := rfl

theorem ident_alloc_prefix_08 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 8).foldl (allocBindingStep k) [] = identAllocPrefix k 8 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 8 =
    LaserFragment.fn_945.locals.zipIdx.take 7 ++ [(⟨"$shortCircuitResult4",.bool,"$shortCircuitResult4"⟩,7)] from rfl,
    List.foldl_append,ident_alloc_prefix_07]
  exact ident_alloc_step_07 k

theorem ident_alloc_step_08 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 8) (⟨"$index5",(.int .w64 .unsigned .size),"$index5"⟩,8) = identAllocPrefix k 9 := rfl

theorem ident_alloc_prefix_09 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 9).foldl (allocBindingStep k) [] = identAllocPrefix k 9 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 9 =
    LaserFragment.fn_945.locals.zipIdx.take 8 ++ [(⟨"$index5",(.int .w64 .unsigned .size),"$index5"⟩,8)] from rfl,
    List.foldl_append,ident_alloc_prefix_08]
  exact ident_alloc_step_08 k

theorem ident_alloc_step_09 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 9) (⟨"$loadField6",(.int .w8 .unsigned .machine),"$loadField6"⟩,9) = identAllocPrefix k 10 := rfl

theorem ident_alloc_prefix_10 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 10).foldl (allocBindingStep k) [] = identAllocPrefix k 10 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 10 =
    LaserFragment.fn_945.locals.zipIdx.take 9 ++ [(⟨"$loadField6",(.int .w8 .unsigned .machine),"$loadField6"⟩,9)] from rfl,
    List.foldl_append,ident_alloc_prefix_09]
  exact ident_alloc_step_09 k

theorem ident_alloc_step_10 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 10) (⟨"$eagerPredicateArgument7",(.int .w8 .unsigned .machine),"$eagerPredicateArgument7"⟩,10) = identAllocPrefix k 11 := rfl

theorem ident_alloc_prefix_11 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 11).foldl (allocBindingStep k) [] = identAllocPrefix k 11 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 11 =
    LaserFragment.fn_945.locals.zipIdx.take 10 ++ [(⟨"$eagerPredicateArgument7",(.int .w8 .unsigned .machine),"$eagerPredicateArgument7"⟩,10)] from rfl,
    List.foldl_append,ident_alloc_prefix_10]
  exact ident_alloc_step_10 k

theorem ident_alloc_step_11 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 11) (⟨"$eagerPredicateArgument8",(.int .w8 .unsigned .machine),"$eagerPredicateArgument8"⟩,11) = identAllocPrefix k 12 := rfl

theorem ident_alloc_prefix_12 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 12).foldl (allocBindingStep k) [] = identAllocPrefix k 12 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 12 =
    LaserFragment.fn_945.locals.zipIdx.take 11 ++ [(⟨"$eagerPredicateArgument8",(.int .w8 .unsigned .machine),"$eagerPredicateArgument8"⟩,11)] from rfl,
    List.foldl_append,ident_alloc_prefix_11]
  exact ident_alloc_step_11 k

theorem ident_alloc_step_12 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 12) (⟨"$lhs9",(.int .w8 .unsigned .machine),"$lhs9"⟩,12) = identAllocPrefix k 13 := rfl

theorem ident_alloc_prefix_13 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 13).foldl (allocBindingStep k) [] = identAllocPrefix k 13 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 13 =
    LaserFragment.fn_945.locals.zipIdx.take 12 ++ [(⟨"$lhs9",(.int .w8 .unsigned .machine),"$lhs9"⟩,12)] from rfl,
    List.foldl_append,ident_alloc_prefix_12]
  exact ident_alloc_step_12 k

theorem ident_alloc_step_13 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 13) (⟨"$rhs10",(.int .w8 .unsigned .machine),"$rhs10"⟩,13) = identAllocPrefix k 14 := rfl

theorem ident_alloc_prefix_14 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 14).foldl (allocBindingStep k) [] = identAllocPrefix k 14 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 14 =
    LaserFragment.fn_945.locals.zipIdx.take 13 ++ [(⟨"$rhs10",(.int .w8 .unsigned .machine),"$rhs10"⟩,13)] from rfl,
    List.foldl_append,ident_alloc_prefix_13]
  exact ident_alloc_step_13 k

theorem ident_alloc_step_14 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 14) (⟨"$shortCircuitLeft11",.bool,"$shortCircuitLeft11"⟩,14) = identAllocPrefix k 15 := rfl

theorem ident_alloc_prefix_15 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 15).foldl (allocBindingStep k) [] = identAllocPrefix k 15 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 15 =
    LaserFragment.fn_945.locals.zipIdx.take 14 ++ [(⟨"$shortCircuitLeft11",.bool,"$shortCircuitLeft11"⟩,14)] from rfl,
    List.foldl_append,ident_alloc_prefix_14]
  exact ident_alloc_step_14 k

theorem ident_alloc_step_15 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 15) (⟨"$shortCircuitResult12",.bool,"$shortCircuitResult12"⟩,15) = identAllocPrefix k 16 := rfl

theorem ident_alloc_prefix_16 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 16).foldl (allocBindingStep k) [] = identAllocPrefix k 16 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 16 =
    LaserFragment.fn_945.locals.zipIdx.take 15 ++ [(⟨"$shortCircuitResult12",.bool,"$shortCircuitResult12"⟩,15)] from rfl,
    List.foldl_append,ident_alloc_prefix_15]
  exact ident_alloc_step_15 k

theorem ident_alloc_step_16 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 16) (⟨"$lhs13",(.int .w8 .unsigned .machine),"$lhs13"⟩,16) = identAllocPrefix k 17 := rfl

theorem ident_alloc_prefix_17 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 17).foldl (allocBindingStep k) [] = identAllocPrefix k 17 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 17 =
    LaserFragment.fn_945.locals.zipIdx.take 16 ++ [(⟨"$lhs13",(.int .w8 .unsigned .machine),"$lhs13"⟩,16)] from rfl,
    List.foldl_append,ident_alloc_prefix_16]
  exact ident_alloc_step_16 k

theorem ident_alloc_step_17 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 17) (⟨"$rhs14",(.int .w8 .unsigned .machine),"$rhs14"⟩,17) = identAllocPrefix k 18 := rfl

theorem ident_alloc_prefix_18 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 18).foldl (allocBindingStep k) [] = identAllocPrefix k 18 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 18 =
    LaserFragment.fn_945.locals.zipIdx.take 17 ++ [(⟨"$rhs14",(.int .w8 .unsigned .machine),"$rhs14"⟩,17)] from rfl,
    List.foldl_append,ident_alloc_prefix_17]
  exact ident_alloc_step_17 k

theorem ident_alloc_step_18 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 18) (⟨"$shortCircuitLeft15",.bool,"$shortCircuitLeft15"⟩,18) = identAllocPrefix k 19 := rfl

theorem ident_alloc_prefix_19 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 19).foldl (allocBindingStep k) [] = identAllocPrefix k 19 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 19 =
    LaserFragment.fn_945.locals.zipIdx.take 18 ++ [(⟨"$shortCircuitLeft15",.bool,"$shortCircuitLeft15"⟩,18)] from rfl,
    List.foldl_append,ident_alloc_prefix_18]
  exact ident_alloc_step_18 k

theorem ident_alloc_step_19 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 19) (⟨"$shortCircuitResult16",.bool,"$shortCircuitResult16"⟩,19) = identAllocPrefix k 20 := rfl

theorem ident_alloc_prefix_20 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 20).foldl (allocBindingStep k) [] = identAllocPrefix k 20 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 20 =
    LaserFragment.fn_945.locals.zipIdx.take 19 ++ [(⟨"$shortCircuitResult16",.bool,"$shortCircuitResult16"⟩,19)] from rfl,
    List.foldl_append,ident_alloc_prefix_19]
  exact ident_alloc_step_19 k

theorem ident_alloc_step_20 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 20) (⟨"$lhs17",(.int .w8 .unsigned .machine),"$lhs17"⟩,20) = identAllocPrefix k 21 := rfl

theorem ident_alloc_prefix_21 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 21).foldl (allocBindingStep k) [] = identAllocPrefix k 21 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 21 =
    LaserFragment.fn_945.locals.zipIdx.take 20 ++ [(⟨"$lhs17",(.int .w8 .unsigned .machine),"$lhs17"⟩,20)] from rfl,
    List.foldl_append,ident_alloc_prefix_20]
  exact ident_alloc_step_20 k

theorem ident_alloc_step_21 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 21) (⟨"$rhs18",(.int .w8 .unsigned .machine),"$rhs18"⟩,21) = identAllocPrefix k 22 := rfl

theorem ident_alloc_prefix_22 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 22).foldl (allocBindingStep k) [] = identAllocPrefix k 22 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 22 =
    LaserFragment.fn_945.locals.zipIdx.take 21 ++ [(⟨"$rhs18",(.int .w8 .unsigned .machine),"$rhs18"⟩,21)] from rfl,
    List.foldl_append,ident_alloc_prefix_21]
  exact ident_alloc_step_21 k

theorem ident_alloc_step_22 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 22) (⟨"$shortCircuitLeft19",.bool,"$shortCircuitLeft19"⟩,22) = identAllocPrefix k 23 := rfl

theorem ident_alloc_prefix_23 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 23).foldl (allocBindingStep k) [] = identAllocPrefix k 23 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 23 =
    LaserFragment.fn_945.locals.zipIdx.take 22 ++ [(⟨"$shortCircuitLeft19",.bool,"$shortCircuitLeft19"⟩,22)] from rfl,
    List.foldl_append,ident_alloc_prefix_22]
  exact ident_alloc_step_22 k

theorem ident_alloc_step_23 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 23) (⟨"$shortCircuitResult20",.bool,"$shortCircuitResult20"⟩,23) = identAllocPrefix k 24 := rfl

theorem ident_alloc_prefix_24 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 24).foldl (allocBindingStep k) [] = identAllocPrefix k 24 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 24 =
    LaserFragment.fn_945.locals.zipIdx.take 23 ++ [(⟨"$shortCircuitResult20",.bool,"$shortCircuitResult20"⟩,23)] from rfl,
    List.foldl_append,ident_alloc_prefix_23]
  exact ident_alloc_step_23 k

theorem ident_alloc_step_24 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 24) (⟨"$lhs21",(.int .w8 .unsigned .machine),"$lhs21"⟩,24) = identAllocPrefix k 25 := rfl

theorem ident_alloc_prefix_25 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 25).foldl (allocBindingStep k) [] = identAllocPrefix k 25 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 25 =
    LaserFragment.fn_945.locals.zipIdx.take 24 ++ [(⟨"$lhs21",(.int .w8 .unsigned .machine),"$lhs21"⟩,24)] from rfl,
    List.foldl_append,ident_alloc_prefix_24]
  exact ident_alloc_step_24 k

theorem ident_alloc_step_25 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 25) (⟨"$rhs22",(.int .w8 .unsigned .machine),"$rhs22"⟩,25) = identAllocPrefix k 26 := rfl

theorem ident_alloc_prefix_26 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 26).foldl (allocBindingStep k) [] = identAllocPrefix k 26 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 26 =
    LaserFragment.fn_945.locals.zipIdx.take 25 ++ [(⟨"$rhs22",(.int .w8 .unsigned .machine),"$rhs22"⟩,25)] from rfl,
    List.foldl_append,ident_alloc_prefix_25]
  exact ident_alloc_step_25 k

theorem ident_alloc_step_26 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 26) (⟨"$shortCircuitLeft23",.bool,"$shortCircuitLeft23"⟩,26) = identAllocPrefix k 27 := rfl

theorem ident_alloc_prefix_27 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 27).foldl (allocBindingStep k) [] = identAllocPrefix k 27 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 27 =
    LaserFragment.fn_945.locals.zipIdx.take 26 ++ [(⟨"$shortCircuitLeft23",.bool,"$shortCircuitLeft23"⟩,26)] from rfl,
    List.foldl_append,ident_alloc_prefix_26]
  exact ident_alloc_step_26 k

theorem ident_alloc_step_27 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 27) (⟨"$shortCircuitResult24",.bool,"$shortCircuitResult24"⟩,27) = identAllocPrefix k 28 := rfl

theorem ident_alloc_prefix_28 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 28).foldl (allocBindingStep k) [] = identAllocPrefix k 28 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 28 =
    LaserFragment.fn_945.locals.zipIdx.take 27 ++ [(⟨"$shortCircuitResult24",.bool,"$shortCircuitResult24"⟩,27)] from rfl,
    List.foldl_append,ident_alloc_prefix_27]
  exact ident_alloc_step_27 k

theorem ident_alloc_step_28 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 28) (⟨"$eagerPredicateArgument25",(.int .w8 .unsigned .machine),"$eagerPredicateArgument25"⟩,28) = identAllocPrefix k 29 := rfl

theorem ident_alloc_prefix_29 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 29).foldl (allocBindingStep k) [] = identAllocPrefix k 29 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 29 =
    LaserFragment.fn_945.locals.zipIdx.take 28 ++ [(⟨"$eagerPredicateArgument25",(.int .w8 .unsigned .machine),"$eagerPredicateArgument25"⟩,28)] from rfl,
    List.foldl_append,ident_alloc_prefix_28]
  exact ident_alloc_step_28 k

theorem ident_alloc_step_29 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 29) (⟨"$lhs26",(.int .w8 .unsigned .machine),"$lhs26"⟩,29) = identAllocPrefix k 30 := rfl

theorem ident_alloc_prefix_30 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 30).foldl (allocBindingStep k) [] = identAllocPrefix k 30 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 30 =
    LaserFragment.fn_945.locals.zipIdx.take 29 ++ [(⟨"$lhs26",(.int .w8 .unsigned .machine),"$lhs26"⟩,29)] from rfl,
    List.foldl_append,ident_alloc_prefix_29]
  exact ident_alloc_step_29 k

theorem ident_alloc_step_30 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 30) (⟨"$rhs27",(.int .w8 .unsigned .machine),"$rhs27"⟩,30) = identAllocPrefix k 31 := rfl

theorem ident_alloc_prefix_31 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 31).foldl (allocBindingStep k) [] = identAllocPrefix k 31 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 31 =
    LaserFragment.fn_945.locals.zipIdx.take 30 ++ [(⟨"$rhs27",(.int .w8 .unsigned .machine),"$rhs27"⟩,30)] from rfl,
    List.foldl_append,ident_alloc_prefix_30]
  exact ident_alloc_step_30 k

theorem ident_alloc_step_31 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 31) (⟨"$shortCircuitLeft28",.bool,"$shortCircuitLeft28"⟩,31) = identAllocPrefix k 32 := rfl

theorem ident_alloc_prefix_32 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 32).foldl (allocBindingStep k) [] = identAllocPrefix k 32 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 32 =
    LaserFragment.fn_945.locals.zipIdx.take 31 ++ [(⟨"$shortCircuitLeft28",.bool,"$shortCircuitLeft28"⟩,31)] from rfl,
    List.foldl_append,ident_alloc_prefix_31]
  exact ident_alloc_step_31 k

theorem ident_alloc_step_32 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 32) (⟨"$shortCircuitResult29",.bool,"$shortCircuitResult29"⟩,32) = identAllocPrefix k 33 := rfl

theorem ident_alloc_prefix_33 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 33).foldl (allocBindingStep k) [] = identAllocPrefix k 33 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 33 =
    LaserFragment.fn_945.locals.zipIdx.take 32 ++ [(⟨"$shortCircuitResult29",.bool,"$shortCircuitResult29"⟩,32)] from rfl,
    List.foldl_append,ident_alloc_prefix_32]
  exact ident_alloc_step_32 k

theorem ident_alloc_step_33 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 33) (⟨"$lhs30",(.int .w8 .unsigned .machine),"$lhs30"⟩,33) = identAllocPrefix k 34 := rfl

theorem ident_alloc_prefix_34 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 34).foldl (allocBindingStep k) [] = identAllocPrefix k 34 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 34 =
    LaserFragment.fn_945.locals.zipIdx.take 33 ++ [(⟨"$lhs30",(.int .w8 .unsigned .machine),"$lhs30"⟩,33)] from rfl,
    List.foldl_append,ident_alloc_prefix_33]
  exact ident_alloc_step_33 k

theorem ident_alloc_step_34 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 34) (⟨"$rhs31",(.int .w8 .unsigned .machine),"$rhs31"⟩,34) = identAllocPrefix k 35 := rfl

theorem ident_alloc_prefix_35 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 35).foldl (allocBindingStep k) [] = identAllocPrefix k 35 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 35 =
    LaserFragment.fn_945.locals.zipIdx.take 34 ++ [(⟨"$rhs31",(.int .w8 .unsigned .machine),"$rhs31"⟩,34)] from rfl,
    List.foldl_append,ident_alloc_prefix_34]
  exact ident_alloc_step_34 k

theorem ident_alloc_step_35 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 35) (⟨"$shortCircuitLeft32",.bool,"$shortCircuitLeft32"⟩,35) = identAllocPrefix k 36 := rfl

theorem ident_alloc_prefix_36 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 36).foldl (allocBindingStep k) [] = identAllocPrefix k 36 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 36 =
    LaserFragment.fn_945.locals.zipIdx.take 35 ++ [(⟨"$shortCircuitLeft32",.bool,"$shortCircuitLeft32"⟩,35)] from rfl,
    List.foldl_append,ident_alloc_prefix_35]
  exact ident_alloc_step_35 k

theorem ident_alloc_step_36 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 36) (⟨"$shortCircuitResult33",.bool,"$shortCircuitResult33"⟩,36) = identAllocPrefix k 37 := rfl

theorem ident_alloc_prefix_37 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 37).foldl (allocBindingStep k) [] = identAllocPrefix k 37 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 37 =
    LaserFragment.fn_945.locals.zipIdx.take 36 ++ [(⟨"$shortCircuitResult33",.bool,"$shortCircuitResult33"⟩,36)] from rfl,
    List.foldl_append,ident_alloc_prefix_36]
  exact ident_alloc_step_36 k

theorem ident_alloc_step_37 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 37) (⟨"$equalityLeft34",(.int .w8 .unsigned .machine),"$equalityLeft34"⟩,37) = identAllocPrefix k 38 := rfl

theorem ident_alloc_prefix_38 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 38).foldl (allocBindingStep k) [] = identAllocPrefix k 38 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 38 =
    LaserFragment.fn_945.locals.zipIdx.take 37 ++ [(⟨"$equalityLeft34",(.int .w8 .unsigned .machine),"$equalityLeft34"⟩,37)] from rfl,
    List.foldl_append,ident_alloc_prefix_37]
  exact ident_alloc_step_37 k

theorem ident_alloc_step_38 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 38) (⟨"$equalityRight35",(.int .w8 .unsigned .machine),"$equalityRight35"⟩,38) = identAllocPrefix k 39 := rfl

theorem ident_alloc_prefix_39 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 39).foldl (allocBindingStep k) [] = identAllocPrefix k 39 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 39 =
    LaserFragment.fn_945.locals.zipIdx.take 38 ++ [(⟨"$equalityRight35",(.int .w8 .unsigned .machine),"$equalityRight35"⟩,38)] from rfl,
    List.foldl_append,ident_alloc_prefix_38]
  exact ident_alloc_step_38 k

theorem ident_alloc_step_39 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 39) (⟨"$shortCircuitLeft36",.bool,"$shortCircuitLeft36"⟩,39) = identAllocPrefix k 40 := rfl

theorem ident_alloc_prefix_40 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 40).foldl (allocBindingStep k) [] = identAllocPrefix k 40 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 40 =
    LaserFragment.fn_945.locals.zipIdx.take 39 ++ [(⟨"$shortCircuitLeft36",.bool,"$shortCircuitLeft36"⟩,39)] from rfl,
    List.foldl_append,ident_alloc_prefix_39]
  exact ident_alloc_step_39 k

theorem ident_alloc_step_40 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 40) (⟨"$shortCircuitResult37",.bool,"$shortCircuitResult37"⟩,40) = identAllocPrefix k 41 := rfl

theorem ident_alloc_prefix_41 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 41).foldl (allocBindingStep k) [] = identAllocPrefix k 41 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 41 =
    LaserFragment.fn_945.locals.zipIdx.take 40 ++ [(⟨"$shortCircuitResult37",.bool,"$shortCircuitResult37"⟩,40)] from rfl,
    List.foldl_append,ident_alloc_prefix_40]
  exact ident_alloc_step_40 k

theorem ident_alloc_step_41 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 41) (⟨"$index38",(.int .w64 .unsigned .size),"$index38"⟩,41) = identAllocPrefix k 42 := rfl

theorem ident_alloc_prefix_42 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 42).foldl (allocBindingStep k) [] = identAllocPrefix k 42 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 42 =
    LaserFragment.fn_945.locals.zipIdx.take 41 ++ [(⟨"$index38",(.int .w64 .unsigned .size),"$index38"⟩,41)] from rfl,
    List.foldl_append,ident_alloc_prefix_41]
  exact ident_alloc_step_41 k

theorem ident_alloc_step_42 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 42) (⟨"$loadField39",(.int .w8 .unsigned .machine),"$loadField39"⟩,42) = identAllocPrefix k 43 := rfl

theorem ident_alloc_prefix_43 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 43).foldl (allocBindingStep k) [] = identAllocPrefix k 43 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 43 =
    LaserFragment.fn_945.locals.zipIdx.take 42 ++ [(⟨"$loadField39",(.int .w8 .unsigned .machine),"$loadField39"⟩,42)] from rfl,
    List.foldl_append,ident_alloc_prefix_42]
  exact ident_alloc_step_42 k

theorem ident_alloc_step_43 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 43) (⟨"$equalityLeft40",(.int .w8 .unsigned .machine),"$equalityLeft40"⟩,43) = identAllocPrefix k 44 := rfl

theorem ident_alloc_prefix_44 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 44).foldl (allocBindingStep k) [] = identAllocPrefix k 44 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 44 =
    LaserFragment.fn_945.locals.zipIdx.take 43 ++ [(⟨"$equalityLeft40",(.int .w8 .unsigned .machine),"$equalityLeft40"⟩,43)] from rfl,
    List.foldl_append,ident_alloc_prefix_43]
  exact ident_alloc_step_43 k

theorem ident_alloc_step_44 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 44) (⟨"$equalityRight41",(.int .w8 .unsigned .machine),"$equalityRight41"⟩,44) = identAllocPrefix k 45 := rfl

theorem ident_alloc_prefix_45 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 45).foldl (allocBindingStep k) [] = identAllocPrefix k 45 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 45 =
    LaserFragment.fn_945.locals.zipIdx.take 44 ++ [(⟨"$equalityRight41",(.int .w8 .unsigned .machine),"$equalityRight41"⟩,44)] from rfl,
    List.foldl_append,ident_alloc_prefix_44]
  exact ident_alloc_step_44 k

theorem ident_alloc_step_45 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 45) (⟨"$shortCircuitLeft42",.bool,"$shortCircuitLeft42"⟩,45) = identAllocPrefix k 46 := rfl

theorem ident_alloc_prefix_46 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 46).foldl (allocBindingStep k) [] = identAllocPrefix k 46 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 46 =
    LaserFragment.fn_945.locals.zipIdx.take 45 ++ [(⟨"$shortCircuitLeft42",.bool,"$shortCircuitLeft42"⟩,45)] from rfl,
    List.foldl_append,ident_alloc_prefix_45]
  exact ident_alloc_step_45 k

theorem ident_alloc_step_46 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 46) (⟨"$shortCircuitResult43",.bool,"$shortCircuitResult43"⟩,46) = identAllocPrefix k 47 := rfl

theorem ident_alloc_prefix_47 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 47).foldl (allocBindingStep k) [] = identAllocPrefix k 47 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 47 =
    LaserFragment.fn_945.locals.zipIdx.take 46 ++ [(⟨"$shortCircuitResult43",.bool,"$shortCircuitResult43"⟩,46)] from rfl,
    List.foldl_append,ident_alloc_prefix_46]
  exact ident_alloc_step_46 k

theorem ident_alloc_step_47 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 47) (⟨"$lhs44",(.int .w64 .unsigned .size),"$lhs44"⟩,47) = identAllocPrefix k 48 := rfl

theorem ident_alloc_prefix_48 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 48).foldl (allocBindingStep k) [] = identAllocPrefix k 48 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 48 =
    LaserFragment.fn_945.locals.zipIdx.take 47 ++ [(⟨"$lhs44",(.int .w64 .unsigned .size),"$lhs44"⟩,47)] from rfl,
    List.foldl_append,ident_alloc_prefix_47]
  exact ident_alloc_step_47 k

theorem ident_alloc_step_48 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 48) (⟨"$rhs45",(.int .w64 .unsigned .size),"$rhs45"⟩,48) = identAllocPrefix k 49 := rfl

theorem ident_alloc_prefix_49 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 49).foldl (allocBindingStep k) [] = identAllocPrefix k 49 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 49 =
    LaserFragment.fn_945.locals.zipIdx.take 48 ++ [(⟨"$rhs45",(.int .w64 .unsigned .size),"$rhs45"⟩,48)] from rfl,
    List.foldl_append,ident_alloc_prefix_48]
  exact ident_alloc_step_48 k

theorem ident_alloc_step_49 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 49) (⟨"$callArgument46",(.int .w64 .unsigned .size),"$callArgument46"⟩,49) = identAllocPrefix k 50 := rfl

theorem ident_alloc_prefix_50 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 50).foldl (allocBindingStep k) [] = identAllocPrefix k 50 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 50 =
    LaserFragment.fn_945.locals.zipIdx.take 49 ++ [(⟨"$callArgument46",(.int .w64 .unsigned .size),"$callArgument46"⟩,49)] from rfl,
    List.foldl_append,ident_alloc_prefix_49]
  exact ident_alloc_step_49 k

theorem ident_alloc_step_50 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 50) (⟨"$callResult47",(.int .w8 .unsigned .machine),"$callResult47"⟩,50) = identAllocPrefix k 51 := rfl

theorem ident_alloc_prefix_51 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 51).foldl (allocBindingStep k) [] = identAllocPrefix k 51 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 51 =
    LaserFragment.fn_945.locals.zipIdx.take 50 ++ [(⟨"$callResult47",(.int .w8 .unsigned .machine),"$callResult47"⟩,50)] from rfl,
    List.foldl_append,ident_alloc_prefix_50]
  exact ident_alloc_step_50 k

theorem ident_alloc_step_51 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 51) (⟨"$eagerPredicateArgument48",(.int .w8 .unsigned .machine),"$eagerPredicateArgument48"⟩,51) = identAllocPrefix k 52 := rfl

theorem ident_alloc_prefix_52 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 52).foldl (allocBindingStep k) [] = identAllocPrefix k 52 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 52 =
    LaserFragment.fn_945.locals.zipIdx.take 51 ++ [(⟨"$eagerPredicateArgument48",(.int .w8 .unsigned .machine),"$eagerPredicateArgument48"⟩,51)] from rfl,
    List.foldl_append,ident_alloc_prefix_51]
  exact ident_alloc_step_51 k

theorem ident_alloc_step_52 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 52) (⟨"$lhs49",(.int .w8 .unsigned .machine),"$lhs49"⟩,52) = identAllocPrefix k 53 := rfl

theorem ident_alloc_prefix_53 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 53).foldl (allocBindingStep k) [] = identAllocPrefix k 53 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 53 =
    LaserFragment.fn_945.locals.zipIdx.take 52 ++ [(⟨"$lhs49",(.int .w8 .unsigned .machine),"$lhs49"⟩,52)] from rfl,
    List.foldl_append,ident_alloc_prefix_52]
  exact ident_alloc_step_52 k

theorem ident_alloc_step_53 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 53) (⟨"$rhs50",(.int .w8 .unsigned .machine),"$rhs50"⟩,53) = identAllocPrefix k 54 := rfl

theorem ident_alloc_prefix_54 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 54).foldl (allocBindingStep k) [] = identAllocPrefix k 54 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 54 =
    LaserFragment.fn_945.locals.zipIdx.take 53 ++ [(⟨"$rhs50",(.int .w8 .unsigned .machine),"$rhs50"⟩,53)] from rfl,
    List.foldl_append,ident_alloc_prefix_53]
  exact ident_alloc_step_53 k

theorem ident_alloc_step_54 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 54) (⟨"$shortCircuitLeft51",.bool,"$shortCircuitLeft51"⟩,54) = identAllocPrefix k 55 := rfl

theorem ident_alloc_prefix_55 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 55).foldl (allocBindingStep k) [] = identAllocPrefix k 55 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 55 =
    LaserFragment.fn_945.locals.zipIdx.take 54 ++ [(⟨"$shortCircuitLeft51",.bool,"$shortCircuitLeft51"⟩,54)] from rfl,
    List.foldl_append,ident_alloc_prefix_54]
  exact ident_alloc_step_54 k

theorem ident_alloc_step_55 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 55) (⟨"$shortCircuitResult52",.bool,"$shortCircuitResult52"⟩,55) = identAllocPrefix k 56 := rfl

theorem ident_alloc_prefix_56 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 56).foldl (allocBindingStep k) [] = identAllocPrefix k 56 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 56 =
    LaserFragment.fn_945.locals.zipIdx.take 55 ++ [(⟨"$shortCircuitResult52",.bool,"$shortCircuitResult52"⟩,55)] from rfl,
    List.foldl_append,ident_alloc_prefix_55]
  exact ident_alloc_step_55 k

theorem ident_alloc_step_56 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 56) (⟨"$lhs53",(.int .w8 .unsigned .machine),"$lhs53"⟩,56) = identAllocPrefix k 57 := rfl

theorem ident_alloc_prefix_57 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 57).foldl (allocBindingStep k) [] = identAllocPrefix k 57 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 57 =
    LaserFragment.fn_945.locals.zipIdx.take 56 ++ [(⟨"$lhs53",(.int .w8 .unsigned .machine),"$lhs53"⟩,56)] from rfl,
    List.foldl_append,ident_alloc_prefix_56]
  exact ident_alloc_step_56 k

theorem ident_alloc_step_57 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 57) (⟨"$rhs54",(.int .w8 .unsigned .machine),"$rhs54"⟩,57) = identAllocPrefix k 58 := rfl

theorem ident_alloc_prefix_58 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 58).foldl (allocBindingStep k) [] = identAllocPrefix k 58 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 58 =
    LaserFragment.fn_945.locals.zipIdx.take 57 ++ [(⟨"$rhs54",(.int .w8 .unsigned .machine),"$rhs54"⟩,57)] from rfl,
    List.foldl_append,ident_alloc_prefix_57]
  exact ident_alloc_step_57 k

theorem ident_alloc_step_58 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 58) (⟨"$shortCircuitLeft55",.bool,"$shortCircuitLeft55"⟩,58) = identAllocPrefix k 59 := rfl

theorem ident_alloc_prefix_59 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 59).foldl (allocBindingStep k) [] = identAllocPrefix k 59 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 59 =
    LaserFragment.fn_945.locals.zipIdx.take 58 ++ [(⟨"$shortCircuitLeft55",.bool,"$shortCircuitLeft55"⟩,58)] from rfl,
    List.foldl_append,ident_alloc_prefix_58]
  exact ident_alloc_step_58 k

theorem ident_alloc_step_59 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 59) (⟨"$shortCircuitResult56",.bool,"$shortCircuitResult56"⟩,59) = identAllocPrefix k 60 := rfl

theorem ident_alloc_prefix_60 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 60).foldl (allocBindingStep k) [] = identAllocPrefix k 60 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 60 =
    LaserFragment.fn_945.locals.zipIdx.take 59 ++ [(⟨"$shortCircuitResult56",.bool,"$shortCircuitResult56"⟩,59)] from rfl,
    List.foldl_append,ident_alloc_prefix_59]
  exact ident_alloc_step_59 k

theorem ident_alloc_step_60 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 60) (⟨"$lhs57",(.int .w8 .unsigned .machine),"$lhs57"⟩,60) = identAllocPrefix k 61 := rfl

theorem ident_alloc_prefix_61 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 61).foldl (allocBindingStep k) [] = identAllocPrefix k 61 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 61 =
    LaserFragment.fn_945.locals.zipIdx.take 60 ++ [(⟨"$lhs57",(.int .w8 .unsigned .machine),"$lhs57"⟩,60)] from rfl,
    List.foldl_append,ident_alloc_prefix_60]
  exact ident_alloc_step_60 k

theorem ident_alloc_step_61 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 61) (⟨"$rhs58",(.int .w8 .unsigned .machine),"$rhs58"⟩,61) = identAllocPrefix k 62 := rfl

theorem ident_alloc_prefix_62 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 62).foldl (allocBindingStep k) [] = identAllocPrefix k 62 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 62 =
    LaserFragment.fn_945.locals.zipIdx.take 61 ++ [(⟨"$rhs58",(.int .w8 .unsigned .machine),"$rhs58"⟩,61)] from rfl,
    List.foldl_append,ident_alloc_prefix_61]
  exact ident_alloc_step_61 k

theorem ident_alloc_step_62 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 62) (⟨"$shortCircuitLeft59",.bool,"$shortCircuitLeft59"⟩,62) = identAllocPrefix k 63 := rfl

theorem ident_alloc_prefix_63 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 63).foldl (allocBindingStep k) [] = identAllocPrefix k 63 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 63 =
    LaserFragment.fn_945.locals.zipIdx.take 62 ++ [(⟨"$shortCircuitLeft59",.bool,"$shortCircuitLeft59"⟩,62)] from rfl,
    List.foldl_append,ident_alloc_prefix_62]
  exact ident_alloc_step_62 k

theorem ident_alloc_step_63 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 63) (⟨"$shortCircuitResult60",.bool,"$shortCircuitResult60"⟩,63) = identAllocPrefix k 64 := rfl

theorem ident_alloc_prefix_64 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 64).foldl (allocBindingStep k) [] = identAllocPrefix k 64 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 64 =
    LaserFragment.fn_945.locals.zipIdx.take 63 ++ [(⟨"$shortCircuitResult60",.bool,"$shortCircuitResult60"⟩,63)] from rfl,
    List.foldl_append,ident_alloc_prefix_63]
  exact ident_alloc_step_63 k

theorem ident_alloc_step_64 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 64) (⟨"$lhs61",(.int .w8 .unsigned .machine),"$lhs61"⟩,64) = identAllocPrefix k 65 := rfl

theorem ident_alloc_prefix_65 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 65).foldl (allocBindingStep k) [] = identAllocPrefix k 65 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 65 =
    LaserFragment.fn_945.locals.zipIdx.take 64 ++ [(⟨"$lhs61",(.int .w8 .unsigned .machine),"$lhs61"⟩,64)] from rfl,
    List.foldl_append,ident_alloc_prefix_64]
  exact ident_alloc_step_64 k

theorem ident_alloc_step_65 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 65) (⟨"$rhs62",(.int .w8 .unsigned .machine),"$rhs62"⟩,65) = identAllocPrefix k 66 := rfl

theorem ident_alloc_prefix_66 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 66).foldl (allocBindingStep k) [] = identAllocPrefix k 66 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 66 =
    LaserFragment.fn_945.locals.zipIdx.take 65 ++ [(⟨"$rhs62",(.int .w8 .unsigned .machine),"$rhs62"⟩,65)] from rfl,
    List.foldl_append,ident_alloc_prefix_65]
  exact ident_alloc_step_65 k

theorem ident_alloc_step_66 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 66) (⟨"$compoundPlace63",(.int .w64 .unsigned .size),"$compoundPlace63"⟩,66) = identAllocPrefix k 67 := rfl

theorem ident_alloc_prefix_67 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 67).foldl (allocBindingStep k) [] = identAllocPrefix k 67 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 67 =
    LaserFragment.fn_945.locals.zipIdx.take 66 ++ [(⟨"$compoundPlace63",(.int .w64 .unsigned .size),"$compoundPlace63"⟩,66)] from rfl,
    List.foldl_append,ident_alloc_prefix_66]
  exact ident_alloc_step_66 k

theorem ident_alloc_step_67 (k : Nat) :
    allocBindingStep k (identAllocPrefix k 67) (⟨"$assignmentRhs64",(.int .w64 .unsigned .size),"$assignmentRhs64"⟩,67) = identAllocPrefix k 68 := rfl

theorem ident_alloc_prefix_68 (k : Nat) :
    (LaserFragment.fn_945.locals.zipIdx.take 68).foldl (allocBindingStep k) [] = identAllocPrefix k 68 := by
  rw [show LaserFragment.fn_945.locals.zipIdx.take 68 =
    LaserFragment.fn_945.locals.zipIdx.take 67 ++ [(⟨"$assignmentRhs64",(.int .w64 .unsigned .size),"$assignmentRhs64"⟩,67)] from rfl,
    List.foldl_append,ident_alloc_prefix_67]
  exact ident_alloc_step_67 k

theorem ident_allocate (s : State) : allocateFrame LaserFragment.fn_945 s =
    .ok (identFrame s.nextCell [],{s with nextCell := s.nextCell+68}) := by
  rw [allocateFrame_checked _ _ (by decide) (by decide) (by decide)]
  have he := ident_alloc_prefix_68 s.nextCell
  have ht : LaserFragment.fn_945.locals.zipIdx.take 68 = LaserFragment.fn_945.locals.zipIdx := rfl
  rw [ht] at he
  rw [he]
  rfl

#print axioms ident_allocate
end Validator.Showcase.FragmentV1.Lexer.Scanners
