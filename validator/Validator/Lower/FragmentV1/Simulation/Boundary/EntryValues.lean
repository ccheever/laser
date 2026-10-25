import Validator.Lower.FragmentV1.Simulation.Boundary.EntrySource

/-!
[inferred] A defined source entry cell comes from an explicit ABI input.
This prevents a proof of ingress from assuming that undefined locals already
hold values, and retains the type check actually performed by Frame.write.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive initial scalar bindings from raw inputs.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1
set_option Elab.async false

theorem write_success (frame : Frame) (s t : State) (name : Name) (value : Value)
    (h : frame.write s name value = .ok t) :
    ∃ binding, frame.binding name = .ok binding ∧ binding.decl.ty.accepts value = true ∧
      t = s.setCell binding.cell value := by
  unfold Frame.write at h
  cases hb : frame.binding name with
  | error message => simp [hb, bind, Except.bind] at h
  | ok binding =>
    simp only [hb, bind, Except.bind] at h
    split at h
    next ht =>
      have hs : s.setCell binding.cell value = t := by simpa [pure, Except.pure] using h
      exact ⟨binding, rfl, ht, hs.symm⟩
    next => contradiction

theorem write_origin (frame : Frame) (s t : State) (name : Name) (value : Value)
    (hd : Hoare.CellDistinct frame) (h : frame.write s name value = .ok t)
    (binding : Binding) (hb : binding ∈ frame.bindings) (result : Value)
    (hv : t.cells binding.cell = some result) :
    (binding.decl.name = name ∧ result = value ∧ binding.decl.ty.accepts result = true) ∨
      s.cells binding.cell = some result := by
  obtain ⟨target, ht, htype, rfl⟩ := write_success frame s t name value h
  by_cases he : binding.cell = target.cell
  · have same := Hoare.cell_injective hd hb (Hoare.binding_member ht) he
    subst binding
    have hv' : value = result := by simpa [State.setCell] using hv
    subst result
    exact Or.inl ⟨Hoare.binding_name ht, rfl, htype⟩
  · exact Or.inr (by simpa [State.setCell, he] using hv)

theorem input_writes_origin (frame : Frame) (inputs : List (Name × Value)) (s t : State)
    (hd : Hoare.CellDistinct frame)
    (h : inputs.foldlM (fun state input => frame.write state input.1 input.2) s = .ok t)
    (binding : Binding) (hb : binding ∈ frame.bindings) (value : Value)
    (hv : t.cells binding.cell = some value) :
    ((binding.decl.name,value) ∈ inputs ∧ binding.decl.ty.accepts value = true) ∨
      s.cells binding.cell = some value := by
  induction inputs generalizing s with
  | nil =>
    have hs : s = t := by simpa [pure, Except.pure] using h
    subst t
    exact Or.inr hv
  | cons input inputs ih =>
    cases hw : frame.write s input.1 input.2 with
    | error message => simp [hw, bind, Except.bind] at h
    | ok next =>
      have hn : inputs.foldlM (fun state input => frame.write state input.1 input.2) next = .ok t := by
        simpa [hw, bind, Except.bind] using h
      rcases ih next hn with ⟨hm,htype⟩ | hi
      · exact Or.inl ⟨List.mem_cons_of_mem input hm,htype⟩
      · rcases write_origin frame s next input.1 input.2 hd hw binding hb value hi with
          ⟨hname,hvalue,htype⟩ | hi
        · exact Or.inl ⟨by simp [hname,hvalue],htype⟩
        · exact Or.inr hi

private theorem result_after (action : Except ε α) (value result : β)
    (h : (do let _ ← action; pure value) = .ok result) : result = value := by
  cases action <;> simp_all [bind, Except.bind, pure, Except.pure]

theorem start_value_origin (p : Program) (name : Name) (inputs : List (Name × Value))
    (buffers : List Buffer) (mem : Mem) (initialized : Addr → Bool) (ir : Config)
    (h : start p name inputs buffers mem initialized = .ok ir)
    (binding : Binding) (hb : binding ∈ ir.frame.bindings) (value : Value)
    (hv : ir.state.cells binding.cell = some value) :
    (binding.decl.name,value) ∈ inputs ∧ binding.decl.ty.accepts value = true := by
  cases hf : p.function name with
  | error message => simp [start, hf, bind, Except.bind] at h
  | ok fn =>
    simp only [start, hf, bind, Except.bind] at h
    split at h
    · contradiction
    · cases ha : allocateFrame fn {mem,initialized} with
      | error message => simp only [ha] at h; contradiction
      | ok pair =>
        rcases pair with ⟨frame,state⟩
        simp only [ha] at h
        cases hs : inputs.foldlM (fun s input => Frame.write {frame with buffers} s input.1 input.2) state with
        | error message => simp only [hs] at h; contradiction
        | ok next =>
          simp only [hs] at h
          have he := result_after _ _ _ h
          subst ir
          obtain ⟨_, _, _, _, hc, rfl⟩ := allocateFrame_shape fn _ frame state ha
          have hd : Hoare.CellDistinct {frame with buffers} := by
            change (frame.bindings.map (·.cell)).Pairwise Ne
            rw [hc]
            exact List.nodup_range'
          rcases input_writes_origin {frame with buffers} inputs _ next hd hs binding hb value hv with
            hi | impossible
          · exact hi
          · contradiction

theorem entryStart_value_origin (p : Program) (a : EntryInput) (mem : Mem) (ir : Config)
    (h : entryStart p a mem = .ok ir) (binding : Binding) (hb : binding ∈ ir.frame.bindings)
    (value : Value) (hv : ir.state.cells binding.cell = some value) :
    ((binding.decl.name = p.entry.logicalLength ∧ value = .bits .w64 (BitVec.ofNat 64 a.n)) ∨
      (binding.decl.name = p.entry.tokenCapacity ∧ value = .bits .w64 (BitVec.ofNat 64 a.tokenCapacity))) ∧
      binding.decl.ty.accepts value = true := by
  have hi : (binding.decl.name,value) ∈
      [(p.entry.logicalLength,.bits .w64 (BitVec.ofNat 64 a.n)),
       (p.entry.tokenCapacity,.bits .w64 (BitVec.ofNat 64 a.tokenCapacity))] ∧
        binding.decl.ty.accepts value = true := by
    cases hvalid : p.validate with
    | error message => simp [entryStart, startChecked, hvalid, bind, Except.bind] at h
    | ok result =>
      cases result
      simp only [entryStart, startChecked, hvalid, bind, Except.bind] at h
      exact start_value_origin p p.entry.function _ _ mem _ ir h binding hb value hv
  simpa only [List.mem_cons, List.not_mem_nil, or_false, Prod.mk.injEq] using hi

#print axioms write_origin
#print axioms entryStart_value_origin
end Validator.Lower.FragmentV1.Simulation.Boundary
