import S4Shape.V2.Prep.CellMap
import S4Shape.Callee.PrepEntry
import S4Shape.Callee.PrepReadonly

/-!
[inferred] Actual preparation supplies storage, names, inherited constants and
freshness. The scalar-cell extension supplies the nested caller map directly.
-- @ref LLP 0002.003#118-s4-the-route — construct scalar-only nested EntryPair without a root/cell identity premise.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

theorem CallSetup.nextCell_mono (setup : CallSetup p fn caller base) :
    caller.state.nextCell ≤ base.state.nextCell := by
  have mono := step_nextCell_mono setup.step
  exact mono

theorem bindings_of_names_nodup {frame : Frame} (names : (frame.bindings.map (·.decl.name)).Nodup) :
    ∀ b ∈ frame.bindings, frame.binding b.decl.name = .ok b := by
  intro b member
  cases found : frame.bindings.find? (·.decl.name == b.decl.name) with
  | none =>
    have absent := List.find?_eq_none.mp found b member
    simp at absent
  | some e =>
    have named : e.decl.name = b.decl.name := by simpa using List.find?_some found
    have same := Hoare.member_eq_of_key names (List.mem_of_find?_eq_some found) member named
    simp only [Frame.binding,found,Option.toExcept,same]

theorem CallSetup.binding_names (setup : CallSetup p fn caller base) :
    (base.frame.bindings.map (·.decl.name)).Nodup := by
  obtain ⟨actual,frame,state,prepared,lookup,allocated,arguments,final⟩ := Frames.prepareCall_effect p
    {caller with todo := setup.rest} {base with todo := [.stmt fn.body]}
    setup.destinations setup.name setup.arguments setup.prepared
  have declarations := Frames.prepareArgs_declarations caller.frame _ prepared actual.params setup.arguments arguments
  have bindingsEq : base.frame.bindings = prepared.callee.bindings :=
    congrArg (fun c : Config => c.frame.bindings) final
  have namesEq : base.frame.bindings.map (·.decl.name) = frame.bindings.map (·.decl.name) := by
    rw [bindingsEq]
    simpa only [List.map_map,Function.comp_def] using congrArg (List.map Local.name) declarations
  rw [namesEq]
  exact allocated_names_nodup allocated

theorem CallSetup.bindings (setup : CallSetup p fn caller base) :
    ∀ b ∈ base.frame.bindings, base.frame.binding b.decl.name = .ok b :=
  bindings_of_names_nodup setup.binding_names

private theorem prepareArgs_buffer_names
    (prepared : prepareArgs caller before params args = .ok after)
    (names : (before.callee.buffers.map (·.name)).Nodup) :
    (after.callee.buffers.map (·.name)).Nodup := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases prepared; exact names
    | cons arg args =>
      change Except.error "call argument count mismatch" = Except.ok after at prepared
      contradiction
  | cons param params ih =>
    cases args with
    | nil => simp only [prepareArgs] at prepared; contradiction
    | cons arg args =>
      cases first : prepareArg caller before param arg with
      | error message => simp only [prepareArgs,first,Bind.bind,Except.bind] at prepared; contradiction
      | ok middle =>
        have tail : prepareArgs caller middle params args = .ok after := by
          simpa only [prepareArgs,first,Bind.bind,Except.bind] using prepared
        exact ih tail (Frames.argument_buffer_names caller before middle param arg first names)

theorem CallSetup.buffer_distinct (setup : CallSetup p fn caller base)
    (names : distinct (caller.frame.buffers.map (·.name)) = true) :
    distinct (base.frame.buffers.map (·.name)) = true := by
  obtain ⟨actual,frame,state,prepared,lookup,allocated,arguments,final⟩ := Frames.prepareCall_effect p
    {caller with todo := setup.rest} {base with todo := [.stmt fn.body]}
    setup.destinations setup.name setup.arguments setup.prepared
  have empty := (Frames.allocateFrame_effect actual caller.state frame state allocated).2.2.1
  have firstNames := prepareArgs_buffer_names arguments (by simp only [empty,List.map_nil,List.nodup_nil])
  have poolNames : ((caller.frame.buffers.filter (·.role == .constant)).map (·.name)).Nodup :=
    (Hoare.distinct_nodup names).sublist (List.Sublist.map _ List.filter_sublist)
  have collision := Frames.prepareCall_noPoolCollision p {caller with todo := setup.rest}
    {base with todo := [.stmt fn.body]} setup.destinations setup.name setup.arguments actual frame state prepared
    setup.prepared lookup allocated arguments
  have buffersEq : base.frame.buffers = prepared.callee.buffers ++ caller.frame.buffers.filter (·.role == .constant) :=
    congrArg (fun c : Config => c.frame.buffers) final
  apply Hoare.nodup_distinct
  rw [buffersEq,List.map_append]
  apply List.nodup_append.mpr
  refine ⟨firstNames,poolNames,?_⟩
  intro x hx y hy same
  obtain ⟨buffer,member,name⟩ := List.mem_map.mp hx
  obtain ⟨pool,poolMember,poolName⟩ := List.mem_map.mp hy
  have absent := List.any_eq_false.mp collision pool poolMember
  apply absent
  apply List.any_eq_true.mpr
  exact ⟨buffer,member,by simp only [name,poolName,same,beq_self_eq_true]⟩

