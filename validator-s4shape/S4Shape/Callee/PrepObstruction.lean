import S4Shape.Callee.PrepRoots
import S4Shape.Callee.PrepScope
import S4Shape.Callee.RootCells
import Validator.Showcase.LexerCore.RootIndentScan.ScanMetadata

/-!
[observed] Private root relabeling preserves scalar storage and the parent
relation. The repaired CellMap imposes no root/cell coincidence at a nested call.
-- @ref LLP 0002.003#118-s4-the-route — state the precise shared-interface obstruction before proposing a relation change.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def swapRootIds (a b x : Nat) : Nat := if x = a then b else if x = b then a else x

theorem swapRootIds_involutive (a b x : Nat) : swapRootIds a b (swapRootIds a b x) = x := by
  by_cases ha : x = a
  · subst x; by_cases hab : a = b <;> simp [swapRootIds,hab]
  · by_cases hb : x = b
    · subst x; simp [swapRootIds,ha]
    · simp [swapRootIds,ha,hb]

theorem swapRootIds_injective (a b : Nat) : Function.Injective (swapRootIds a b) := by
  intro x y same
  exact (swapRootIds_involutive a b x).symm.trans
    ((congrArg (swapRootIds a b) same).trans (swapRootIds_involutive a b y))

theorem swapRootIds_bounded (ha : a < bound) (hb : b < bound) :
    ∀ root, root < bound → swapRootIds a b root < bound := by
  intro root lower
  unfold swapRootIds
  split <;> first | assumption | (split <;> assumption)

/-- Explicit private-root normalization inside the original parent relation.
The scalar cell and every read stay fixed. The normalized invocation is a
different admissible target entry. The repaired relation permits the original
root labels directly, so nested preparation needs no normalization. -/
theorem sync_normalize_private_root
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (noInouts : inoutNames fn = [])
    (paired : Sync writes mutable i c d) (binding : d.frame.binding name = .ok e) :
    ∃ i' : Invocation q fn fn P, ∃ d' e',
      i'.frozen = i.frozen ∧ i'.av = i.av ∧ Sync writes mutable i' c d' ∧
        d'.frame.binding name = .ok e' ∧ e'.cell = e.cell ∧ e'.root = e.cell := by
  have oldMember : e ∈ i.variant.frame.bindings := by
    rw [← paired.variantEffect.1]
    exact binding_member binding
  have cellBound := (i.entries.variantReady.2.2.2.2.1 e oldMember).1
  have rootBound := (i.entries.variantReady.2.2.2.2.1 e oldMember).2.1
  let ρ := swapRootIds e.root e.cell
  have inj : Function.Injective ρ := swapRootIds_injective _ _
  have bounded := swapRootIds_bounded rootBound cellBound
  refine ⟨i.relabelPrivateRoots noInouts ρ inj bounded,relabelRoots ρ d,relabelBindingRoots ρ e,
    rfl,rfl,sync_relabelPrivateRoots i noInouts ρ inj bounded paired,?_,rfl,?_⟩
  · change (relabelFrameRoots ρ d.frame).binding name = _
    rw [relabelRoots_binding,binding]
    rfl
  · simp only [relabelBindingRoots,ρ,swapRootIds,ite_true]

/-- Even at an actual reachable frozen root prefix, Sync does not require a
private target root to coincide with its first field's cell. -/
theorem root_sync_relabel_separates
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 P)
    (paired : Sync writes mutable i c d)
    (binding : d.frame.binding name = .ok e)
    (spareBound : spare < i.variant.state.nextCell) (different : spare ≠ e.cell) :
    ∃ i' : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 P,
      ∃ d' e', i'.frozen = i.frozen ∧ i'.av = i.av ∧
        Sync writes mutable i' c d' ∧
        d'.frame.binding name = .ok e' ∧ e'.cell = e.cell ∧ e'.root = spare ∧ e'.cell ≠ e'.root := by
  have oldMember : e ∈ i.variant.frame.bindings := by
    rw [← paired.variantEffect.1]
    exact binding_member binding
  have rootBound := (i.entries.variantReady.2.2.2.2.1 e oldMember).2.1
  let ρ := swapRootIds e.root spare
  have inj : Function.Injective ρ := swapRootIds_injective _ _
  have bounded : ∀ root, root < i.variant.state.nextCell → ρ root < i.variant.state.nextCell :=
    swapRootIds_bounded rootBound spareBound
  let i' := i.relabelPrivateRoots (by rfl) ρ inj bounded
  refine ⟨i',relabelRoots ρ d,relabelBindingRoots ρ e,rfl,rfl,
    sync_relabelPrivateRoots i (by rfl) ρ inj bounded paired,?_,rfl,?_,?_⟩
  · change (relabelFrameRoots ρ d.frame).binding name = _
    rw [relabelRoots_binding,binding]
    rfl
  · simp only [relabelBindingRoots,ρ,swapRootIds,ite_true]
  · change e.cell ≠ ρ e.root
    simpa only [ρ,swapRootIds,ite_true] using different.symm

-- The negative prepared-entry lemmas used the removed cross-kind root map.
-- Root relabeling remains a positive transport of the repaired relation.
#print axioms root_sync_relabel_separates
#print axioms sync_normalize_private_root
end S4Shape.Callee
