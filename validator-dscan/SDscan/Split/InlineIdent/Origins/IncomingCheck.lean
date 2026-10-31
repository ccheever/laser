import SDscan.Split.InlineIdent.Origins.Check

/-! [inferred] Record the candidate facts needed at the two scan entries.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — check precise descriptor and numeric requirements at actual graph nodes.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def originInlineReady (facts : OriginState) : Bool :=
  originEntails (originGP facts 5) {nUpper := some 1} &&
  originEntails (originGP facts 7) {nUpper := some 1} &&
  originEntails (originHome facts 0x47c8) (originAtom .source) &&
  originEntails (originHome facts 0x47d0) (originAtom .length)

def originHelperReady (facts : OriginState) : Bool :=
  originEntails (originGP facts 10) {nUpper := some 1} &&
  originEntails (originHome facts 0x20e8) (originAtom .source) &&
  originEntails (originHome facts 0x20f0) (originAtom .length)

def originIncomingCheck (number : Nat) : Bool :=
  let row := originRow number
  if row.index = 3360 then
    match originState number with | none => true | some facts => originInlineReady facts
  else if row.index = 1832 then
    match originState number with | none => true | some facts => originHelperReady facts
  else true

def originIncomingChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4938-64*chunk))).all fun offset => originIncomingCheck (64*chunk+offset)

#eval IO.println s!"Incoming requirements failing: {(List.range 4938).filter (fun i => !originIncomingCheck i)}"
end SDscan.Split.InlineIdent