theorem CallSetup.no_inout_fresh (setup : CallSetup p fn caller base)
    (lookup : p.function setup.name = .ok fn) (noInouts : inoutNames fn = [])
    (b : Binding) (member : b ∈ base.frame.bindings) : caller.state.nextCell ≤ b.cell := by
  apply setup.owned_fresh b member
  intro actual actualLookup
  have same : actual = fn := Except.ok.inj (actualLookup.symm.trans lookup)
  subst actual
  exact owns_of_noInouts noInouts b

theorem sync_call_storage_entries {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup q vn d baseV) :
    CallStorage frozen ∧ CallStorage variant := by
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  have bindingsF : ∀ b ∈ c.frame.bindings, c.frame.binding b.decl.name = .ok b := by
    rw [paired.frozenEffect.1]; exact i.entries.frozenBindings
  have bindingsV : ∀ b ∈ d.frame.bindings, d.frame.binding b.decl.name = .ok b := by
    rw [paired.variantEffect.1]; exact i.entries.variantBindings
  exact ⟨callStorage_of_prepared frozen (binding_names_nodup liveF.distinct bindingsF) liveF.distinct
      (fun b member => (liveF.bounds b member).1),
    callStorage_of_prepared variant (binding_names_nodup liveV.distinct bindingsV) liveV.distinct
      (fun b member => (liveV.bounds b member).1)⟩

theorem prepared_constant_buffers {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup q vn d baseV) :
    ∀ pool ∈ lexerS3.constants, baseF.frame.buffer pool.name = baseV.frame.buffer pool.name := by
  intro pool member
  have memberQ : pool ∈ q.constants := by rw [interface.constants]; exact member
  obtain ⟨placement,_,buffer,_⟩ := i.pools pool memberQ
  have target : d.frame.buffer pool.name = .ok
      ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩ := by
    rw [paired.variantEffect.1]; exact buffer
  have source : c.frame.buffer pool.name = .ok
      ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩ := by
    rw [paired.frozenEffect.1,i.entries.constants pool member]; exact buffer
  let descriptor : Buffer := ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩
  exact (frozen.constant_buffer (buffer := descriptor) source rfl).trans
    (variant.constant_buffer (buffer := descriptor) target rfl).symm

theorem owns_of_not_inout (outside : b.decl.name ∉ inoutNames fn) : Frames.owns fn b = true := by
  have absent : Lower.FragmentV1.inoutFormal fn b.decl.name = false := by
    apply Bool.eq_false_iff.mpr
    intro present
    obtain ⟨param,member,named⟩ := List.any_eq_true.mp present
    cases param with
    | value name => cases named
    | buffer spec => cases named
    | inout names =>
      have listed : b.decl.name ∈ names := by simpa using named
      exact outside (List.mem_flatMap.mpr ⟨.inout names,member,listed⟩)
  simp only [Frames.owns,absent,Bool.not_false]

theorem CallSetup.private_fresh (setup : CallSetup p fn caller base)
    (lookup : p.function setup.name = .ok fn)
    (b : Binding) (member : b ∈ base.frame.bindings) (outside : b.decl.name ∉ inoutNames fn) :
    caller.state.nextCell ≤ b.cell := by
  apply setup.owned_fresh b member
  intro actual actualLookup
  have same : actual = fn := Except.ok.inj (actualLookup.symm.trans lookup)
  subst actual
  exact owns_of_not_inout outside

