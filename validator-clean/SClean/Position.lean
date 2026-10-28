import SClean.Image

/-!
[inferred] A proposed stuttering position map is checked against both literal
instruction streams. Branch offsets are reconstructed from original PCs.
-- @ref LLP 0002.003#34-producers — relocation and deletion are checked data, not trusted disassembly facts.
-/
namespace SClean.Position
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Proposal where
  points : Array (Array Nat)
  widths : Array (Array Bool)
  deriving Repr

deriving instance ToExpr for Proposal

syntax (name := mapSnapshot) "clean_positions%" : term
open Meta Elab Term in
@[term_elab mapSnapshot] unsafe def elabMapSnapshot : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/clean/certificate.json"))
  let points ← IO.ofExcept (json.getObjValAs? (Array Nat) "points")
  let widths ← IO.ofExcept (json.getObjValAs? (Array Bool) "widths")
  return toExpr (Proposal.mk
    ((Array.range ((points.size+63)/64)).map fun b => points.extract (64*b) (64*(b+1)))
    ((Array.range ((widths.size+63)/64)).map fun b => widths.extract (64*b) (64*(b+1))))

def proposal : Proposal := clean_positions%

def point (index : Nat) : Nat := (proposal.points[index/64]?.getD #[])[index%64]?.getD 0

def kept (index : Nat) : Bool := (proposal.widths[index/64]?.getD #[])[index%64]?.getD false

def source (index : Nat) : Arm64.Instr := SPromote.Target.instructionAt index

def target (index : Nat) : Arm64.Instr :=
  (bundle.code[index/64]?.getD #[])[index%64]?.getD (.branch false 0)

def bytePoint (oldByte : Nat) : Nat :=
  if oldByte < 4*8985 then 4*point (oldByte/4)+oldByte%4
  else 4*6027+(oldByte-4*8985)

def displacement (index : Nat) (offset : Addr) : Addr :=
  BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat) -
    BitVec.ofNat 64 (4*point index)

def relocate (index : Nat) : Arm64.Instr → Arm64.Instr
  | .branch link offset => .branch link (displacement index offset)
  | .branchCond condition offset => .branchCond condition (displacement index offset)
  | .compareBranch width nonzero rt offset => .compareBranch width nonzero rt (displacement index offset)
  | .testBranch nonzero rt bit offset => .testBranch nonzero rt bit (displacement index offset)
  | .adr false rd offset => .adr false rd (displacement index offset)
  | instruction => instruction

/-- This check certifies the shape and relocation only. Constant branch
selection and instruction value rewrites require separate semantic checks. -/
def controlCheck (index : Nat) : Bool :=
  match source index with
  | .branch .. | .branchCond .. | .testBranch .. | .branchReg .. | .adr .. =>
    kept index && decide (target (point index) = relocate index (source index))
  | .compareBranch _ _ _ offset =>
    !kept index || decide (target (point index) = relocate index (source index)) ||
      decide (target (point index) = .branch false (displacement index offset))
  | _ => true

def rowCheck (index : Nat) : Bool :=
  decide (point index ≤ 6027) &&
    decide (point (index+1) = point index + if kept index then 1 else 0) &&
    (!kept index || decide (point index < 6027)) && controlCheck index

def blockCheck (block : Nat) : Bool :=
  match SPromote.Target.bundle.code[block]? with
  | none => false
  | some code => (Array.range code.size).all (fun offset => rowCheck (64*block+offset))

/-- Positive-width steps are injective even though the complete map stutters. -/
theorem kept_distinct (point : Nat → Nat) (width : Nat → Bool)
    (steps : ∀ i, point (i+1) = point i + if width i then 1 else 0)
    (i j : Nat) (less : i < j) (positive : width i = true) : point i < point j := by
  have monotone : ∀ a b, a ≤ b → point a ≤ point b := by
    intro a b bound
    induction bound with
    | refl => exact Nat.le_refl _
    | @step b bound ih =>
      rw [steps]
      split <;> omega
  have next := steps i
  rw [positive] at next
  have later := monotone (i+1) j less
  simp only [↓reduceIte] at next
  omega

/-- Relative targets are transported algebraically, without an assumption
that two distinct original positions remain distinct after deletion. -/
theorem relative (base : Addr) (index : Nat) (offset : Addr) :
    (base+BitVec.ofNat 64 (4*point index))+displacement index offset =
      base+BitVec.ofNat 64 (bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat) := by
  unfold displacement
  bv_omega

#print axioms kept_distinct
#print axioms relative
end SClean.Position
