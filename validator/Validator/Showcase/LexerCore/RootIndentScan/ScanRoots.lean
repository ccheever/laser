import Validator.Showcase.LexerCore.RootIndentScan.ScanReady

/-!
[inferred] Complete-root certificates for the two ordered scan borrows.
The second borrow is checked after the eight state fields have been aliased.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — source and target roots at actual argument preparation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

abbrev scanInitialFrame (base : Nat) (buffers : List Buffer) : Frame :=
  ⟨"scan_line",(indexedBindings LaserFragment.fn_934.locals).map (shiftBinding base),
    buffers,LaserFragment.fn_934.results⟩

def scanInitialSlots (base : Nat) : StateSlots :=
  ⟨base+2,base+3,base+4,base+5,base+6,base+7,base+8,base+9,base+2⟩

def scanInitialBad (base : Nat) : Binding :=
  ⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,base+10,base+10⟩

abbrev scanPartialFrame (base : Nat) (slots : StateSlots) (buffers : List Buffer) : Frame :=
  ⟨"scan_line",scanBindings base slots (scanInitialBad base),buffers,LaserFragment.fn_934.results⟩

 theorem scan_initial_root (base : Nat) (buffers : List Buffer) :
    rootBindings (scanInitialFrame base buffers) (LexState.names "s@1319") =
      .ok (stateBindings "s@1319" (scanInitialSlots base)) := by
  let first : Binding := ⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,base+2,base+2⟩
  have firstBinding : (scanInitialFrame base buffers).binding "s@1319.ntok" = .ok first := rfl
  have names := root_member_names (shifted_declarations LaserFragment.fn_934.locals base)
    (fun b hb d hd => shifted_roots LaserFragment.fn_934.locals base b d hb hd)
    (binding_member firstBinding)
  have namesEq : ((scanInitialFrame base buffers).bindings.filter (·.root == first.root)).map
      (·.decl.name) = LexState.names "s@1319" := by
    rw [names]
    rfl
  have lookups : (LexState.names "s@1319").mapM (scanInitialFrame base buffers).binding =
      .ok (stateBindings "s@1319" (scanInitialSlots base)) := rfl
  exact root_bindings_ok (scanInitialFrame base buffers) _ _ (by decide) (by decide)
    lookups rfl namesEq

 theorem scan_partial_roots (base : Nat) (slots : StateSlots) (buffers : List Buffer)
    (bound : slots.root < base) :
    ∀ b ∈ (scanPartialFrame base slots buffers).bindings,
      ∀ d ∈ (scanPartialFrame base slots buffers).bindings,
      b.root = d.root ↔ b.decl.root = d.decl.root := by
  have inj : Function.Injective (relocateRoot base slots.root (base+10)) := by
    intro i j same
    unfold relocateRoot at same
    repeat' split at same
    all_goals omega
  intro b hb d hd
  obtain ⟨originalB,inB,rfl⟩ := List.mem_map.mp hb
  obtain ⟨originalD,inD,rfl⟩ := List.mem_map.mp hd
  change relocateRoot base slots.root (base+10) originalB.root =
    relocateRoot base slots.root (base+10) originalD.root ↔ originalB.decl.root = originalD.decl.root
  rw [Function.Injective.eq_iff inj]
  exact indexed_roots LaserFragment.fn_934.locals originalB originalD inB inD

 theorem scan_partial_bad_root (base : Nat) (slots : StateSlots) (buffers : List Buffer)
    (bound : slots.root < base) :
    rootBindings (scanPartialFrame base slots buffers) ["bad_col@1360"] = .ok [scanInitialBad base] := by
  have binding : (scanPartialFrame base slots buffers).binding "bad_col@1360" =
      .ok (scanInitialBad base) := rfl
  have names := root_member_names (scan_bindings_shape base slots (scanInitialBad base))
    (scan_partial_roots base slots buffers bound) (binding_member binding)
  have namesEq : ((scanPartialFrame base slots buffers).bindings.filter
      (·.root == (scanInitialBad base).root)).map (·.decl.name) = ["bad_col@1360"] := by
    rw [names]
    rfl
  exact root_bindings_ok (scanPartialFrame base slots buffers) _ _ (by decide) (by decide)
    (by simp [List.mapM,List.mapM.loop,binding,Bind.bind,Except.bind,Pure.pure,Except.pure]) rfl namesEq

 theorem root_bad_root (c : Config) (bad : Binding) (live : LiveFrame LaserFragment.fn_935 c)
    (binding : c.frame.binding "bad_col@6782" = .ok bad)
    (decl : bad.decl = ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩) :
    rootBindings c.frame ["bad_col@6782"] = .ok [bad] := by
  have names := root_member_names live.shape live.roots (binding_member binding)
  have namesEq : (c.frame.bindings.filter (·.root == bad.root)).map (·.decl.name) = ["bad_col@6782"] := by
    rw [names,decl]
    rfl
  exact root_bindings_ok c.frame _ _ (by decide) (by decide)
    (by simp [List.mapM,List.mapM.loop,binding,Bind.bind,Except.bind,Pure.pure,Except.pure]) rfl namesEq

 theorem scan_borrow_state_layout (base : Nat) (slots : StateSlots) :
    ((indexedBindings LaserFragment.fn_934.locals).map (shiftBinding base)).map
      (fun b => match ((stateBindings "s@1319" (scanInitialSlots base)).zip
          (stateBindings "s@5117" slots)).find? (fun pair => pair.1.decl.name == b.decl.name) with
        | none => b
        | some (_,src) => { b with cell := src.cell,root := src.root }) =
      (scanPartialFrame base slots []).bindings := by rfl

 theorem scan_borrow_bad_layout (base : Nat) (slots : StateSlots) (bad : Binding) :
    ((scanPartialFrame base slots []).bindings.map
      (fun b => match ([scanInitialBad base].zip [bad]).find? (fun pair => pair.1.decl.name == b.decl.name) with
        | none => b
        | some (_,src) => { b with cell := src.cell,root := src.root })) = scanBindings base slots bad := by rfl

#print axioms scan_initial_root
#print axioms scan_partial_bad_root
#print axioms root_bad_root
#print axioms scan_borrow_bad_layout
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
