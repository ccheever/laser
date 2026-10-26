import S4Shape.V2.Local

-- @ref LLP 0002.003#118-s4-the-route — split execution/progress, exact values, and exact byte effects without changing their common witnesses.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

structure PairedRuns (fn vn : Function) (af av : EntryInput) (c d : Config) where
  frozenValues : List Value
  variantValues : List Value
  frozenExit : Config
  variantExit : Config
  frozenFuel : Nat
  variantFuel : Nat
  frozenRun : Segment lexerS3 fn.body c .returned frozenValues frozenExit frozenFuel
  variantRun : Segment shapeProgram vn.body d .returned variantValues variantExit variantFuel
  frozenSafe : AccessSafe lexerS3 af frozenFuel { c with todo := .stmt fn.body :: c.todo }
  variantSafe : AccessSafe shapeProgram av variantFuel { d with todo := .stmt vn.body :: d.todo }
  frozenImmutable : ImmutablePreserved lexerS3 af c.state.mem frozenExit.state.mem
  variantImmutable : ImmutablePreserved shapeProgram av d.state.mem variantExit.state.mem

/-- The three row families use identical entry quantifiers and actual executions. -/
def AtEntries (fn vn : Function) (P : EntryInput → Config → Prop)
    (Q : ∀ (af av : EntryInput) (c d : Config), EntryPair fn vn (Public af) c d → Prop) : Prop :=
  ∀ af av c d, P af c → ∀ entries : EntryPair fn vn (Public af) c d,
    FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem →
    InputContract shapeProgram av d.state.mem → PoolsReady av d → Q af av c d entries

def Completes (fn vn : Function) (P : EntryInput → Config → Prop) : Prop :=
  AtEntries fn vn P (fun af av c d _ => Nonempty (PairedRuns fn vn af av c d))

def ValuesAgree (fn vn : Function) (P : EntryInput → Config → Prop) : Prop :=
  AtEntries fn vn P (fun af av c d entries => ∀ runs : PairedRuns fn vn af av c d,
    runs.frozenValues = runs.variantValues ∧
    (∀ name ∈ fn.params.flatMap paramNames,
      runs.frozenExit.frame.read runs.frozenExit.state name =
        runs.variantExit.frame.read runs.variantExit.state name) ∧
    ∀ cell, entries.cells.owns cell →
      runs.frozenExit.state.cells cell = runs.variantExit.state.cells (entries.cells.rename cell))

def MemoryAgrees (fn vn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name) : Prop :=
  AtEntries fn vn P (fun af av c d _ => ∀ runs : PairedRuns fn vn af av c d,
    PublicEqual (Public af) runs.frozenExit runs.variantExit ∧
    Effect fn c runs.frozenExit (writes af c) mutable ∧
    Effect vn d runs.variantExit (writes af c) mutable)

/-- Each independent row is about the same finite executions, so assembly cannot
pair a value witness from one execution with a byte witness from another. -/
theorem function_assembly (fn vn : Function) (P : EntryInput → Config → Prop)
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (complete : Completes fn vn P) (values : ValuesAgree fn vn P)
    (memory : MemoryAgrees fn vn P writes mutable) :
    FunctionRefines fn vn P writes mutable := by
  intro af av c d pre entries same contract pools
  obtain ⟨runs⟩ := complete af av c d pre entries same contract pools
  obtain ⟨eq, formals, cells⟩ := values af av c d pre entries same contract pools runs
  obtain ⟨bytes, effectF, effectV⟩ := memory af av c d pre entries same contract pools runs
  refine ⟨runs.frozenValues, runs.frozenExit, runs.variantExit, runs.frozenFuel, runs.variantFuel,
    runs.frozenRun, ?_, runs.frozenSafe, runs.variantSafe,
    runs.frozenImmutable, runs.variantImmutable, bytes, formals, cells, effectF, effectV⟩
  rw [eq]
  exact runs.variantRun

#print axioms function_assembly
end S4Shape.V2
