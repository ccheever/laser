import Tile.Semantics

namespace Tile.IR

open Scalar (Value)

-- @ref LLP 0010#574-if-the-tile-compiler-is-built — [inferred] lift output ownership to successful reference evaluations and program schedules.

def evalCell (k : Kernel) (name : String) (shape tile : Shape) (p : Output.Point) :
    Except String Value := do
  let t ← evalOutput k name shape tile p.pm p.pn
  t.get p.i p.j

/-- The semantic success premise includes the validator's grid/ownership
condition. It does not assume coverage, uniqueness, or schedule independence.
Runtime arithmetic must succeed for every valid local output coordinate. -/
structure Successful (k : Kernel) (name : String) (shape tile : Shape) where
  rows_positive : 0 < tile.1
  cols_positive : 0 < tile.2
  grid : k.grid = (Output.gridSize shape.1 tile.1, Output.gridSize shape.2 tile.2)
  cells : Output.Point → Value
  evaluated : ∀ p, Output.Valid shape.1 shape.2 tile.1 tile.2 p →
    evalCell k name shape tile p = .ok (cells p)

/-- Construct the semantic run directly from successful evaluator calls;
neither a choice oracle nor a supplied mathematical output function is needed. -/
def Successful.ofTotal {k : Kernel} {name : String} {shape tile : Shape}
    (hrows : 0 < tile.1) (hcols : 0 < tile.2)
    (hgrid : k.grid = (Output.gridSize shape.1 tile.1, Output.gridSize shape.2 tile.2))
    (total : ∀ p, Output.Valid shape.1 shape.2 tile.1 tile.2 p →
      ∃ v, evalCell k name shape tile p = .ok v) : Successful k name shape tile where
  rows_positive := hrows
  cols_positive := hcols
  grid := hgrid
  cells := fun p => (evalCell k name shape tile p).toOption.getD (Scalar.zero .f32)
  evaluated := by
    intro p hp
    obtain ⟨v, hv⟩ := total p hp
    simp [hv, Except.toOption]

/-- It suffices that each grid program evaluates its checked output store.
Shape, storage length, and local-cell success follow from evalOutput itself. -/
def Successful.ofPrograms {k : Kernel} {name : String} {shape tile : Shape}
    (hrows : 0 < tile.1) (hcols : 0 < tile.2)
    (hgrid : k.grid = (Output.gridSize shape.1 tile.1, Output.gridSize shape.2 tile.2))
    (total : ∀ pm pn, pm < k.grid.1 → pn < k.grid.2 →
      ∃ t, evalOutput k name shape tile pm pn = .ok t) : Successful k name shape tile :=
  .ofTotal hrows hcols hgrid (by
    intro p hp
    have hm : p.pm < k.grid.1 := by simpa [hgrid] using hp.1
    have hn : p.pn < k.grid.2 := by simpa [hgrid] using hp.2.1
    obtain ⟨t, ht⟩ := total p.pm p.pn hm hn
    have hw := evalOutput_wellFormed ht
    obtain ⟨v, hv⟩ := t.get_total (by simpa [hw.1] using hp.2.2.1)
      (by simpa [hw.1] using hp.2.2.2.1) (by simpa [hw.1] using hw.2)
    exact ⟨v, by simpa [evalCell, ht, Bind.bind, Except.bind] using hv⟩)

/-- An actual successful store of an in-bounds cell, identified by program
and local coordinates. The value comes from evalCode, not an arbitrary buffer. -/
def Writes (k : Kernel) (name : String) (shape tile : Shape)
    (p : Output.Point) (r c : Nat) (v : Value) : Prop :=
  Output.Valid shape.1 shape.2 tile.1 tile.2 p ∧
  Output.address tile.1 tile.2 p = (r,c) ∧ evalCell k name shape tile p = .ok v

theorem whole_kernel_exactly_once {k : Kernel} {name : String} {shape tile : Shape}
    (run : Successful k name shape tile) {r c : Nat} (hr : r < shape.1) (hc : c < shape.2) :
    ∃ p v, Writes k name shape tile p r c v ∧ outputAt k name shape tile r c = .ok v ∧
      ∀ q w, Writes k name shape tile q r c w → q = p ∧ w = v := by
  obtain ⟨p, hp, ha, unique⟩ := Output.exactly_one_owner run.rows_positive run.cols_positive hr hc
  have ho := Output.owner_valid run.rows_positive run.cols_positive hr hc
  have hop : Output.owner tile.1 tile.2 r c = p :=
    unique _ ho (Output.owner_address ..)
  refine ⟨p, run.cells p, ⟨hp, ha, run.evaluated p hp⟩, ?_, ?_⟩
  · have he := run.evaluated _ ho
    have hd : outputAt k name shape tile r c = .ok (run.cells (Output.owner tile.1 tile.2 r c)) := by
      simpa [outputAt, evalCell, Output.owner, show ¬ r ≥ shape.1 by omega,
        show ¬ c ≥ shape.2 by omega] using he
    simpa only [hop] using hd
  · intro q w hq
    have eq := unique q hq.1 hq.2.1
    subst q
    exact ⟨rfl, Except.ok.inj (hq.2.2.symm.trans (run.evaluated p hp))⟩

abbrev OutputBuffer := Nat → Nat → Value
abbrev Program := Nat × Nat

