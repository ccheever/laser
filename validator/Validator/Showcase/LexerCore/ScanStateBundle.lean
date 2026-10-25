import Validator.Showcase.LexerCore.RootBundles
import Validator.Showcase.LexerCore.TwoResults

/-!
[inferred] Extract the actual complete lexer-state root from a live scan frame.
The cell identifiers remain arbitrary, so this also covers forwarded inout state.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — borrow the complete eight-field state root.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 8192

structure StateSlots where
  ntok : Nat
  nref : Nat
  depth : Nat
  line : Nat
  base : Nat
  seen : Nat
  first : Nat
  second : Nat
  root : Nat

def StateSlots.cells (s : StateSlots) : List Nat :=
  [s.ntok,s.nref,s.depth,s.line,s.base,s.seen,s.first,s.second]

def stateBindings (stem : Name) (s : StateSlots) : List Binding :=
  [⟨⟨stem++".ntok",.int .w64 .unsigned .size,stem⟩,s.ntok,s.root⟩,
   ⟨⟨stem++".nref",.int .w64 .unsigned .size,stem⟩,s.nref,s.root⟩,
   ⟨⟨stem++".depth",.int .w64 .unsigned .size,stem⟩,s.depth,s.root⟩,
   ⟨⟨stem++".line",.int .w32 .unsigned .machine,stem⟩,s.line,s.root⟩,
   ⟨⟨stem++".base",.int .w64 .unsigned .size,stem⟩,s.base,s.root⟩,
   ⟨⟨stem++".seen",.int .w64 .unsigned .size,stem⟩,s.seen,s.root⟩,
   ⟨⟨stem++".first",.int .w32 .unsigned .machine,stem⟩,s.first,s.root⟩,
   ⟨⟨stem++".second",.int .w32 .unsigned .machine,stem⟩,s.second,s.root⟩]

