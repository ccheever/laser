import Derive.Serial
import Derive.Bulk

/-!
[inferred] The certificate interface of LLP 0006.043 §3.3 and its library
lemma statements. Statements only: each lemma is a `def …Statement : Prop`
for a later proof lane. (a)–(d) are the RFC's; (e)–(j) are what the JSON
block algorithm also needs, recorded as deviations in NOTES.md.

-- @ref LLP 0006.043#33-the-certificate-a-small-object-to-find-finite-obligations-to-check — certificate parts, obligations, library lemmas
-/
namespace Derive

/-! ## Rung 3: a small monoid -/

/-- The rung-3 certificate for a step `σ → α → σ`. `emit` and the end-of-input
rule are the reference's own (`Serial.emit`, `Serial.accept`): since the
reference is written in `Serial` form, the RFC's "emit and finish agree"
obligation is definitional and is not repeated here. -/
structure MonoidCert (σ α M : Type) where
  op : M → M → M
  e : M
  h : α → M
  /-- `m` can be the summary of a segment of length `ℓ`. -/
  valid : M → Nat → Bool
  act : σ → M → σ
  /-- The input-length bound, from the reference's contract. -/
  N : Nat

namespace MonoidCert
variable {σ α M : Type} (C : MonoidCert σ α M)

/-- The per-kernel obligations of §3.3. Each quantifies over fixed-width
values and lengths `≤ N`; none contains a loop. -/
structure Obligations (step : σ → α → σ) : Prop where
  valid_e : C.valid C.e 0
  valid_h : ∀ a, C.valid (C.h a) 1
  valid_op : ∀ m n l k, l + k ≤ C.N → C.valid m l → C.valid n k → C.valid (C.op m n) (l + k)
  assoc : ∀ m n o l k j, l + k + j ≤ C.N → C.valid m l → C.valid n k → C.valid o j →
    C.op (C.op m n) o = C.op m (C.op n o)
  e_left : ∀ m l, l ≤ C.N → C.valid m l → C.op C.e m = m
  e_right : ∀ m l, l ≤ C.N → C.valid m l → C.op m C.e = m
  act_e : ∀ s, C.act s C.e = s
  act_op : ∀ s m n l k, l + k ≤ C.N → C.valid m l → C.valid n k →
    C.act s (C.op m n) = C.act (C.act s m) n
  act_h : ∀ s a, C.act s (C.h a) = step s a

end MonoidCert

/-- An order-preserving grouping of a segment: a binary tree whose in-order
leaves are the segment, with `empty` for the empty segment. Every reduction
or scan schedule (left fold, balanced tree, per-block then across blocks,
Blelloch) computes each of its results as `reduce` of some grouping. -/
inductive Grouping (α : Type) where
  | empty
  | leaf (a : α)
  | node (l r : Grouping α)

namespace Grouping
variable {α : Type}

def leaves : Grouping α → List α
  | empty => []
  | leaf a => [a]
  | node l r => l.leaves ++ r.leaves

def reduce {σ M : Type} (C : MonoidCert σ α M) : Grouping α → M
  | empty => C.e
  | leaf a => C.h a
  | node l r => C.op (l.reduce C) (r.reduce C)

end Grouping

/-- (a) The fold of `step` from any state equals `act` of the reduction, for
every grouping of a segment within the bound. -/
def foldReduceStatement : Prop :=
  ∀ (σ α M : Type) (C : MonoidCert σ α M) (step : σ → α → σ), C.Obligations step →
    ∀ (g : Grouping α) (s : σ), g.leaves.length ≤ C.N →
      g.leaves.foldl step s = C.act s (g.reduce C)

