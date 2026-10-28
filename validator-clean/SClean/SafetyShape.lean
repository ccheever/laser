import SClean.PositionSound
import SPromote.MemoryFrame

/-!
[inferred] The actual cleanup retains every store without rewriting it and
introduces no stores. Check this separately from demanded-value equivalence:
word equality alone does not prove initialization safety after a removed store.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the exact write schedule for byte initialization and readonly code.
-/
namespace SClean.SafetyShape
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def writes : Arm64.Instr → Bool
  | .memory load .. | .pair load .. => !load
  | _ => false

def rowCheck (index : Nat) : Bool :=
  if writes (Position.source index) then Position.kept index && decide (Position.target (Position.point index) = Position.source index)
  else !Position.kept index || !writes (Position.target (Position.point index))

def blockCheck (block : Nat) : Bool :=
  (Array.range (min 64 (8985-64*block))).all (fun offset => rowCheck (64*block+offset))

theorem no_stores (instruction : Arm64.Instr) (checked : writes instruction = false) (state : Arm64.State) :
    Arm64.Conformance.stores instruction state = [] := by
  cases instruction with
  | memory load size rt rn address => cases load <;> first | rfl | contradiction
  | pair load width rt rt2 rn address => cases load <;> first | rfl | contradiction
  | _ => rfl

theorem written (source target : Arm64.State) (left right : Arm64.Instr)
    (same : Arm64.Conformance.stores left source = Arm64.Conformance.stores right target) (address : Addr) :
    FragmentV1Machine.written left source address = FragmentV1Machine.written right target address :=
  SPromote.MemoryFrame.written_equal source target left right same address

theorem initialized (domain : Addr → Prop) (source target : FragmentV1Machine.State) (left right : Arm64.Instr)
    (equal : ∀ address, domain address → source.initialized address = target.initialized address)
    (stores : Arm64.Conformance.stores left source.machine = Arm64.Conformance.stores right target.machine) :
    ∀ address, domain address → (Word.exec left source).initialized address = (Word.exec right target).initialized address := by
  intro address member
  simp only [Word.exec,equal address member,written source.machine target.machine left right stores address]

#eval show IO Unit from do
  let failed := (Array.range 141).filter (fun b => !blockCheck b)
  IO.println s!"Store schedule: 141 chunks; failures {failed.toList}"

#print axioms no_stores
#print axioms initialized
end SClean.SafetyShape
