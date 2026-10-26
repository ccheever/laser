import Validator.Lower.FragmentV1.Simulation.Boundary.EntrySource
import Validator.Showcase.LexerCore.FrameReadyTwo

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — fresh root allocations preserve coherent record roots without reducing a function body.
namespace S4Shape.V2.EntryProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation.Boundary
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def RootsCoherent (bs : List Binding) : Prop :=
  ∀ b ∈ bs, ∀ d ∈ bs, b.root = d.root ↔ b.decl.root = d.decl.root

private theorem roots_step (bs : List Binding) (decl : Local) (k : Nat)
    (bounds : ∀ b ∈ bs, b.root < k) (roots : RootsCoherent bs) :
    (∀ b ∈ allocBindingStep 0 bs (decl,k), b.root < k+1) ∧
    RootsCoherent (allocBindingStep 0 bs (decl,k)) := by
  let root := match bs.find? (fun b => b.decl.root == decl.root) with
    | some b => b.root
    | none => k
  have rootBound : root ≤ k := by
    dsimp [root]
    cases found : bs.find? (fun b => b.decl.root == decl.root) with
    | none => exact Nat.le_refl _
    | some b => exact Nat.le_of_lt (bounds b (List.mem_of_find?_eq_some found))
  have cross : ∀ b ∈ bs, b.root = root ↔ b.decl.root = decl.root := by
    intro b hb
    dsimp [root]
    cases found : bs.find? (fun b => b.decl.root == decl.root) with
    | none =>
      have different : b.decl.root ≠ decl.root := by
        have h := List.find?_eq_none.mp found b hb
        simpa only [beq_iff_eq] using h
      exact iff_of_false (by simpa using (Nat.ne_of_lt (bounds b hb))) different
    | some d =>
      have hd := List.mem_of_find?_eq_some found
      have same : d.decl.root = decl.root := beq_iff_eq.mp
        (@List.find?_some Binding (fun b => b.decl.root == decl.root) d bs found)
      simpa only [same] using roots b hb d hd
  simp only [allocBindingStep,Nat.zero_add]
  change (∀ b ∈ bs ++ [⟨decl,k,root⟩], b.root < k+1) ∧
    RootsCoherent (bs ++ [⟨decl,k,root⟩])
  constructor
  · intro b hb
    rcases List.mem_append.mp hb with hb | hb
    · exact Nat.lt_trans (bounds b hb) (Nat.lt_succ_self _)
    · have eq : b = ⟨decl,k,root⟩ := by simpa using hb
      subst b
      exact Nat.lt_succ_of_le rootBound
  · intro b hb d hd
    simp only [List.mem_append,List.mem_singleton] at hb hd
    rcases hb with hb | rfl <;> rcases hd with hd | rfl
    · exact roots b hb d hd
    · exact cross b hb
    · simpa only [eq_comm] using cross d hd
    · simp

private theorem roots_fold (locals : List Local) (bs : List Binding) (k : Nat)
    (bounds : ∀ b ∈ bs, b.root < k) (roots : RootsCoherent bs) :
    (∀ b ∈ (locals.zipIdx k).foldl (allocBindingStep 0) bs,
      b.root < k+locals.length) ∧
    RootsCoherent ((locals.zipIdx k).foldl (allocBindingStep 0) bs) := by
  induction locals generalizing bs k with
  | nil => simpa using And.intro bounds roots
  | cons decl rest ih =>
    obtain ⟨nextBounds,nextRoots⟩ := roots_step bs decl k bounds roots
    simpa only [List.zipIdx_cons,List.foldl_cons,List.length_cons,Nat.add_assoc,
      Nat.add_comm 1] using ih (allocBindingStep 0 bs (decl,k)) (k+1) nextBounds nextRoots

theorem allocated_roots (locals : List Local) :
    (∀ b ∈ CoreRules.allocatedBindings 0 locals, b.root < locals.length) ∧
    RootsCoherent (CoreRules.allocatedBindings 0 locals) := by
  have step : CoreRules.allocationStep 0 = allocBindingStep 0 := rfl
  rw [CoreRules.allocatedBindings,step]
  simpa only [Nat.zero_add] using
    roots_fold locals [] 0 (by simp) (by simp [RootsCoherent])

