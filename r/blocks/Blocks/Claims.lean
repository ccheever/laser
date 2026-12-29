import Blocks.Core
/-!
# What has to be shown

Written on 2026-12-22 before any checker. When 1 to 3 were proved, on the same day, they were made more general: they no longer ask for
room behind the indexes, a loop may have blocks of several sizes, and 5 was added. `written-first.txt` has the hash of the first version.
-/
namespace Blocks

/-- Nobody who runs the program can tell these apart. After a `return` the variables are gone. -/
structure Same (a b : St Γ) : Prop where
  out : a.out = b.out
  mem : a.mem = b.mem
  len : a.len = b.len
  var : a.out = .go → a.var = b.var

/-- The three rows of the table in LLP 0068.000, for one block from any state at all. -/
def BlockOK (k : Nat) (b : Block Γ) (body : List (Step Γ)) : Prop :=
  ∀ i σ, σ.out = .go →
    match (b i σ).out with
    | .stop _ => Same { b i σ with out := .go } σ
    | _ => Same (b i σ) (turns body k i σ)

/-- It does what the plain loop does, from every state that a loop from `lo` on can be in. -/
def Right (lo : Nat) (body : List (Step Γ)) (d : Does Γ) : Prop :=
  ∀ n i σ, lo ≤ i → (∃ σ₀, turns body (i - lo) lo σ₀ = σ) → Same (d n i σ) (turns body n i σ)

/-- 1. If the checker says yes, the block is right. `verdict` gets the certificates of a solver that nobody has to trust. -/
def Claim1 (verdict : {Γ : Sig} → Nat → List (Step Γ) → List (Step Γ) → List String → Bool) : Prop :=
  ∀ {Γ : Sig} k (block body : List (Step Γ)) certs, verdict k block body certs = true → BlockOK k (fun i => once i block) body

/-- 2. A loop with right blocks does what the plain loop does. That `blocks` has an end is shown where it is defined. -/
def Claim2 : Prop :=
  ∀ {Γ : Sig} lo k (b : Block Γ) (body : List (Step Γ)) rest, BlockOK k b body → Right lo body rest → Right lo body (blocks k b rest)

/-- 3. And with an early start, if the body neither writes nor sets anything. -/
def Claim3 (still : {Γ : Sig} → List (Step Γ) → Bool) : Prop :=
  ∀ {Γ : Sig} lo k (b : Block Γ) (body : List (Step Γ)) rest, BlockOK k b body → still body = true → Right lo body rest →
    Right lo body (last lo k b rest)

/-- 4. The compiler's own block is right for every body that it takes. -/
def Claim4 : Prop :=
  ∀ {Γ : Sig} k (body : List (Step Γ)), takes body = true → BlockOK k (many k body) body

/-- 5. All together: **if the judge says yes, the loop that runs does what the plain loop does**, for any number of turns, from any state. -/
def Claim5 (yes : {Γ : Sig} → Loop Γ → List (List String) → Bool) : Prop :=
  ∀ {Γ : Sig} (l : Loop Γ) certs, yes l certs = true → ∀ n lo σ, Same (l.run n lo σ) (turns l.body n lo σ)

end Blocks