/-- A program's masked rectangular store, evaluated pointwise. Quotient and
remainder are exactly the inverse of pid*tile+local, as proved in Output.
Out-of-bounds cells keep their old value. -/
def writeProgram (shape tile : Shape) (cells : Output.Point → Value)
    (buffer : OutputBuffer) (pid : Program) : OutputBuffer := fun r c =>
  if r < shape.1 ∧ c < shape.2 ∧ pid = (r/tile.1, c/tile.2) then
    cells ⟨pid.1, pid.2, r%tile.1, c%tile.2⟩
  else buffer r c

/-- This update stores the same bits as the evaluated IR store at its owned
address. Thus the scheduling theorem below applies to semantic output tiles. -/
theorem masked_store_matches {k : Kernel} {name : String} {shape tile : Shape}
    (run : Successful k name shape tile) (initial : OutputBuffer)
    {p : Output.Point} (hp : Output.Valid shape.1 shape.2 tile.1 tile.2 p) :
    let (r,c) := Output.address tile.1 tile.2 p
    evalCell k name shape tile p =
      .ok (writeProgram shape tile run.cells initial (p.pm,p.pn) r c) := by
  have hr := hp.2.2.2.2.1
  have hc := hp.2.2.2.2.2
  have ho := Output.owner_valid run.rows_positive run.cols_positive hr hc
  have he : Output.owner tile.1 tile.2 (Output.address tile.1 tile.2 p).1
      (Output.address tile.1 tile.2 p).2 = p :=
    Output.address_injective run.rows_positive run.cols_positive ho hp (Output.owner_address ..)
  have hpm := congrArg Output.Point.pm he
  have hpn := congrArg Output.Point.pn he
  have hi := congrArg Output.Point.i he
  have hj := congrArg Output.Point.j he
  dsimp [Output.owner] at hpm hpn hi hj
  simpa [writeProgram, hr, hc, hpm, hpn, hi, hj] using run.evaluated p hp

theorem program_stores_commute (shape tile : Shape) (cells : Output.Point → Value)
    (buffer : OutputBuffer) (p q : Program) :
    writeProgram shape tile cells (writeProgram shape tile cells buffer p) q =
      writeProgram shape tile cells (writeProgram shape tile cells buffer q) p := by
  funext r c
  by_cases hp : r < shape.1 ∧ c < shape.2 ∧ p = (r/tile.1,c/tile.2)
  · by_cases hq : r < shape.1 ∧ c < shape.2 ∧ q = (r/tile.1,c/tile.2)
    · have eq : p = q := hp.2.2.trans hq.2.2.symm
      subst q
      rfl
    · simp only [writeProgram, ite_eq_left hp, ite_eq_right hq]
  · by_cases hq : r < shape.1 ∧ c < shape.2 ∧ q = (r/tile.1,c/tile.2)
    · simp only [writeProgram, ite_eq_right hp, ite_eq_left hq]
    · simp only [writeProgram, ite_eq_right hp, ite_eq_right hq]

def execute (shape tile : Shape) (cells : Output.Point → Value)
    (order : List Program) (initial : OutputBuffer) : OutputBuffer :=
  order.foldl (writeProgram shape tile cells) initial

theorem program_order_independent {k : Kernel} {name : String} {shape tile : Shape}
    (run : Successful k name shape tile) (initial : OutputBuffer)
    {first second : List Program} (reorder : first.Perm second) :
    execute shape tile run.cells first initial = execute shape tile run.cells second initial := by
  exact reorder.foldl_eq' (fun p _ q _ buffer => program_stores_commute shape tile run.cells buffer p q) initial

theorem execute_at (shape tile : Shape) (cells : Output.Point → Value)
    (order : List Program) (initial : OutputBuffer) {r c : Nat}
    (hr : r < shape.1) (hc : c < shape.2) :
    execute shape tile cells order initial r c =
      if (r/tile.1,c/tile.2) ∈ order then cells (Output.owner tile.1 tile.2 r c) else initial r c := by
  induction order generalizing initial with
  | nil => simp [execute]
  | cons p rest ih =>
    change execute shape tile cells rest (writeProgram shape tile cells initial p) r c = _
    rw [ih]
    by_cases ht : (r/tile.1,c/tile.2) ∈ rest
    · simp [ht]
    · by_cases hp : p = (r/tile.1,c/tile.2)
      · subst p
        simp [ht, writeProgram, hr, hc, Output.owner]
      · have hn : (r/tile.1,c/tile.2) ≠ p := Ne.symm hp
        simp [ht, hp, hn, writeProgram, hr, hc]

/-- Every complete program schedule realizes the denotational output. No
assumption about the initial output contents is needed. -/
theorem complete_schedule_output {k : Kernel} {name : String} {shape tile : Shape}
    (run : Successful k name shape tile) (initial : OutputBuffer) (order : List Program)
    (complete : ∀ pm pn, pm < k.grid.1 → pn < k.grid.2 → (pm,pn) ∈ order)
    {r c : Nat} (hr : r < shape.1) (hc : c < shape.2) :
    outputAt k name shape tile r c = .ok (execute shape tile run.cells order initial r c) := by
  have hm := Output.quotient_in_grid run.rows_positive hr
  have hn := Output.quotient_in_grid run.cols_positive hc
  have hmem : (r/tile.1,c/tile.2) ∈ order := by
    apply complete
    · simpa [run.grid] using hm
    · simpa [run.grid] using hn
  rw [execute_at shape tile run.cells order initial hr hc, ite_eq_left hmem]
  simpa [outputAt, evalCell, Output.owner, show ¬ r ≥ shape.1 by omega,
    show ¬ c ≥ shape.2 by omega] using
    run.evaluated _ (Output.owner_valid run.rows_positive run.cols_positive hr hc)

end Tile.IR
