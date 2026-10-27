import SInline.RootScalarResources
import S4Shape.V2.RootJoint.CallsRootResources
import Validator.Showcase.LexerCore.RootIndentScan.ScanReady

-- @ref LLP 0002.003#118-s4-the-route — construct the literal 129-local V2 scan frame with nine actual root borrows, reusing S3's injective relocation proof.
namespace SInline.ScanCallFrame
open S4Shape S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
set_option linter.unusedSimpArgs false

def scanBinding (base : Nat) (slots : StateSlots) (bad : Binding) (b : Binding) : Binding :=
  ⟨b.decl,relocateCell base (scanCells slots bad) b.cell,
    relocateRoot base slots.root bad.root b.root⟩

def scanBindings (base : Nat) (slots : StateSlots) (bad : Binding) : List Binding :=
  (indexedBindings inlineScan.locals).map (scanBinding base slots bad)

def scanFrame (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) : Frame :=
  ⟨"scan_line",scanBindings c.state.nextCell slots bad,
    templateBuffers a c,inlineScan.results⟩

def scanState (c : Config) (start finish : Nat) : Showcase.FragmentV1.State :=
  (({c.state with nextCell := c.state.nextCell+129}).setCell c.state.nextCell (u64 finish)).setCell
    (c.state.nextCell+1) (u64 start)

def scanCallee (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding)
    (start finish : Nat) : Config :=
  ⟨scanState c start finish,scanFrame a c slots bad,[.stmt inlineScan.body],
    ⟨c.frame,c.todo,["$callResult267"]⟩ :: c.callers⟩

 theorem scan_cells_length (slots : StateSlots) (bad : Binding) : (scanCells slots bad).length = 9 := rfl

 theorem scan_bindings_shape (base : Nat) (slots : StateSlots) (bad : Binding) :
    (scanBindings base slots bad).map (·.decl) = inlineScan.locals := by
  simpa only [scanBindings,List.map_map,scanBinding,Function.comp_def]
    using indexed_declarations inlineScan.locals

 theorem scan_old_prefix (base : Nat) (slots : StateSlots) (bad : Binding) :
    (scanBindings base slots bad).take 11 =
      [⟨⟨"end@1289",.int .w64 .unsigned .size,"end@1289"⟩,base,base⟩,
       ⟨⟨"start@1300",.int .w64 .unsigned .size,"start@1300"⟩,base+1,base+1⟩] ++
      stateBindings "s@1319" slots ++ [⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,
        bad.cell,bad.root⟩] := by rfl

theorem scan_results : inlineScan.results = [.int .w32 .unsigned .machine] := rfl
 theorem scan_params : inlineScan.params =
    [.buffer ⟨"b","u8",false⟩,.value "end@1289",.value "start@1300",
      .inout (LexState.names "s@1319"),.buffer ⟨"toks","Token",true⟩,.inout ["bad_col@1360"]] := rfl
 theorem scan_length : inlineScan.locals.length = 129 := rfl
 theorem scan_param_index : ∀ b ∈ indexedBindings inlineScan.locals,
    (b.cell < 11 ↔ b.decl.name ∈ inlineScan.params.flatMap paramNames) := by decide +kernel
 theorem scan_value_type : ∀ b ∈ indexedBindings inlineScan.locals,
    b.cell < 2 → b.decl.ty = .int .w64 .unsigned .size := by decide +kernel

 theorem scan_alias_unique (c : Config) (slots : StateSlots) (bad : Binding)
    (live : LiveFrame inlineRoot c) (bundle : StateBundle c "s@5117" slots)
    (badBinding : c.frame.binding "bad_col@6782" = .ok bad) :
    (scanCells slots bad).Pairwise (· ≠ ·) := by
  apply List.pairwise_append.mpr
  refine ⟨bundle.2.2.1,by simp,?_⟩
  intro cell member other otherMember
  have eq : other = bad.cell := by simpa only [List.mem_singleton] using otherMember
  subst other
  have stateCells : (stateBindings "s@5117" slots).map (·.cell) = slots.cells := rfl
  rw [← stateCells] at member
  obtain ⟨binding,inBindings,rfl⟩ := List.mem_map.mp member
  apply binding_cell_ne_of_name_ne live.distinct (bundle.lookup binding inBindings) badBinding
  have names : (stateBindings "s@5117" slots).map (·.decl.name) = LexState.names "s@5117" := rfl
  have memberName : binding.decl.name ∈ LexState.names "s@5117" := by
    rw [← names]; exact List.mem_map.mpr ⟨binding,inBindings,rfl⟩
  simp only [LexState.names,List.mem_cons,List.not_mem_nil,or_false] at memberName
  rcases memberName with h|h|h|h|h|h|h|h <;> simp [h]

 theorem scan_roots_different (c : Config) (slots : StateSlots) (bad : Binding)
    (live : LiveFrame inlineRoot c) (bundle : StateBundle c "s@5117" slots)
    (badBinding : c.frame.binding "bad_col@6782" = .ok bad)
    (badDecl : bad.decl = ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩) :
    slots.root ≠ bad.root := by
  let first : Binding := ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slots.ntok,slots.root⟩
  have firstBinding := bundle.lookup first (by simp [first,stateBindings])
  intro same
  have eq := (live.roots first (Hoare.binding_member firstBinding) bad (Hoare.binding_member badBinding)).mp same
  simp only [first,badDecl] at eq
  contradiction

