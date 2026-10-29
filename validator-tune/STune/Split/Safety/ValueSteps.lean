import STune.Split.Safety.Table
import STune.Split.Safety.Heap
import STune.Split.Safety.Equality

/-! [inferred] Loads receive a shared name only after proving the demanded
read equal. Dead register results need no equation. Valuation extensions
preserve all previously checked scalar terms.
-- @ref LLP 0002.003#34-producers — connect optional instruction results to the live scalar interpretation.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def adrValue (a : EntryInput) (index : Nat) : Addr :=
  a.imageBase+BitVec.ofNat 64 (4*index)+(match Certificate.source index with | .adr false _ off => off | _ => 0)

def Bases (a : EntryInput) (environment : Variable → Addr) : Prop :=
  environment ⟨3,0,0⟩ = a.imageBase ∧ ∀ index, environment ⟨4,index,0⟩ = adrValue a index

theorem bases_extend (a : EntryInput) (environment fresh : Variable → Addr) (index : Nat)
    (bases : Bases a environment) : Bases a (SClean.Interpretation.extend environment index fresh) := by
  constructor
  · simpa [SClean.Interpretation.extend,SClean.Interpretation.fixed] using bases.1
  · intro coordinate
    simpa [SClean.Interpretation.extend,SClean.Interpretation.fixed] using bases.2 coordinate

theorem meaning_update (before after : List Nat) (values : Nat → Term) (environment nextEnvironment : Variable → Addr)
    (frame : Addr) (source target : Arm64.State) (location : Nat) (term : Term) (value : Addr)
    (holds : Meaning before values environment frame source)
    (bounded : RegisterBounds after)
    (carry : ∀ q ∈ after, q ≠ location → q ∈ before)
    (stack : location ≠ 33)
    (preserved : ∀ q, q < 34 → (values q).eval nextEnvironment = (values q).eval environment)
    (views : ∀ q, q < 34 → SClean.Interpretation.view frame target q =
      if q = location then value else SClean.Interpretation.view frame source q)
    (result : location ∈ after → term.eval nextEnvironment = value) :
    Meaning after (Replay.update values location term) nextEnvironment frame target := by
  intro q member allowed
  have bound : q < 34 := member.elim (fun present => (bounded q present).1) (fun equal => by omega)
  rw [views q bound]
  unfold Replay.update
  by_cases hit : q = location
  · subst q
    rw [if_pos rfl,if_pos rfl]
    exact result (member.resolve_right stack)
  · rw [if_neg hit,if_neg hit,preserved q bound]
    exact holds q (member.elim (fun present => Or.inl (carry q present hit)) Or.inr) allowed

theorem writeX_view (frame : Addr) (state : Arm64.State) (destination : Reg) (value : Addr)
    (physical : destination.toNat < 31) (nextPC : Addr) (q : Nat) :
    SClean.Interpretation.view frame {state.writeX destination value with pc := nextPC} q =
      if q = destination.toNat then value else SClean.Interpretation.view frame state q := by
  unfold SClean.Interpretation.view SPromote.WordView.view
  by_cases stack : q = 33
  · subst q
    simp [Arm64.State.writeX,physical,show (33 : Nat) ≠ destination.toNat by omega]
  · simp only [stack,↓reduceIte,Arm64.State.writeX,physical,↓reduceDIte]
    by_cases hit : q = destination.toNat
    · subst q
      simp [physical]
    · by_cases register : q < 31
      · simp [register,hit]
      · simp [register,hit]