/-- Only the actual callee's ready frames, parameter modes, argument values and
explicit buffer views remain. Storage, the caller map, private freshness, all
suspended bounds, name lookups and inherited constants are constructed here. -/
noncomputable def prepared_entry_of_sync {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup q vn d baseV)
    (lookupF : lexerS3.function frozen.name = .ok fn) (lookupV : q.function variant.name = .ok vn)
    (readyF : FrameReady fn baseF) (readyV : FrameReady vn baseV) (modes : vn.params = fn.params)
    (formals : ∀ name ∈ fn.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name)
    (buffers : ∀ spec, Param.buffer spec ∈ fn.params → baseF.frame.buffer spec.name = baseV.frame.buffer spec.name)
    (map : SuspendedCellMap c d)
    (inouts : ∀ ns, Param.inout ns ∈ fn.params → ∀ name ∈ ns,
      ∃ b e, baseF.frame.binding name = .ok b ∧ baseV.frame.binding name = .ok e ∧
        map.owns b.cell ∧ map.rename b.cell = e.cell)
    (aliases : AliasEqual fn baseF baseV) : EntryPair fn vn (Public i.af) baseF baseV := by
  have storageF := (sync_call_storage_entries i paired frozen variant).1
  have storageV := (sync_call_storage_entries i paired frozen variant).2
  have liveF := (sync_live_frames i paired).1
  have liveV := (sync_live_frames i paired).2
  have targetBounds : ∀ saved ∈ baseV.callers, ∀ b ∈ saved.frame.bindings, b.cell < d.state.nextCell := by
    intro saved member b owned
    rw [variant.callers] at member
    rcases List.mem_cons.mp member with rfl | member
    · exact (liveV.bounds b owned).1
    · exact variant_caller_bounds_at_sync i paired saved member b owned
  have freshF := frozen.private_fresh lookupF
  have freshV := variant.private_fresh lookupV
  refine {
    frozenReady := readyF
    variantReady := readyV
    parameterModes := modes
    frozenBindings := frozen.bindings
    variantBindings := variant.bindings
    variantBufferDistinct := variant.buffer_distinct (by rw [paired.variantEffect.1]; exact i.entries.variantBufferDistinct)
    variantPrivateFresh := ?_
    variantCallerBounds := ?_
    formals := formals
    buffers := buffers
    constants := prepared_constant_buffers interface i paired frozen variant
    cells := {
      owns := map.owns
      rename := map.rename
      injective := map.injective
      callers := ?_
      inouts := inouts
      bounds := ?_
      values := ?_
      publicOnly := ?_
      frozenSeparation := ?_
      variantSeparation := ?_ }
    aliases := aliases
    memory := ?_ }
  · intro saved member owned ownedMember b memberB outside
    have lower := targetBounds saved member owned ownedMember
    have upper := freshV b memberB outside
    omega
  · intro saved member b owned
    exact Nat.lt_of_lt_of_le (targetBounds saved member b owned) variant.nextCell_mono
  · intro saved member b owned
    rw [frozen.callers] at member
    rcases List.mem_cons.mp member with rfl | member
    · exact map.current b owned
    · exact map.callers saved member b owned
  · intro cell owned
    exact ⟨Nat.lt_of_lt_of_le (map.bounds cell owned).1 frozen.nextCell_mono,
      Nat.lt_of_lt_of_le (map.bounds cell owned).2 variant.nextCell_mono⟩
  · intro cell owned
    exact (storageF.oldCells cell (map.bounds cell owned).1).trans
      ((map.values cell owned).trans (storageV.oldCells _ (map.bounds cell owned).2).symm)
  · intro cell owned
    left
    rcases map.publicOnly cell owned with ⟨b,member,same⟩ | ⟨saved,member,b,owned,same⟩
    · exact ⟨⟨c.frame,frozen.rest,frozen.destinations⟩,by rw [frozen.callers]; simp,b,member,same⟩
    · exact ⟨saved,by rw [frozen.callers]; exact List.mem_cons_of_mem _ member,b,owned,same⟩
  · intro b member owned
    apply Classical.byContradiction
    intro outside
    have lower := (map.bounds b.cell owned).1
    have upper := freshF b member outside
    omega
  · intro b member cell owned same
    apply Classical.byContradiction
    intro outside
    have outsideV : b.decl.name ∉ inoutNames vn := by simpa only [inoutNames,modes] using outside
    have lower := (map.bounds cell owned).2
    have upper := freshV b member outsideV
    omega
  · intro addr visible
    simpa only [frozen.memory.1,frozen.memory.2,variant.memory.1,variant.memory.2] using paired.memory addr visible

noncomputable def scalar_entry_of_sync {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup q vn d baseV)
    (lookupF : lexerS3.function frozen.name = .ok fn) (lookupV : q.function variant.name = .ok vn)
    (noInouts : inoutNames fn = [])
    (readyF : FrameReady fn baseF) (readyV : FrameReady vn baseV) (modes : vn.params = fn.params)
    (formals : ∀ name ∈ fn.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name)
    (buffers : ∀ spec, Param.buffer spec ∈ fn.params → baseF.frame.buffer spec.name = baseV.frame.buffer spec.name)
    (map : SuspendedCellMap c d) : EntryPair fn vn (Public i.af) baseF baseV := by
  apply prepared_entry_of_sync interface i paired frozen variant lookupF lookupV readyF readyV modes formals buffers map
  · intro names formal name member
    have impossible : name ∈ inoutNames fn := List.mem_flatMap.mpr ⟨.inout names,formal,member⟩
    simp only [noInouts,List.not_mem_nil] at impossible
  · intro names formal x member
    have impossible : x ∈ inoutNames fn := List.mem_flatMap.mpr ⟨.inout names,formal,member⟩
    simp only [noInouts,List.not_mem_nil] at impossible

#print axioms prepared_entry_of_sync
#print axioms scalar_entry_of_sync
#print axioms sync_call_storage_entries
#print axioms prepared_constant_buffers
end S4Shape.Callee