private theorem scan_binding0 (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) :
    (scanFrame a c slots bad).binding "end@1289" =
      .ok ⟨⟨"end@1289",.int .w64 .unsigned .size,"end@1289"⟩,c.state.nextCell,c.state.nextCell⟩ := rfl

private theorem scan_binding1 (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) :
    (scanFrame a c slots bad).binding "start@1300" =
      .ok ⟨⟨"start@1300",.int .w64 .unsigned .size,"start@1300"⟩,c.state.nextCell+1,c.state.nextCell+1⟩ := rfl

private theorem scan_binding2 (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) :
    (scanFrame a c slots bad).binding "s@1319.ntok" =
      .ok ⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,slots.ntok,slots.root⟩ := rfl

private theorem scan_binding3 (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) :
    (scanFrame a c slots bad).binding "s@1319.nref" =
      .ok ⟨⟨"s@1319.nref",.int .w64 .unsigned .size,"s@1319"⟩,slots.nref,slots.root⟩ := rfl

private theorem scan_binding4 (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) :
    (scanFrame a c slots bad).binding "s@1319.depth" =
      .ok ⟨⟨"s@1319.depth",.int .w64 .unsigned .size,"s@1319"⟩,slots.depth,slots.root⟩ := rfl

private theorem scan_binding5 (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) :
    (scanFrame a c slots bad).binding "s@1319.line" =
      .ok ⟨⟨"s@1319.line",.int .w32 .unsigned .machine,"s@1319"⟩,slots.line,slots.root⟩ := rfl

private theorem scan_binding6 (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) :
    (scanFrame a c slots bad).binding "s@1319.base" =
      .ok ⟨⟨"s@1319.base",.int .w64 .unsigned .size,"s@1319"⟩,slots.base,slots.root⟩ := rfl

private theorem scan_binding7 (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) :
    (scanFrame a c slots bad).binding "s@1319.seen" =
      .ok ⟨⟨"s@1319.seen",.int .w64 .unsigned .size,"s@1319"⟩,slots.seen,slots.root⟩ := rfl

private theorem scan_binding8 (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) :
    (scanFrame a c slots bad).binding "s@1319.first" =
      .ok ⟨⟨"s@1319.first",.int .w32 .unsigned .machine,"s@1319"⟩,slots.first,slots.root⟩ := rfl

private theorem scan_binding9 (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) :
    (scanFrame a c slots bad).binding "s@1319.second" =
      .ok ⟨⟨"s@1319.second",.int .w32 .unsigned .machine,"s@1319"⟩,slots.second,slots.root⟩ := rfl

