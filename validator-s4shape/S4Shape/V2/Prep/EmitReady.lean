import S4Shape.V2.Prep.EmitCall

/-!
[inferred] V2 emit keeps only the twelve initialized formals. Restrict the
frozen ready-frame facts and prove the smaller fresh-allocation bound directly.
-- @ref LLP 0002.003#118-s4-the-route — establish compact emit metadata without requiring target execution.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c : Config} {slots : StateSlots} {kind begin finish col : Nat}

theorem flatEmit_binding_formal (name : Name) (formal : name ∈ LaserFragment.fn_933.params.flatMap paramNames) :
    (flatEmitFrame a c slots).binding name = (emitFrame a c slots).binding name := by
  change name ∈ ["kind@937","begin@948","end@961","col@972","s@989.ntok","s@989.nref","s@989.depth",
    "s@989.line","s@989.base","s@989.seen","s@989.first","s@989.second"] at formal
  simp only [List.mem_cons,List.not_mem_nil,or_false] at formal
  rcases formal with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals rfl

theorem flatEmit_ready (stem : Name) (bundle : StateBundle c stem slots)
    (oldReady : FrameReady LaserFragment.fn_933 (emitCallee a c slots kind begin finish col))
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none) :
    FrameReady V2.shapeEmit (flatEmitCallee a c slots kind begin finish col) := by
  have prefix_ : (flatEmitFrame a c slots).bindings = (emitFrame a c slots).bindings.take 12 := rfl
  have subset : ∀ b ∈ (flatEmitFrame a c slots).bindings, b ∈ (emitFrame a c slots).bindings := by
    intro b member
    rw [prefix_] at member
    exact List.mem_of_mem_take member
  have newBounds : ∀ b ∈ (flatEmitFrame a c slots).bindings,
      b.cell < c.state.nextCell+12 ∧ b.root < c.state.nextCell+12 := by
    intro b member
    have oldBounds := bundle.2.2.2.1
    have bound0 := oldBounds slots.ntok (by simp [StateSlots.cells])
    have bound1 := oldBounds slots.nref (by simp [StateSlots.cells])
    have bound2 := oldBounds slots.depth (by simp [StateSlots.cells])
    have bound3 := oldBounds slots.line (by simp [StateSlots.cells])
    have bound4 := oldBounds slots.base (by simp [StateSlots.cells])
    have bound5 := oldBounds slots.seen (by simp [StateSlots.cells])
    have bound6 := oldBounds slots.first (by simp [StateSlots.cells])
    have bound7 := oldBounds slots.second (by simp [StateSlots.cells])
    have rootBound := bundle.2.2.2.2
    change b ∈ ((Hoare.CoreRules.indexedBindings LaserFragment.fn_933.locals).take 4).map (Hoare.CoreRules.shiftBinding c.state.nextCell) ++
      stateBindings "s@989" slots at member
    have firstFour : ((Hoare.CoreRules.indexedBindings LaserFragment.fn_933.locals).take 4).map (Hoare.CoreRules.shiftBinding c.state.nextCell) =
        [⟨⟨"kind@937",.int .w32 .unsigned .machine,"kind@937"⟩,c.state.nextCell,c.state.nextCell⟩,
         ⟨⟨"begin@948",.int .w64 .unsigned .size,"begin@948"⟩,c.state.nextCell+1,c.state.nextCell+1⟩,
         ⟨⟨"end@961",.int .w64 .unsigned .size,"end@961"⟩,c.state.nextCell+2,c.state.nextCell+2⟩,
         ⟨⟨"col@972",.int .w64 .unsigned .size,"col@972"⟩,c.state.nextCell+3,c.state.nextCell+3⟩] := rfl
    rw [firstFour] at member
    simp only [stateBindings,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl)
    all_goals constructor <;> dsimp <;> omega
  refine ⟨rfl,rfl,rfl,?_,?_,?_,?_,?_,?_,?_⟩
  · change ((flatEmitFrame a c slots).bindings.map (·.cell)).Pairwise (· ≠ ·)
    rw [prefix_]
    exact oldReady.2.2.2.1.sublist (List.Sublist.map _ (List.take_sublist 12 _))
  · intro b member
    have bounds := newBounds b member
    exact ⟨bounds.1,bounds.2,(oldReady.2.2.2.2.1 b (subset b member)).2.2⟩
  · intro b member e other
    exact oldReady.2.2.2.2.2.1 b (subset b member) e (subset e other)
  · intro name formal
    obtain ⟨value,read⟩ := oldReady.2.2.2.2.2.2.1 name formal
    refine ⟨value,?_⟩
    change (flatEmitFrame a c slots).read (flatEmitState c kind begin finish col) name = .ok value
    simp only [Frame.read,flatEmit_binding_formal name formal]
    exact read
  · intro b member outside
    have names : b.decl.name ∈ LaserFragment.fn_933.params.flatMap paramNames := by
      have listed : b.decl.name ∈ (flatEmitFrame a c slots).bindings.map (·.decl.name) := List.mem_map.mpr ⟨b,member,rfl⟩
      have eq : ((flatEmitFrame a c slots).bindings.map (·.decl.name)) =
          LaserFragment.fn_933.params.flatMap paramNames := rfl
      rw [eq] at listed
      exact listed
    exact False.elim (outside names)
  · intro cell bound
    change (flatEmitState c kind begin finish col).cells cell = none
    change c.state.nextCell+12 ≤ cell at bound
    simp [flatEmitState,State.setCell,fresh cell (by omega),
      show cell ≠ c.state.nextCell from by omega,show cell ≠ c.state.nextCell+1 from by omega,
      show cell ≠ c.state.nextCell+2 from by omega,show cell ≠ c.state.nextCell+3 from by omega]
  · exact oldReady.2.2.2.2.2.2.2.2.2

theorem flatEmit_inputs (inputs : Inputs (emitCallee a c slots kind begin finish col) values)
    (formals : ∀ pair ∈ values, pair.1 ∈ LaserFragment.fn_933.params.flatMap paramNames) :
    Inputs (flatEmitCallee a c slots kind begin finish col) values := by
  intro pair member
  simp only [flatEmitCallee,Frame.read,flatEmit_binding_formal pair.1 (formals pair member)]
  exact inputs pair member

#print axioms flatEmit_ready
#print axioms flatEmit_inputs
end S4Shape.Callee
