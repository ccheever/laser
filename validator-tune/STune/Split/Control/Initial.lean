import STune.Split.Control.Scalars
import STune.Split.Control.LiveProposal

/-!
[inferred] Block entry meanings distinguish dead target values and Boolean
claims. Code-pointer payloads are excluded from the data interpretation.
-- @ref LLP 0002.003#34-producers — interpret the checked Boolean block-entry assumptions.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def atom (kind index location : Nat) : Term := .input ⟨kind,index,location⟩
def update (values : Nat → Term) (q : Nat) (term : Term) : Nat → Term :=
  fun r => if r = q then term else values r

def entryCommon (block : Block) (q : Nat) : Prop :=
  q = 33 ∨ (q ∈ liveSource block.start ∧ q ∈ liveTarget block.start)

instance (block : Block) (q : Nat) : Decidable (entryCommon block q) := by
  unfold entryCommon
  infer_instance

def entryFlags (block : Block) : Term :=
  if block.flagsEqual || decide (entryCommon block 32) then atom 0 0 32 else atom 1 0 32

def entryValue (block : Block) (q : Nat) : Term :=
  match block.claims.find? (fun claim => claim.1 == q) with
  | none => atom 0 0 q
  | some claim => Symbolic.norm (.select .x64 .csinc (BitVec.ofNat 4 claim.2)) zero zero zero (entryFlags block)

def entryValues (block : Block) : Symbolic.Pair :=
  ⟨fun q => if q = 32 ∧ block.flagsEqual then entryFlags block else entryValue block q,
   fun q => if q = 32 then entryFlags block else if entryCommon block q then entryValue block q else atom 1 0 q⟩

def replayInitial (block : Block) : Symbolic.Pair := entryValues block

theorem entry_values (block : Block) : entryValues block = replayInitial block := by rfl

def entryEnvironment (base : Addr) (source target : Arm64.State)
    (future : Variable → Addr) (symbol : Variable) : Addr :=
  if symbol.kind = 0 then view source symbol.location else
  if symbol.kind = 1 then view target symbol.location else
  if symbol.kind = 3 then base else future symbol

def EntryClaims (block : Block) (source target : Arm64.State) : Prop :=
  ∀ claim ∈ block.claims, source.readX (BitVec.ofNat 5 claim.1) =
    if Arm64.condition target.flags (BitVec.ofNat 4 claim.2) then 0 else 1

theorem initial_meaning (block : Block) (base : Addr) (source target : Arm64.State)
    (future : Variable → Addr)
    (bounded : ∀ claim ∈ block.claims, claim.1 < 31)
    (common : ∀ q, dataLocation q → entryCommon block q → view source q = view target q)
    (flags : block.flagsEqual = true → source.flags = target.flags)
    (claims : EntryClaims block source target) :
    DataHolds (replayInitial block).source (entryEnvironment base source target future) source ∧
    DataHolds (replayInitial block).target (entryEnvironment base source target future) target := by
  let environment := entryEnvironment base source target future
  have flagValue : (entryFlags block).eval environment = SPromote.WordView.flagsWord target.flags := by
    unfold entryFlags
    split
    · rename_i shared
      have same : view source 32 = view target 32 := by
        rcases Bool.or_eq_true_iff.mp shared with equal | equal
        · rw [show view source 32 = SPromote.WordView.flagsWord source.flags from rfl,flags equal]
          rfl
        · exact common 32 (by simp [dataLocation]) (of_decide_eq_true equal)
      exact same
    · rfl
  have value : ∀ q, dataLocation q → (entryValue block q).eval environment = view source q := by
    intro q valid
    unfold entryValue
    cases found : block.claims.find? (fun claim => claim.1 == q) with
    | none => rfl
    | some claim =>
      have member := List.mem_of_find?_eq_some found
      have key : claim.1 = q := by simpa only [beq_iff_eq] using List.find?_some found
      have bound : q < 31 := by rw [←key]; exact bounded claim member
      have actual := claims claim member
      rw [key] at actual
      have readEq : source.readX (BitVec.ofNat 5 q) = view source q := by
        simp only [Arm64.State.readX,view]
        have small : q < 2^5 := by omega
        simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt small,bound,↓reduceDIte]
      rw [readEq] at actual
      simp only [Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Term.eval,
        Arm64.Width.bits,BitVec.setWidth_eq,flagValue,flags_roundtrip]
      split <;> simp_all <;> rfl
  rw [←entry_values]
  constructor
  · intro q valid
    change (if q = 32 ∧ block.flagsEqual then entryFlags block else entryValue block q).eval environment = view source q
    split
    · rename_i equal
      rcases equal with ⟨rfl,equal⟩
      rw [flagValue]
      change SPromote.WordView.flagsWord target.flags = SPromote.WordView.flagsWord source.flags
      rw [flags equal]
    · exact value q valid
  · intro q valid
    change (if q = 32 then entryFlags block else if entryCommon block q then entryValue block q else atom 1 0 q).eval environment = view target q
    split
    · rename_i equal
      subst q
      exact flagValue
    · split
      · rename_i shared
        exact (value q valid).trans (common q valid shared)
      · rfl

#print axioms initial_meaning
end STune.Split.Control