def StateBundle (c : Config) (stem : Name) (slots : StateSlots) : Prop :=
  rootBindings c.frame (LexState.names stem) = .ok (stateBindings stem slots) ∧
  (∀ pair ∈ (LexState.names stem).zip (stateBindings stem slots),
    c.frame.binding pair.1 = .ok pair.2) ∧
  slots.cells.Pairwise (· ≠ ·) ∧ (∀ cell ∈ slots.cells, cell < c.state.nextCell) ∧ slots.root < c.state.nextCell

 theorem scan_state_bundle (live : LiveFrame LaserFragment.fn_934 c) :
    ∃ slots, StateBundle c "s@1319" slots := by
  have getField (name : Name) (ty : Ty)
      (declared : LaserFragment.fn_934.locals.find? (·.name == name) = some ⟨name,ty,"s@1319"⟩) :
      ∃ b, c.frame.binding name = .ok b ∧ b.decl = ⟨name,ty,"s@1319"⟩ :=
    binding_of_decl live.shape declared
  obtain ⟨b0,h0,d0⟩ := getField "s@1319.ntok" (.int .w64 .unsigned .size) rfl
  obtain ⟨b1,h1,d1⟩ := getField "s@1319.nref" (.int .w64 .unsigned .size) rfl
  obtain ⟨b2,h2,d2⟩ := getField "s@1319.depth" (.int .w64 .unsigned .size) rfl
  obtain ⟨b3,h3,d3⟩ := getField "s@1319.line" (.int .w32 .unsigned .machine) rfl
  obtain ⟨b4,h4,d4⟩ := getField "s@1319.base" (.int .w64 .unsigned .size) rfl
  obtain ⟨b5,h5,d5⟩ := getField "s@1319.seen" (.int .w64 .unsigned .size) rfl
  obtain ⟨b6,h6,d6⟩ := getField "s@1319.first" (.int .w32 .unsigned .machine) rfl
  obtain ⟨b7,h7,d7⟩ := getField "s@1319.second" (.int .w32 .unsigned .machine) rfl
  have rootEq (b : Binding) (member : b ∈ c.frame.bindings) (declRoot : b.decl.root = "s@1319") :
      b.root = b0.root :=
    (live.roots b member b0 (binding_member h0)).mpr (declRoot.trans (by rw [d0]))
  have r1 := rootEq b1 (binding_member h1) (by rw [d1])
  have r2 := rootEq b2 (binding_member h2) (by rw [d2])
  have r3 := rootEq b3 (binding_member h3) (by rw [d3])
  have r4 := rootEq b4 (binding_member h4) (by rw [d4])
  have r5 := rootEq b5 (binding_member h5) (by rw [d5])
  have r6 := rootEq b6 (binding_member h6) (by rw [d6])
  have r7 := rootEq b7 (binding_member h7) (by rw [d7])
  let slots : StateSlots := ⟨b0.cell,b1.cell,b2.cell,b3.cell,b4.cell,b5.cell,b6.cell,b7.cell,b0.root⟩
  have sourceShape : [b0,b1,b2,b3,b4,b5,b6,b7] = stateBindings "s@1319" slots := by
    simp only [stateBindings,slots,List.cons.injEq,and_true]
    exact ⟨by cases b0; simp_all,by cases b1; simp_all,by cases b2; simp_all,
      by cases b3; simp_all,by cases b4; simp_all,by cases b5; simp_all,
      by cases b6; simp_all,by cases b7; simp_all⟩
  have rootNames := root_member_names live.shape live.roots (binding_member h0)
  have namesEq : (c.frame.bindings.filter (·.root == b0.root)).map (·.decl.name) = LexState.names "s@1319" := by
    rw [rootNames,d0]
    rfl
  have lookups : (LexState.names "s@1319").mapM c.frame.binding = .ok [b0,b1,b2,b3,b4,b5,b6,b7] := by
    simp [LexState.names,List.mapM,List.mapM.loop,h0,h1,h2,h3,h4,h5,h6,h7,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  refine ⟨slots,?_,?_,?_,?_,(live.bounds b0 (binding_member h0)).2⟩
  · rw [←sourceShape]
    exact root_bindings_ok c.frame _ _ (by decide) (by decide) lookups rfl namesEq
  · rw [←sourceShape]
    intro pair member
    simp only [LexState.names,List.zip_cons_cons,List.zip_nil_right,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals assumption
  · have ne (n m : Name) (b d : Binding) (left : c.frame.binding n = .ok b)
        (right : c.frame.binding m = .ok d) (names : n ≠ m) : b.cell ≠ d.cell :=
      binding_cell_ne_of_name_ne live.distinct left right names
    simp only [StateSlots.cells,slots]
    simp only [List.pairwise_cons]
    simp only [List.mem_cons,List.not_mem_nil,or_false,forall_eq_or_imp,forall_eq]
    simp only [List.Pairwise.nil,not_false_eq_true,and_true,true_and,and_assoc]
    simp only [forall_const,false_implies,and_true,and_assoc]
    exact ⟨ne _ _ _ _ h0 h1 (by decide),ne _ _ _ _ h0 h2 (by decide),ne _ _ _ _ h0 h3 (by decide),
      ne _ _ _ _ h0 h4 (by decide),ne _ _ _ _ h0 h5 (by decide),ne _ _ _ _ h0 h6 (by decide),ne _ _ _ _ h0 h7 (by decide),
      ne _ _ _ _ h1 h2 (by decide),ne _ _ _ _ h1 h3 (by decide),ne _ _ _ _ h1 h4 (by decide),
      ne _ _ _ _ h1 h5 (by decide),ne _ _ _ _ h1 h6 (by decide),ne _ _ _ _ h1 h7 (by decide),
      ne _ _ _ _ h2 h3 (by decide),ne _ _ _ _ h2 h4 (by decide),ne _ _ _ _ h2 h5 (by decide),
      ne _ _ _ _ h2 h6 (by decide),ne _ _ _ _ h2 h7 (by decide),
      ne _ _ _ _ h3 h4 (by decide),ne _ _ _ _ h3 h5 (by decide),ne _ _ _ _ h3 h6 (by decide),ne _ _ _ _ h3 h7 (by decide),
      ne _ _ _ _ h4 h5 (by decide),ne _ _ _ _ h4 h6 (by decide),ne _ _ _ _ h4 h7 (by decide),
      ne _ _ _ _ h5 h6 (by decide),ne _ _ _ _ h5 h7 (by decide),ne _ _ _ _ h6 h7 (by decide)⟩
  · intro cell member
    simp only [StateSlots.cells,slots,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals first
      | exact (live.bounds b0 (binding_member h0)).1
      | exact (live.bounds b1 (binding_member h1)).1
      | exact (live.bounds b2 (binding_member h2)).1
      | exact (live.bounds b3 (binding_member h3)).1
      | exact (live.bounds b4 (binding_member h4)).1
      | exact (live.bounds b5 (binding_member h5)).1
      | exact (live.bounds b6 (binding_member h6)).1
      | exact (live.bounds b7 (binding_member h7)).1

#print axioms scan_state_bundle
end Validator.Showcase.FragmentV1.Lexer