/-- (b) Exclusive scan: if `p i` is any grouping of the first `i` elements, the
state before position `i` is `act init (p i)`, and so the reference's emitted
positions are exactly those where `emit` holds of that state. -/
def scanStatement : Prop :=
  ∀ (σ α M : Type) (R : Serial σ α) (C : MonoidCert σ α M), C.Obligations R.step →
    ∀ (xs : List α) (p : Nat → Grouping α), xs.length ≤ C.N →
      (∀ i, i ≤ xs.length → (p i).leaves = xs.take i) →
      (∀ i, i ≤ xs.length → R.before xs i = C.act R.init ((p i).reduce C)) ∧
      (R.scan R.init 0 #[] xs).2.toList =
        (xs.zipIdx.filter fun (a, i) => R.emit (C.act R.init ((p i).reduce C)) a).map (·.2)

/-! ## Staged composition -/

/-- A stage: a fold that also gives each element an output from the state
before it (a Mealy machine). Stage `k + 1` reads stage `k`'s outputs. -/
structure Stage (σ α β : Type) where
  step : σ → α → σ
  out : σ → α → β

namespace Stage
variable {σ τ α β γ : Type}

def outs (S : Stage σ α β) : σ → List α → List β
  | _, [] => []
  | s, a :: as => S.out s a :: S.outs (S.step s a) as

def compose (A : Stage σ α β) (B : Stage τ β γ) : Stage (σ × τ) α γ where
  step st a := (A.step st.1 a, B.step st.2 (A.out st.1 a))
  out st a := B.out st.2 (A.out st.1 a)

end Stage

/-- (c) Staged composition: the composed fold is the second stage run on the
first stage's outputs. With (b) per stage, a reference whose step factors
through `compose` gets a certificate per stage instead of one for the product. -/
def composeStatement : Prop :=
  ∀ (σ τ α β γ : Type) (A : Stage σ α β) (B : Stage τ β γ) (s : σ) (t : τ) (xs : List α),
    (A.compose B).outs (s, t) xs = B.outs t (A.outs s xs) ∧
    xs.foldl (A.compose B).step (s, t) = (xs.foldl A.step s, (A.outs s xs).foldl B.step t)

/-! ## Rung 2: a bounded window -/

/-- The rung-2 certificate: the state is a function of the last `k` elements,
with `pad` standing in before the start of input. -/
structure WindowCert (σ α : Type) where
  k : Nat
  pad : α
  /-- Applied to windows of length `k`, oldest first. -/
  stateOf : List α → σ

/-- The initial-padding obligation and the one step obligation. -/
structure WindowCert.Obligations {σ α : Type} (W : WindowCert σ α) (init : σ)
    (step : σ → α → σ) : Prop where
  pad_init : W.stateOf (List.replicate W.k W.pad) = init
  shift : ∀ w a, w.length = W.k → W.stateOf ((w ++ [a]).drop 1) = step (W.stateOf w) a

/-- (d) The state before position `i` is `stateOf` of the `k` elements before
it, padded at the start of input. -/
def windowStatement : Prop :=
  ∀ (σ α : Type) (W : WindowCert σ α) (init : σ) (step : σ → α → σ), W.Obligations init step →
    ∀ (xs : List α) (i : Nat), i ≤ xs.length →
      (xs.take i).foldl step init = W.stateOf ((List.replicate W.k W.pad ++ xs.take i).drop i)

/-! ## Beyond §3.3: what a word-parallel block kernel also needs -/

/-- A one-bit-state stage computed for `W` lanes at once: bit `i` of `S` is the
state before lane `i`, given carry `c` before lane 0. Local: each conjunct
mentions two adjacent lanes, so for fixed `W` it is a loop-free bit-vector
formula. -/
def PackedScan {α : Type} (W : Nat) (step : Bool → α → Bool) (xs : Nat → α) (c : Bool)
    (S : BitVec W) : Prop :=
  (0 < W → S.getLsbD 0 = c) ∧ ∀ i, i + 1 < W → S.getLsbD (i + 1) = step (S.getLsbD i) (xs i)

/-- (e) Packed scan: local consistency gives every lane's state as the fold
over the lanes before it. The induction over lanes lives here, once. -/
def packedScanStatement : Prop :=
  ∀ (α : Type) (W : Nat) (step : Bool → α → Bool) (xs : Nat → α) (c : Bool) (S : BitVec W),
    PackedScan W step xs c S →
      ∀ i, i < W → S.getLsbD i = ((List.range i).map xs).foldl step c

/-- (f) Lane packing: `pack` puts `f` of element `i` in bit `i`. -/
def packStatement : Prop :=
  ∀ (α : Type) (f : α → Bool) (blk : Vector α 64) (i : Nat) (h : i < 64),
    (Bulk.pack f blk).getLsbD i = f blk[i]

/-- (g) Compaction: extraction appends the set bits' positions in increasing
order, offset by `base`, while `base + 64` fits in 32 bits. -/
def extractStatement : Prop :=
  ∀ (base : BitVec 32) (m : Bulk.Mask) (acc : Array (BitVec 32)), base.toNat + 64 ≤ 2 ^ 32 →
    (Bulk.extract base m acc).toList.map BitVec.toNat =
      acc.toList.map BitVec.toNat ++
        ((List.range 64).filter (m.getLsbD ·)).map (base.toNat + ·)

/-- (j) The valid-position mask has lane `i` set exactly below `r`. -/
def validMaskStatement : Prop :=
  ∀ r i, i < 64 → (Bulk.validMask r).getLsbD i = decide (i < r)

/-- (i) Simulation: a map of states that commutes with one step commutes with
the fold. It moves a reference onto its staged form (`Stage.compose`). -/
def simulationStatement : Prop :=
  ∀ (σ τ α : Type) (f : σ → τ) (step : σ → α → σ) (step' : τ → α → τ),
    (∀ s a, f (step s a) = step' (f s) a) →
      ∀ s (xs : List α), f (xs.foldl step s) = xs.foldl step' (f s)

/-- A block step refines 64 steps of `R`: from related carry and state, with
the block's elements at or after `r` equal to `pad`, it refuses exactly when
`R`'s sticky failure flag is set after the block; otherwise the new carry is
related to the state after the block, and the index mask is `R.emit` on the
first `r` lanes. Loop-free apart from the 64-step fold, which unrolls. -/
def BlockRefines {σ α κ : Type} (R : Serial σ α) (failed : σ → Bool) (rel : κ → σ → Prop)
    (pad : α) (f : Bulk.BlockStep κ α) : Prop :=
  ∀ (c : κ) (s : σ) (blk : Vector α 64) (r : Nat), 0 < r → r ≤ 64 → rel c s →
    failed s = false → (∀ i (h : i < 64), r ≤ i → blk[i] = pad) →
      let xs := blk.toList
      let after := xs.foldl R.step s
      (f c blk (Bulk.validMask r)).2.2 = failed after ∧
      (failed after = false → rel (f c blk (Bulk.validMask r)).1 after) ∧
      ∀ i, i < 64 → (f c blk (Bulk.validMask r)).2.1.getLsbD i =
        (decide (i < r) && R.emit ((xs.take i).foldl R.step s) (xs.getD i pad))

/-- Padding is invisible to the end-of-input rule: it emits nothing and
leaves the projection `π` that `accept` and `failed` read unchanged. -/
def PadNeutral {σ α τ : Type} (R : Serial σ α) (pad : α) (π : σ → τ) : Prop :=
  ∀ s, R.emit s pad = false ∧ π (R.step s pad) = π s

/-- (h) Blocked refinement: a refining block step, run by `Bulk.run`, gives the
reference's result on every input within 32-bit positions. Premises: `failed`
is sticky and refuses; `emitted` records whether any position was emitted;
padding is neutral; the block finish agrees with `accept` on related states.
The induction over blocks lives here, once. -/
def blockedStatement : Prop :=
  ∀ (σ α κ τ : Type) (R : Serial σ α) (failed emitted : σ → Bool) (rel : κ → σ → Prop)
    (pad : α) (π : σ → τ) (c₀ : κ) (f : Bulk.BlockStep κ α) (finish : κ → Bool → Bool),
    BlockRefines R failed rel pad f → PadNeutral R pad π →
    (∀ s a, failed s = true → failed (R.step s a) = true) →
    (∀ s, failed s = true → R.accept s = false) →
    (∀ s t, π s = π t → failed s = failed t ∧ emitted s = emitted t ∧ R.accept s = R.accept t) →
    emitted R.init = false → (∀ s a, emitted (R.step s a) = (emitted s || R.emit s a)) →
    (∀ c s, rel c s → failed s = false → finish c (emitted s) = R.accept s) →
    rel c₀ R.init → failed R.init = false →
    ∀ xs : List α, xs.length + 64 ≤ 2 ^ 32 → Bulk.run pad c₀ f finish xs = R.run xs

end Derive
