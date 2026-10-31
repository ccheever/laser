import SDscan.Split.InlineIdent.Replay.Continue

/-! [inferred] The shaped root newline byte is also a retained source read.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — interpret this special shaped read from its actual origin facts.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def rootOriginRows : List Nat := (List.range 4938).filter (fun number => (originRow number).index == 79)

theorem root_origin_rows : rootOriginRows = [79] := by decide +kernel

theorem root_origin_unique (number : Nat) (bound : number < 4938) (index : (originRow number).index = 79) : number = 79 := by
  have member : number ∈ rootOriginRows := List.mem_filter.mpr ⟨List.mem_range.mpr bound,beq_iff_eq.mpr index⟩
  rw [root_origin_rows] at member
  exact List.mem_singleton.mp member

def rootOriginReady (facts : OriginState) : Bool :=
  originEntails (originGP facts 1) (originAtom .source) && originEntails (originGP facts 13) {nUpper := some 1}

theorem root_origin_ready : (match originState 79 with | none => false | some facts => rootOriginReady facts) = true := by decide +kernel


#print axioms root_origin_rows
end SDscan.Split.InlineIdent
