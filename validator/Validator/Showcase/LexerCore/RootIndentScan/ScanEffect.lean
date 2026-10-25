import Validator.Showcase.LexerCore.RootIndentScan.ScanReturn

/-!
[inferred] The scan borrows only nine existing caller cells. Fresh scalar
copies and callee temporaries cannot affect any other old caller cell.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — restore the complete root effect after scan returns.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384

 theorem scan_bindings_outside (base : Nat) (slots : StateSlots) (bad : Binding) (cell : Nat)
    (lower : cell < base) (outside : ∀ old ∈ scanCells slots bad, old ≠ cell) :
    ∀ binding ∈ scanBindings base slots bad, binding.cell ≠ cell := by
  intro binding member
  obtain ⟨original,inOriginal,rfl⟩ := List.mem_map.mp member
  change relocateCell base (scanCells slots bad) original.cell ≠ cell
  unfold relocateCell
  split
  · exact outside _ (List.getElem_mem (by omega))
  · omega

 theorem scan_read_preserved (a : EntryInput) (c t stopped : Config) (slots : StateSlots) (bad target : Binding)
    (s : LexState) (start finish code : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (bundle : StateBundle c "s@5117" slots)
    (badBinding : c.frame.binding "bad_col@6782" = .ok bad)
    (targetBinding : c.frame.binding "$callResult267" = .ok target)
    (frame : t.frame = c.frame) (state : t.state = stopped.state.setCell target.cell (u32 code))
    (effect : Effect LaserFragment.fn_934 (scanEntry a c slots bad start finish) stopped
      (scanWrites a s start finish) scanMutable)
    (name : Name) (notState : name ∉ LexState.names "s@5117")
    (notBad : name ≠ "bad_col@6782") (notResult : name ≠ "$callResult267") :
    t.frame.read t.state name = c.frame.read c.state name := by
  have targetBound := (live.bounds target (binding_member targetBinding)).1
  have next : c.state.nextCell+455 ≤ stopped.state.nextCell := effect.2.2.1
  have oldEntry (cell : Nat) (lower : cell < c.state.nextCell) :
      (scanEntry a c slots bad start finish).state.cells cell = c.state.cells cell := by
    simp [scanEntry,scanCallee,scanState,State.setCell,show cell ≠ c.state.nextCell from by omega,
      show cell ≠ c.state.nextCell+1 from by omega]
  have oldCells (cell : Nat) (lower : cell < c.state.nextCell)
      (aliases : ∀ old ∈ scanCells slots bad, old ≠ cell) (notTarget : target.cell ≠ cell) :
      t.state.cells cell = c.state.cells cell := by
    have outside := scan_bindings_outside c.state.nextCell slots bad cell lower aliases
    have preserved := effect.2.2.2.2.2.2.1 cell (by change cell < c.state.nextCell+455; omega) outside
    rw [state]
    simp only [State.setCell,Ne.symm notTarget,↓reduceIte,preserved,oldEntry cell lower]
  have stateMembers : (stateBindings "s@5117" slots).map (·.cell) = slots.cells := rfl
  have stateNames : (stateBindings "s@5117" slots).map (·.decl.name) = LexState.names "s@5117" := rfl
  have readOther (name : Name) (binding : Binding) (lookup : c.frame.binding name = .ok binding)
      (notState : name ∉ LexState.names "s@5117")
      (notBad : name ≠ "bad_col@6782") (notResult : name ≠ "$callResult267") :
      t.frame.read t.state name = c.frame.read c.state name := by
    have lower := (live.bounds binding (binding_member lookup)).1
    have aliases : ∀ old ∈ scanCells slots bad, old ≠ binding.cell := by
      intro old member
      rcases List.mem_append.mp member with member | member
      · rw [← stateMembers] at member
        obtain ⟨field,inFields,rfl⟩ := List.mem_map.mp member
        apply binding_cell_ne_of_name_ne live.distinct (bundle.lookup field inFields) lookup
        intro same
        apply notState
        have fieldName : field.decl.name ∈ LexState.names "s@5117" := by
          rw [← stateNames]; exact List.mem_map.mpr ⟨field,inFields,rfl⟩
        simpa only [same] using fieldName
      · have eq : old = bad.cell := by simpa only [List.mem_singleton] using member
        subst old
        exact binding_cell_ne_of_name_ne live.distinct badBinding lookup (Ne.symm notBad)
    have different := binding_cell_ne_of_name_ne live.distinct targetBinding lookup (Ne.symm notResult)
    have same := oldCells binding.cell lower aliases different
    simp only [frame,Frame.read,lookup,Bind.bind,Except.bind,same]
  cases lookup : c.frame.binding name with
  | error msg => simp only [frame,Frame.read,lookup,Bind.bind,Except.bind]
  | ok binding => exact readOther name binding lookup notState notBad notResult

 theorem scan_effect_restored (a : EntryInput) (c t stopped : Config) (slots : StateSlots) (bad target : Binding)
    (s : LexState) (start finish code : Nat)
    (live : LiveFrame LaserFragment.fn_935 c) (bundle : StateBundle c "s@5117" slots)
    (badBinding : c.frame.binding "bad_col@6782" = .ok bad)
    (targetBinding : c.frame.binding "$callResult267" = .ok target)
    (frame : t.frame = c.frame) (callers : t.callers = c.callers)
    (state : t.state = stopped.state.setCell target.cell (u32 code))
    (effect : Effect LaserFragment.fn_934 (scanEntry a c slots bad start finish) stopped
      (scanWrites a s start finish) scanMutable) :
    Effect LaserFragment.fn_935 c t (scanWrites a s start finish) := by
  have targetBound := (live.bounds target (binding_member targetBinding)).1
  have next : c.state.nextCell+455 ≤ stopped.state.nextCell := effect.2.2.1
  have oldEntry (cell : Nat) (lower : cell < c.state.nextCell) :
      (scanEntry a c slots bad start finish).state.cells cell = c.state.cells cell := by
    simp [scanEntry,scanCallee,scanState,State.setCell,show cell ≠ c.state.nextCell from by omega,
      show cell ≠ c.state.nextCell+1 from by omega]
  have oldCells (cell : Nat) (lower : cell < c.state.nextCell)
      (aliases : ∀ old ∈ scanCells slots bad, old ≠ cell) (notTarget : target.cell ≠ cell) :
      t.state.cells cell = c.state.cells cell := by
    have outside := scan_bindings_outside c.state.nextCell slots bad cell lower aliases
    have preserved := effect.2.2.2.2.2.2.1 cell (by change cell < c.state.nextCell+455; omega) outside
    rw [state]
    simp only [State.setCell,Ne.symm notTarget,↓reduceIte,preserved,oldEntry cell lower]
  have stateMembers : (stateBindings "s@5117" slots).map (·.cell) = slots.cells := rfl
  have stateNames : (stateBindings "s@5117" slots).map (·.decl.name) = LexState.names "s@5117" := rfl
  have readOther (name : Name) (binding : Binding) (lookup : c.frame.binding name = .ok binding)
      (notState : name ∉ LexState.names "s@5117")
      (notBad : name ≠ "bad_col@6782") (notResult : name ≠ "$callResult267") :
      t.frame.read t.state name = c.frame.read c.state name := by
    have lower := (live.bounds binding (binding_member lookup)).1
    have aliases : ∀ old ∈ scanCells slots bad, old ≠ binding.cell := by
      intro old member
      rcases List.mem_append.mp member with member | member
      · rw [← stateMembers] at member
        obtain ⟨field,inFields,rfl⟩ := List.mem_map.mp member
        apply binding_cell_ne_of_name_ne live.distinct (bundle.lookup field inFields) lookup
        intro same
        apply notState
        have fieldName : field.decl.name ∈ LexState.names "s@5117" := by
          rw [← stateNames]; exact List.mem_map.mpr ⟨field,inFields,rfl⟩
        simpa only [same] using fieldName
      · have eq : old = bad.cell := by simpa only [List.mem_singleton] using member
        subst old
        exact binding_cell_ne_of_name_ne live.distinct badBinding lookup (Ne.symm notBad)
    have different := binding_cell_ne_of_name_ne live.distinct targetBinding lookup (Ne.symm notResult)
    have same := oldCells binding.cell lower aliases different
    simp only [frame,Frame.read,lookup,Bind.bind,Except.bind,same]
  refine ⟨frame,callers,?_,?_,?_,?_,?_,?_,?_⟩
  · rw [state]
    change c.state.nextCell ≤ stopped.state.nextCell
    omega
  · intro cell lower
    rw [state] at lower ⊢
    change stopped.state.nextCell ≤ cell at lower
    simp only [State.setCell,show cell ≠ target.cell from by omega,↓reduceIte]
    exact effect.2.2.2.1 cell lower
  · simpa only [state,scanEntry,scanCallee,scanState,State.setCell] using effect.2.2.2.2.1
  · simpa only [state,scanEntry,scanCallee,scanState,State.setCell] using effect.2.2.2.2.2.1
  · intro cell lower outside
    apply oldCells cell lower
    · intro old member
      rcases List.mem_append.mp member with member | member
      · rw [← stateMembers] at member
        obtain ⟨field,inFields,rfl⟩ := List.mem_map.mp member
        exact outside field (binding_member (bundle.lookup field inFields))
      · have eq : old = bad.cell := by simpa only [List.mem_singleton] using member
        subst old
        exact outside bad (binding_member badBinding)
    · exact outside target (binding_member targetBinding)
  · intro name member _
    simp only [LaserFragment.fn_935,paramNames,List.flatMap_cons,List.flatMap_nil,
      List.nil_append,List.cons_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · obtain ⟨binding,lookup,decl⟩ := binding_of_decl live.shape
        (show LaserFragment.fn_935.locals.find? (·.name == "n@4773") =
          some ⟨"n@4773",.int .w64 .unsigned .size,"n@4773"⟩ from rfl)
      exact readOther _ binding lookup (by simp [LexState.names]) (by decide) (by decide)
    · obtain ⟨binding,lookup,decl⟩ := binding_of_decl live.shape
        (show LaserFragment.fn_935.locals.find? (·.name == "tok_cap@4807") =
          some ⟨"tok_cap@4807",.int .w64 .unsigned .size,"tok_cap@4807"⟩ from rfl)
      exact readOther _ binding lookup (by simp [LexState.names]) (by decide) (by decide)
  · simpa only [state,scanEntry,scanCallee,scanState,State.setCell] using effect.2.2.2.2.2.2.2.2

#print axioms scan_bindings_outside
#print axioms scan_read_preserved
#print axioms scan_effect_restored
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