theorem binding_exact (frame : Frame)
    (unique : (frame.bindings.map (·.decl.name)).Nodup) :
    ∀ b ∈ frame.bindings, frame.binding b.decl.name = .ok b := by
  have helper : ∀ bs : List Binding, (bs.map (·.decl.name)).Nodup →
      ∀ b ∈ bs, bs.find? (·.decl.name == b.decl.name) = some b := by
    intro bs
    induction bs with
    | nil => simp
    | cons head tail ih =>
      intro unique b member
      obtain ⟨different,rest⟩ := List.nodup_cons.mp unique
      rcases List.mem_cons.mp member with rfl | member
      · simp
      · have ne : head.decl.name ≠ b.decl.name := by
          intro eq
          exact different (List.mem_map.mpr ⟨b,member,eq.symm⟩)
        simpa only [List.find?_cons,beq_eq_false_iff_ne.mpr ne,↓reduceIte] using ih rest b member
  intro b member
  simp only [Frame.binding,helper _ unique b member,Option.toExcept]

/-- Two by-value parameters initialize only their own fresh cells. The frame
may have any number of other locals and shared record roots. -/
theorem ready_two (fn : Function) (frame : Frame) (a : EntryInput) (m : Mem)
    (b0 b1 : Binding)
    (name : frame.function = fn.name) (results : frame.results = fn.results)
    (decls : frame.bindings.map (·.decl) = fn.locals)
    (distinct : CellDistinct frame)
    (bounds : ∀ b ∈ frame.bindings, b.cell < fn.locals.length ∧ b.root < fn.locals.length)
    (roots : RootsCoherent frame.bindings)
    (params : fn.params.flatMap paramNames = ["n@4773","tok_cap@4807"])
    (lookup0 : frame.binding "n@4773" = .ok b0)
    (lookup1 : frame.binding "tok_cap@4807" = .ok b1)
    (typed0 : b0.decl.ty.accepts (u64 a.n) = true)
    (typed1 : b1.decl.ty.accepts (u64 a.tokenCapacity) = true) :
    let initial : State := {mem := m, initialized := entryInitialized lexerS3 a, nextCell := fn.locals.length}
    let state := (initial.setCell b0.cell (u64 a.n)).setCell b1.cell (u64 a.tokenCapacity)
    FrameReady fn ⟨state,frame,[.stmt fn.body],[]⟩ := by
  let initial : State := {mem := m, initialized := entryInitialized lexerS3 a, nextCell := fn.locals.length}
  let state := (initial.setCell b0.cell (u64 a.n)).setCell b1.cell (u64 a.tokenCapacity)
  have member0 := binding_member lookup0
  have member1 := binding_member lookup1
  have name0 := binding_name lookup0
  have name1 := binding_name lookup1
  have different : b0.cell ≠ b1.cell := by
    intro eq
    have same := cell_injective distinct member0 member1 eq
    have bad := name0.symm.trans ((congrArg (·.decl.name) same).trans name1)
    contradiction
  refine ⟨name,results,decls,distinct,?_,roots,?_,?_,?_,by simp⟩
  · intro b hb
    refine ⟨(bounds b hb).1,(bounds b hb).2,?_⟩
    intro v hv
    change state.cells b.cell = some v at hv
    by_cases eq1 : b.cell = b1.cell
    · have eq := cell_injective distinct hb member1 eq1
      subst b
      have values : u64 a.tokenCapacity = v := by simpa [state,State.setCell] using hv
      simpa only [←values] using typed1
    · by_cases eq0 : b.cell = b0.cell
      · have eq := cell_injective distinct hb member0 eq0
        subst b
        have values : u64 a.n = v := by simpa [state,State.setCell,eq1] using hv
        simpa only [←values] using typed0
      · simp [state,initial,State.setCell,eq1,eq0] at hv
  · intro n hn
    rw [params] at hn
    rcases List.mem_cons.mp hn with rfl | hn
    · refine ⟨u64 a.n,?_⟩
      change frame.read state _ = _
      simp [Frame.read,lookup0,state,State.setCell,different,Option.toExcept,Bind.bind,Except.bind]
    · have eq : n = "tok_cap@4807" := by simpa using hn
      subst n
      exact ⟨u64 a.tokenCapacity,read_setCell_same lookup1⟩
  · intro b hb nonparam
    have ne0 : b.cell ≠ b0.cell := by
      intro eq
      have same := cell_injective distinct hb member0 eq
      apply nonparam
      rw [params,same,name0]
      simp
    have ne1 : b.cell ≠ b1.cell := by
      intro eq
      have same := cell_injective distinct hb member1 eq
      apply nonparam
      rw [params,same,name1]
      simp
    change state.cells b.cell = none
    simp [state,initial,State.setCell,ne0,ne1]
  · intro cell lower
    change fn.locals.length ≤ cell at lower
    have ne0 : cell ≠ b0.cell := by have := (bounds b0 member0).1; omega
    have ne1 : cell ≠ b1.cell := by have := (bounds b1 member1).1; omega
    change state.cells cell = none
    simp [state,initial,State.setCell,ne0,ne1]

#print axioms allocated_roots
#print axioms ready_two
end S4Shape.V2.EntryProof
