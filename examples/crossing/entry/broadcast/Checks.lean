-- @ref LLP 0049.017.013.014#word-sources
-- From llvm-mc, including a reserved physical source and a non-word shape.
example : Quad.decode 0x4e0404e3 = some (.broadcast 3 156) ∧
    Quad.decode 0x4e0c0685 = some (.broadcast 5 209) ∧
    Quad.decode 0x4e1406b5 = some (.broadcast 21 214) ∧
    Quad.decode 0x4e1c07ff = some (.broadcast 31 255) ∧
    Quad.decode 0x4e040ce3 = some (.broadcast 3 7) ∧
    Quad.decode 0x4e040500 = none ∧ Quad.decode 0x4e040408 = none ∧
    Quad.decode 0x4e020400 = none ∧ Quad.decode 0x0e040400 = none ∧
    Quad.decode 0x4e040000 = none := by decide +kernel

-- Only the source lane is live. Destination aliases it. A physical
-- clobber on the vector is necessary, even if the source is the same.
private def incoming : Env := [(255,.data (.lit 19)),(15,.data (.lit 11))]
private def readLanes (r : Env) := ([252,253,254,255].mapM (datum r) : Option (List E))

private def groupRun (word : Nat) (writes : List Nat) := do
  let op ← Quad.decode word
  let f ← Batch.File.math {regs := incoming} writes none op
  readLanes f.regs

private def singleRun (word : Nat) (writes : List Nat) := do
  let op ← Quad.decode word
  Quad.apply writes 0 false incoming 0 (fun env _ => do
    return .done (.lit 0) (.lit 0) (← readLanes env)) op

example : groupRun 0x4e1c07ff [63] = some (List.replicate 4 (.lit 19)) ∧
    singleRun 0x4e1c07ff [63] =
      some (.done (.lit 0) (.lit 0) (List.replicate 4 (.clip (.lit 19)))) ∧
    groupRun 0x4e1407ff [63] = none ∧ singleRun 0x4e1407ff [63] = none ∧
    groupRun 0x4e1c07ff [31] = none ∧ singleRun 0x4e1c07ff [31] = none := by
  decide +kernel

-- Distinct registers require the destination grant only. The source
-- slot is a word view, never a grant on v31 or a W register.
private def moved (writes : List Nat) := do
  let op ← Quad.decode 0x4e1c07fe
  let f ← Batch.File.math {regs := incoming} writes none op
  [248,249,250,251].mapM (datum f.regs)

example : moved [62] = some (List.replicate 4 (.lit 19)) ∧ moved [63] = none := by
  decide +kernel

-- The grouped evaluator may fold the proved count. The single-view
-- evaluator clips a word. These observations agree for every count
-- satisfying the hypothesis, including arithmetic that wraps.
private def term : E := .calc .plus (.sample 2) (.calc .plus (.arg 1) (.lit 4294967295))
private def symbolic : Env := [(255,.data term)]
private def evaluated (n : Nat) := do
  let v ← Batch.File.math {regs := symbolic} [63] (some n) (.broadcast 31 255)
  readLanes v.regs

example : evaluated 2 = some (List.replicate 4 (.calc .plus (.sample 2) (.lit 1))) ∧
    Quad.apply [63] 0 false symbolic 0 (fun env _ => do
      return .done (.lit 0) (.lit 0) (← readLanes env)) (.broadcast 31 255) =
      some (.done (.lit 0) (.lit 0) (List.replicate 4 (.clip term))) := by decide +kernel

example (x : E) (n : Nat) (a m : Inputs) (h : a 1 = BitVec.ofNat 32 n) :
    (Batch.Counts.fold (some n) x).eval a m = (E.clip x).eval a m :=
  Batch.Counts.reduced m h x

-- All architectural encodings, including both fields in the ABI
-- exclusion. The immediate is not a third register.
example : ∀ d a : Fin 32, ∀ j : Fin 4,
    Quad.decode (0x4e040400 + 524288*j.val + (32*a.val+d.val)) =
      (if (d.val < 8 ∨ 16 ≤ d.val) ∧ (a.val < 8 ∨ 16 ≤ a.val)
       then some (.broadcast d.val (128 + 4*a.val + j.val)) else none) := by
  decide +kernel
