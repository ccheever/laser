import S4Shape.V2.RootJoint.PhysicalFront
import S4Shape.V2.EntryAllocation
import S4Shape.V2.Prep.RootScalar

-- @ref LLP 0002.003#118-s4-the-route — construct a compact local root state without imposing equality of dead caller cells.
namespace S4Shape.V2.RootJoint.CallsProjection
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules
open RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def frame (a : EntryInput) : Frame :=
  ⟨shapeRoot.name,allocatedBindings 0 shapeRoot.locals,entryBuffers lexerS3 a,shapeRoot.results⟩

theorem frame_shape : (frame a).bindings.map (·.decl) = shapeRoot.locals := by
  change (allocatedBindings 0 shapeRoot.locals).map (·.decl) = shapeRoot.locals
  decide +kernel

theorem frame_cells : (frame a).bindings.map (·.cell) = List.range 80 := by
  change (allocatedBindings 0 shapeRoot.locals).map (·.cell) = List.range 80
  decide +kernel

theorem frame_distinct : Hoare.CellDistinct (frame a) := by
  unfold Hoare.CellDistinct
  rw [frame_cells]
  exact List.nodup_range

theorem frame_bounds (b : Binding) (member : b ∈ (frame a).bindings) : b.cell < 80 ∧ b.root < 80 := by
  have cell : b.cell ∈ List.range 80 := by
    rw [←frame_cells]
    exact List.mem_map.mpr ⟨b,member,rfl⟩
  exact ⟨List.mem_range.mp cell,(EntryProof.allocated_roots shapeRoot.locals).1 b member⟩

def cells (a : EntryInput) (c : Config) (cell : Nat) : Option Value := do
  let b ← (frame a).bindings.find? (·.cell == cell)
  match c.frame.read c.state b.decl.name with
  | .ok value => some value
  | .error _ => none

def project (a : EntryInput) (c : Config) : Config :=
  ⟨{c.state with cells := cells a c,nextCell := 80},frame a,[],[]⟩

theorem live : LiveFrame shapeRoot (project a c) := by
  refine ⟨rfl,rfl,frame_shape,frame_distinct,frame_bounds,?_,?_,by simp [project]⟩
  · exact (EntryProof.allocated_roots shapeRoot.locals).2
  · intro cell bound
    change 80 ≤ cell at bound
    change cells a c cell = none
    have absent : (frame a).bindings.find? (·.cell == cell) = none := by
      apply List.find?_eq_none.mpr
      intro b member equal
      have same : b.cell = cell := by simpa using equal
      have small := (frame_bounds b member).1
      omega
    simp [cells,absent]

theorem read (binding : (frame a).binding name = .ok b)
    (source : c.frame.read c.state name = .ok value) :
    (project a c).frame.read (project a c).state name = .ok value := by
  have member := Hoare.binding_member binding
  have selected : (frame a).bindings.find? (·.cell == b.cell) = some b := by
    cases found : (frame a).bindings.find? (·.cell == b.cell) with
    | none =>
      have absent := List.find?_eq_none.mp found b member
      simp at absent
    | some e =>
      have same : e.cell = b.cell := by simpa using List.find?_some found
      have eq := Hoare.cell_injective frame_distinct (List.mem_of_find?_eq_some found) member same
      exact congrArg some eq
  have named := Hoare.binding_name binding
  change ((frame a).binding name >>= fun b => (cells a c b.cell).toExcept ("uninitialized local: " ++ name)) = .ok value
  rw [binding]
  change (cells a c b.cell).toExcept ("uninitialized local: " ++ name) = .ok value
  unfold cells
  rw [selected]
  change (match c.frame.read c.state b.decl.name with
    | .ok value => some value
    | .error _ => none).toExcept ("uninitialized local: " ++ name) = .ok value
  rw [named,source]
  rfl

theorem inputs (source : Inputs c env)
    (declared : ∀ nv ∈ env, ∃ decl ∈ shapeRoot.locals, decl.name = nv.1) :
    Inputs (project a c) env := by
  intro nv member
  obtain ⟨decl,declMember,named⟩ := declared nv member
  have unique : (shapeRoot.locals.map (·.name)).Nodup := by decide +kernel
  have found : shapeRoot.locals.find? (·.name == nv.1) = some decl := by
    cases selected : shapeRoot.locals.find? (·.name == nv.1) with
    | none =>
      have absent := List.find?_eq_none.mp selected decl declMember
      simp [named] at absent
    | some other =>
      have sameName : other.name = decl.name := by simpa only [named,beq_iff_eq] using List.find?_some selected
      have eq := member_eq_of_key unique (List.mem_of_find?_eq_some selected) declMember sameName
      exact congrArg some eq
  obtain ⟨b,binding,_⟩ := Hoare.binding_of_decl (frame_shape (a := a)) found
  exact read binding (source nv member)

theorem core_declarations : Stages.coreNames.all (fun name => shapeRoot.locals.any (·.name == name)) = true := by
  decide +kernel

theorem pair (current : RootSplit.Current a c s count)
    (consumed : c.frame.read c.state "consumed@5293" = .ok (u64 a.n)) :
    Stages.StatePair a (.header previous) c (project a c) := by
  have source := RootPhysical.env_inputs current (by
    intro nv member
    have same := List.mem_singleton.mp member
    subst nv
    exact consumed)
  refine ⟨(fun _ _ => ⟨rfl,rfl⟩),?_,live,rfl,?_,?_⟩
  · intro name member
    change c.frame.buffer name = (frame a).buffer name
    unfold Frame.buffer
    rw [current.1.2]
    rfl
  · intro name member
    change name ∈ Stages.coreNames at member
    obtain ⟨decl,declMember,named⟩ := List.any_eq_true.mp (List.all_eq_true.mp core_declarations name member)
    have named : decl.name = name := by simpa using named
    have inEnv : name ∈ (RootPhysical.env a s count).map Prod.fst := by
      simp only [Stages.coreNames,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl <;>
        simp [RootPhysical.env,LexState.values]
    obtain ⟨nv,memberNv,nvName⟩ := List.mem_map.mp inEnv
    have sourceOne : Inputs c [nv] := by
      intro pair hp
      have eq := List.mem_singleton.mp hp
      subst pair
      exact source nv memberNv
    have out := inputs (a := a) sourceOne (by
        intro pair hp
        have same := List.mem_singleton.mp hp
        subst pair
        exact ⟨decl,declMember,named.trans nvName.symm⟩)
    simpa only [nvName] using (source nv memberNv).trans (out nv (by simp)).symm
  · change distinct ((entryBuffers lexerS3 a).map (·.name)) = true
    exact nodup_distinct (Lower.FragmentV1.Simulation.Boundary.entryStart_distinct_buffers
      lexerS3 a c.state.mem _ (Validator.S3.entry_start a c.state.mem))

#print axioms live
#print axioms inputs
#print axioms pair
end S4Shape.V2.RootJoint.CallsProjection