private theorem scan_binding10 (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) :
    (scanFrame a c slots bad).binding "bad_col@1360" =
      .ok ⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,bad.cell,bad.root⟩ := rfl

 theorem scan_frame_ready (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding)
    (s : LexState) (start finish : Nat)
    (live : LiveFrame inlineRoot c) (callersEmpty : c.callers = [])
    (bundle : StateBundle c "s@5117" slots) (holds : slots.Holds c.state s)
    (badBinding : c.frame.binding "bad_col@6782" = .ok bad)
    (badDecl : bad.decl = ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩)
    (badRead : c.frame.read c.state "bad_col@6782" = .ok (u32 1)) :
    FrameReady inlineScan (scanCallee a c slots bad start finish) := by
  have badBound := live.bounds bad (Hoare.binding_member badBinding)
  have oldBounds := scan_alias_bounds c slots bad bundle badBound.1
  have unique := scan_alias_unique c slots bad live bundle badBinding
  have rootsDifferent := scan_roots_different c slots bad live bundle badBinding badDecl
  have cellInjective := relocate_injective c.state.nextCell (scanCells slots bad) unique oldBounds
  have rootInjective := root_injective c.state.nextCell slots.root bad.root
    bundle.2.2.2.2 badBound.2 rootsDifferent
  have badHeld : c.state.cells bad.cell = some (u32 1) := by
    simp only [Frame.read,badBinding,Bind.bind,Except.bind] at badRead
    cases h : c.state.cells bad.cell with
    | none => simp [h,Option.toExcept] at badRead
    | some v => simpa [h,Option.toExcept] using badRead
  have oldUnchanged (cell : Nat) (below : cell < c.state.nextCell) :
      (scanState c start finish).cells cell = c.state.cells cell := by
    simp [scanState,State.setCell,show cell ≠ c.state.nextCell from by omega,
      show cell ≠ c.state.nextCell+1 from by omega]
  have freshUnchanged (i : Nat) (outside : 11 ≤ i) :
      (scanState c start finish).cells (c.state.nextCell+i) = none := by
    simp [scanState,State.setCell,show c.state.nextCell+i ≠ c.state.nextCell from by omega,
      show c.state.nextCell+i ≠ c.state.nextCell+1 from by omega,
      show i ≠ 0 from by omega,show i ≠ 1 from by omega,live.fresh (c.state.nextCell+i) (by omega)]
  have smallTyped (binding : Binding) (member : binding ∈ (scanBindings c.state.nextCell slots bad).take 11) :
      ∀ v, (scanState c start finish).cells binding.cell = some v → binding.decl.ty.accepts v = true := by
    rw [scan_old_prefix] at member
    simp only [stateBindings,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with ((rfl | rfl) | (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl)) | rfl
    · intro v h; simp [scanState,State.setCell] at h; cases h; rfl
    · intro v h; simp [scanState,State.setCell] at h; cases h; rfl
    · intro v h
      rw [oldUnchanged slots.ntok (oldBounds _ (by simp [scanCells,StateSlots.cells])),holds.1] at h
      cases h
      rfl
    · intro v h
      rw [oldUnchanged slots.nref (oldBounds _ (by simp [scanCells,StateSlots.cells])),holds.2.1] at h
      cases h
      rfl
    · intro v h
      rw [oldUnchanged slots.depth (oldBounds _ (by simp [scanCells,StateSlots.cells])),holds.2.2.1] at h
      cases h
      rfl
    · intro v h
      rw [oldUnchanged slots.line (oldBounds _ (by simp [scanCells,StateSlots.cells])),holds.2.2.2.1] at h
      cases h
      rfl
    · intro v h
      rw [oldUnchanged slots.base (oldBounds _ (by simp [scanCells,StateSlots.cells])),holds.2.2.2.2.1] at h
      cases h
      rfl
    · intro v h
      rw [oldUnchanged slots.seen (oldBounds _ (by simp [scanCells,StateSlots.cells])),holds.2.2.2.2.2.1] at h
      cases h
      rfl
    · intro v h
      rw [oldUnchanged slots.first (oldBounds _ (by simp [scanCells,StateSlots.cells])),holds.2.2.2.2.2.2.1] at h
      cases h
      rfl
    · intro v h
      rw [oldUnchanged slots.second (oldBounds _ (by simp [scanCells,StateSlots.cells])),holds.2.2.2.2.2.2.2] at h
      cases h
      rfl
    · intro v h
      rw [oldUnchanged bad.cell (oldBounds _ (by simp [scanCells,StateSlots.cells])),badHeld] at h
      cases h
      rfl
  refine ⟨rfl,scan_results,scan_bindings_shape _ _ _,?_,?_,?_,?_,?_,?_,?_⟩
  · change ((scanBindings c.state.nextCell slots bad).map (·.cell)).Pairwise (· ≠ ·)
    have distinct := indexed_distinct inlineScan.locals 0
    have original : ((indexedBindings inlineScan.locals).map (·.cell)).Pairwise (· ≠ ·) := by
      simpa [List.map_map,Function.comp_def,shiftBinding] using distinct
    simpa only [scanBindings,List.map_map,Function.comp_def,scanBinding] using
      original.map (relocateCell c.state.nextCell (scanCells slots bad))
        (fun x y different same => different (cellInjective same))
  · intro binding member
    change binding ∈ scanBindings c.state.nextCell slots bad at member
    obtain ⟨original,inOriginal,rfl⟩ := List.mem_map.mp member
    have bounds := indexed_bounds inlineScan.locals original inOriginal
    have cellBound := relocate_bound c.state.nextCell (scanCells slots bad) 129 original.cell
      oldBounds (by simpa only [scan_length] using bounds.1)
    have rootBound := root_bound c.state.nextCell slots.root bad.root 129 original.root
      bundle.2.2.2.2 badBound.2 (by simpa only [scan_length] using bounds.2)
    refine ⟨cellBound,rootBound,?_⟩
    by_cases small : original.cell < 11
    · apply smallTyped
      exact List.mem_map.mpr ⟨original,indexed_prefix_member _ original inOriginal small,rfl⟩
    · have outside : ¬(2 ≤ original.cell ∧ original.cell < (scanCells slots bad).length+2) := by
        rw [scan_cells_length]; omega
      simpa only [scanCallee,scanBinding,relocateCell,outside,↓reduceDIte,freshUnchanged original.cell (by omega)]
        using (show ∀ v, (none : Option Value) = some v → original.decl.ty.accepts v = true from by simp)
  · intro left hl right hr
    change left ∈ scanBindings c.state.nextCell slots bad at hl
    change right ∈ scanBindings c.state.nextCell slots bad at hr
    obtain ⟨left,inLeft,rfl⟩ := List.mem_map.mp hl
    obtain ⟨right,inRight,rfl⟩ := List.mem_map.mp hr
    change relocateRoot _ _ _ left.root = relocateRoot _ _ _ right.root ↔ left.decl.root = right.decl.root
    rw [Function.Injective.eq_iff rootInjective]
    exact indexed_roots inlineScan.locals left right inLeft inRight
  · simp only [scan_params,paramNames,LexState.names,List.flatMap_cons,List.flatMap_nil,
      List.nil_append,List.cons_append,List.mem_cons,List.not_mem_nil,or_false,forall_eq_or_imp,forall_eq]
    have bound (cell : Nat) (member : cell ∈ scanCells slots bad) := oldBounds cell member
    simp only [String.reduceAppend]
    simp only [scanCallee,Frame.read]
    simp only [scan_binding0,scan_binding1,scan_binding2,scan_binding3,scan_binding4,scan_binding5,scan_binding6,scan_binding7,scan_binding8,scan_binding9,scan_binding10,Bind.bind,Except.bind]
    simp only [scanState,State.setCell]
    simp only [show c.state.nextCell+1 ≠ c.state.nextCell from by omega,↓reduceIte]
    have oldRead (cell : Nat) (member : cell ∈ scanCells slots bad) :
        cell ≠ c.state.nextCell ∧ cell ≠ c.state.nextCell+1 := by
      have := bound cell member; omega
    simp only [StateSlots.Holds] at holds
    simp [Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      (oldRead slots.ntok (by simp [scanCells,StateSlots.cells])).1,
      (oldRead slots.ntok (by simp [scanCells,StateSlots.cells])).2,
      (oldRead slots.nref (by simp [scanCells,StateSlots.cells])).1,
      (oldRead slots.nref (by simp [scanCells,StateSlots.cells])).2,
      (oldRead slots.depth (by simp [scanCells,StateSlots.cells])).1,
      (oldRead slots.depth (by simp [scanCells,StateSlots.cells])).2,
      (oldRead slots.line (by simp [scanCells,StateSlots.cells])).1,
      (oldRead slots.line (by simp [scanCells,StateSlots.cells])).2,
      (oldRead slots.base (by simp [scanCells,StateSlots.cells])).1,
      (oldRead slots.base (by simp [scanCells,StateSlots.cells])).2,
      (oldRead slots.seen (by simp [scanCells,StateSlots.cells])).1,
      (oldRead slots.seen (by simp [scanCells,StateSlots.cells])).2,
      (oldRead slots.first (by simp [scanCells,StateSlots.cells])).1,
      (oldRead slots.first (by simp [scanCells,StateSlots.cells])).2,
      (oldRead slots.second (by simp [scanCells,StateSlots.cells])).1,
      (oldRead slots.second (by simp [scanCells,StateSlots.cells])).2,
      (oldRead bad.cell (by simp [scanCells,StateSlots.cells])).1,
      (oldRead bad.cell (by simp [scanCells,StateSlots.cells])).2,holds,badHeld]
  · intro binding member nonparam
    change binding ∈ scanBindings c.state.nextCell slots bad at member
    obtain ⟨original,inOriginal,rfl⟩ := List.mem_map.mp member
    have large : 11 ≤ original.cell := by
      have iff := scan_param_index original inOriginal
      change original.decl.name ∉ _ at nonparam
      have notSmall : ¬original.cell < 11 := fun small => nonparam (iff.mp small)
      omega
    have outside : ¬(2 ≤ original.cell ∧ original.cell < (scanCells slots bad).length+2) := by
      rw [scan_cells_length]; omega
    change (scanState c start finish).cells (relocateCell _ _ _) = none
    simp only [relocateCell,outside,↓reduceDIte,freshUnchanged _ large]
  · intro cell lower
    change c.state.nextCell+129 ≤ cell at lower
    change (scanState c start finish).cells cell = none
    simp [scanState,State.setCell,show cell ≠ c.state.nextCell from by omega,
      show cell ≠ c.state.nextCell+1 from by omega,live.fresh cell (by omega)]
  · intro caller member
    change caller ∈ ⟨c.frame,c.todo,["$callResult267"]⟩ :: c.callers at member
    rw [callersEmpty] at member
    simp only [List.mem_singleton] at member
    subst caller
    rw [live.function]
    decide


#print axioms scan_frame_ready
end SInline.ScanCallFrame
