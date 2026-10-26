import S4Shape.Callee.PrepRoots
import S4Shape.Callee.PrepScope
import S4Shape.Callee.RootCells
import Validator.Showcase.LexerCore.RootIndentScan.ScanMetadata

/-!
[observed] The obstruction concerns the actual prepared configurations, not
just a possible choice of cell map. A root relabeling can preserve the parent
relation while destroying the coincidence required by a borrowed scan field.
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
different admissible target entry, so using it for the actual caller still
requires execution transport or a shared callee-entry relation repair. -/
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

/-- Any PreparedPair for these actual call steps has the same entry frames.
It therefore cannot evade a root/cell mismatch by choosing another map. -/
theorem preparedPair_inout_coincidence
    (setup : PreparedPair q fn vn P c d)
    (first : step lexerS3 c = .next enteredF) (second : step q d = .next enteredV)
    (borrow : Param.inout names ∈ fn.params) (member : name ∈ names)
    (source : enteredF.frame.binding name = .ok b)
    (target : enteredV.frame.binding name = .ok e) :
    (b.cell = b.root ↔ e.cell = e.root) := by
  have equalF := Transition.next.inj (first.symm.trans setup.frozen.step)
  have equalV := Transition.next.inj (second.symm.trans setup.variant.step)
  have frameF := congrArg Config.frame equalF
  have frameV := congrArg Config.frame equalV
  apply inout_cell_root_coincidence setup.entry.entries borrow member
  · simpa only [frameF] using source
  · simpa only [frameV] using target

theorem no_preparedPair_of_inout_mismatch
    (first : step lexerS3 c = .next enteredF) (second : step q d = .next enteredV)
    (borrow : Param.inout names ∈ fn.params) (member : name ∈ names)
    (source : enteredF.frame.binding name = .ok b)
    (target : enteredV.frame.binding name = .ok e)
    (coincides : b.cell = b.root) (separate : e.cell ≠ e.root) :
    ¬ Nonempty (PreparedPair q fn vn P c d) := by
  rintro ⟨setup⟩
  exact separate ((preparedPair_inout_coincidence setup first second borrow member source target).mp coincides)

/-- Specialization to the unchanged scan and its real eight-field lexical
state borrow. ScanMetadata leaves root identity abstract by design. -/
theorem no_scan_preparedPair_of_root_mismatch (start finish : Nat)
    (first : step lexerS3 c = .next
      (RootSplit.IndentScan.scanCallee af parentF slotsF badF start finish))
    (second : step q d = .next
      (RootSplit.IndentScan.scanCallee av parentV slotsV badV start finish))
    (coincides : slotsF.ntok = slotsF.root) (separate : slotsV.ntok ≠ slotsV.root) :
    ¬ Nonempty (PreparedPair q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre c d) := by
  apply no_preparedPair_of_inout_mismatch first second
    (names := LexState.names "s@1319") (name := "s@1319.ntok")
    (by decide) (by decide) (by rfl) (by rfl)
  · exact coincides
  · exact separate

#print axioms root_sync_relabel_separates
#print axioms sync_normalize_private_root
#print axioms preparedPair_inout_coincidence
#print axioms no_scan_preparedPair_of_root_mismatch
end S4Shape.Callee
