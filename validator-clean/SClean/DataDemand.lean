import SClean.TargetDemand
import SClean.Links

/-!
[inferred] Scalar demand excludes LR and saved-link words, which carry
relocated return origins instead of raw value equality. This is checked on
both actual demand arrays, so the scalar and origin relations cannot overlap.
-- @ref LLP 0002.003#34-producers — keep code-pointer origins separate from demanded data values.
-/
namespace SClean.DataDemand
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def data (q : Nat) : Bool := q != 30 && (q < 100000 || !Links.proposal.links.contains (q-100000))

def sourceCheck (index : Nat) : Bool :=
  (Demand.proposal.rows[index]?.getD #[]).all (fun row => row.live.all data && row.out.all data)

def targetCheck (chunk : Nat) : Bool :=
  (Array.range (min 16 (901-16*chunk))).all (fun offset =>
    (TargetDemand.proposal[16*chunk+offset]?.getD #[]).all (fun row => row.live.all data && row.out.all data))

theorem no_lr (q : Nat) (checked : data q = true) : q ≠ 30 := by
  simp only [data,Bool.and_eq_true] at checked
  simpa using checked.1

theorem no_link (q : Nat) (checked : data q = true) (privateWord : 100000 ≤ q) : q-100000 ∉ Links.proposal.links := by
  simp only [data,Bool.and_eq_true,Bool.or_eq_true,decide_eq_true_eq,Bool.not_eq_true'] at checked
  rcases checked.2 with small | absent
  · omega
  · intro present
    have found := List.contains_iff_mem.mpr present
    rw [absent] at found
    contradiction

#eval show IO Unit from do
  let sourceBad := (Array.range 135).filter (fun i => !sourceCheck i)
  let targetBad := (Array.range 57).filter (fun i => !targetCheck i)
  IO.println s!"Scalar/origin demand separation: source chunks failed {sourceBad.toList}; target chunks failed {targetBad.toList}"

#print axioms no_lr
#print axioms no_link
end SClean.DataDemand