theorem meaning_load (before after : List Nat) (values : Nat → Term) (environment nextEnvironment : Variable → Addr)
    (frame : Addr) (state : Arm64.State) (size : Size) (destination base : Reg) (mode : Address) (term : Term)
    (holds : Meaning before values environment frame state) (bounded : RegisterBounds after)
    (carry : ∀ q ∈ after, q ≠ destination.toNat → q ∈ before)
    (scalar : size ≠ .q) (physical : destination.toNat < 31)
    (noWriteback : (Arm64.address state base mode).2 = none)
    (preserved : ∀ q, q < 34 → (values q).eval nextEnvironment = (values q).eval environment)
    (result : destination.toNat ∈ after → term.eval nextEnvironment =
      (state.mem.readLE (Arm64.address state base mode).1 size.bytes).setWidth 64) :
    Meaning after (Replay.update values destination.toNat term) nextEnvironment frame
      (Arm64.exec (.memory true size destination base mode) state) := by
  apply meaning_update before after values environment nextEnvironment frame state _ destination.toNat term _
    holds bounded carry (by omega) preserved
  · intro q _
    exact load_view frame state size destination base mode scalar physical noWriteback q
  · exact result

theorem meaning_adr (before after : List Nat) (values : Nat → Term) (environment : Variable → Addr)
    (frame : Addr) (state : Arm64.State) (destination : Reg) (offset : Addr) (term : Term)
    (holds : Meaning before values environment frame state) (bounded : RegisterBounds after)
    (carry : ∀ q ∈ after, q ≠ destination.toNat → q ∈ before)
    (physical : destination.toNat < 31)
    (result : destination.toNat ∈ after → term.eval environment = state.pc+offset) :
    Meaning after (Replay.update values destination.toNat term) environment frame
      (Arm64.exec (.adr false destination offset) state) := by
  apply meaning_update before after values environment environment frame state _ destination.toNat term _
    holds bounded carry (by omega) (fun _ _ => rfl)
  · intro q _
    exact writeX_view frame state destination (state.pc+offset) physical (state.pc+4) q
  · exact result

theorem store_view (frame : Addr) (state : Arm64.State) (size : Size) (input base : Reg) (mode : Address)
    (scalar : size ≠ .q) (noWriteback : (Arm64.address state base mode).2 = none) (q : Nat) (bound : q < 34) :
    SClean.Interpretation.view frame (Arm64.exec (.memory false size input base mode) state) q =
      SClean.Interpretation.view frame state q := by
  rw [memory_store state size input base mode scalar noWriteback]
  unfold SClean.Interpretation.view SPromote.WordView.view
  by_cases stack : q = 33
  · simp [stack]
  · simp only [stack,↓reduceIte]
    by_cases physical : q < 31
    · simp [physical]
    · by_cases flag : q = 32
      · simp [physical,flag]
      · simp [physical,flag,show ¬100000 ≤ q by omega]

theorem meaning_store (before after : List Nat) (values : Nat → Term) (environment : Variable → Addr)
    (frame : Addr) (state : Arm64.State) (size : Size) (input base : Reg) (mode : Address)
    (holds : Meaning before values environment frame state) (bounded : RegisterBounds after)
    (carry : ∀ q ∈ after, q ∈ before) (scalar : size ≠ .q)
    (noWriteback : (Arm64.address state base mode).2 = none) :
    Meaning after values environment frame (Arm64.exec (.memory false size input base mode) state) := by
  intro q member allowed
  rw [store_view frame state size input base mode scalar noWriteback q
    (member.elim (fun present => (bounded q present).1) (fun equal => by omega))]
  exact holds q (member.elim (fun present => Or.inl (carry q present)) Or.inr) allowed

theorem extended_old (values : Nat → Term) (environment fresh : Variable → Addr) (index : Nat)
    (stable : ∀ q, q < 34 → SClean.Interpretation.Stable index (values q)) :
    ∀ q, q < 34 → (values q).eval (SClean.Interpretation.extend environment index fresh) = (values q).eval environment :=
  fun q bound => SClean.Interpretation.old_eval environment index fresh (values q) (stable q bound)

theorem extended_load (environment fresh : Variable → Addr) (index : Nat) :
    (Replay.atom 2 index 0).eval (SClean.Interpretation.extend environment index fresh) = fresh ⟨2,index,0⟩ := by
  exact SClean.Interpretation.new_eval environment index fresh 2 0 (by decide)

end STune.Split.Safety
