import S4Shape.V2.Prep.NumberCall
import S4Shape.Callee.HelperRows

-- @ref LLP 0002.003#118-s4-the-route — pair actual number preparations at the original NumberPre.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

theorem number_prepared_pair_of_sync {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (lookup : q.function "number_overflows" = .ok LaserFragment.fn_938)
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (source : Source i.af c) (bufferFormal : Param.buffer ⟨"b","u8",false⟩ ∈ caller.params)
    (rank : 1 < callRank caller.name) (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (arg1 arg2 dst : Name) (start limit : Nat) (pool : Pool i.af c) (slice : NumberSlice i.af c.state.mem start limit) (bd : Binding)
    (read1 : c.frame.read c.state arg1 = .ok (u64 start))
    (read2 : c.frame.read c.state arg2 = .ok (u64 limit))
    (destination : c.frame.binding dst = .ok bd) (typed : bd.decl.ty = .bool)
    (pending : c.todo = .stmt (.call [dst] "number_overflows"
      [.buffer "b",.value (.local arg1),.value (.local arg2)] site) :: restF) :
    ∃ setup : PreparedPair q LaserFragment.fn_938 LaserFragment.fn_938 NumberPre c d,
      setup.entry.af = i.af ∧ setup.entry.av = i.av ∧ CallerCellsAligned setup ∧
      ∃ tail, setup.frozen.rest = tail ++ i.frozen.todo ∧ setup.variant.rest = tail ++ i.variant.todo := by
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  obtain ⟨tail,restEq,pendingV⟩ := sync_call_tasks i paired pending
  obtain ⟨ba1,binding1⟩ := read_binding read1
  obtain ⟨ba2,binding2⟩ := read_binding read2
  obtain ⟨ba1V,binding1V⟩ := sync_binding_exists i paired binding1
  obtain ⟨ba2V,binding2V⟩ := sync_binding_exists i paired binding2
  obtain ⟨bdV,destinationV⟩ := sync_binding_exists i paired destination
  have shape : c.frame.bindings.map (·.decl) = d.frame.bindings.map (·.decl) := liveF.shape.trans liveV.shape.symm
  have decl : bd.decl = bdV.decl := by
    simpa only [destination,destinationV,Except.map,Except.ok.injEq] using binding_declarations_equal shape dst
  have typedV : bdV.decl.ty = .bool := by rw [← decl]; exact typed
  have rankF : 1 < callRank c.frame.function := by rw [liveF.function]; exact rank
  have rankV : 1 < callRank d.frame.function := by rw [liveV.function]; exact rank
  have ranksF : ∀ saved ∈ c.callers, 1 < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans rank (liveF.callers saved member)
  have ranksV : ∀ saved ∈ d.callers, 1 < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans rank (liveV.callers saved member)
  have bufferV : d.frame.buffer "b" = .ok ⟨"b","b",.source,i.av.source,i.av.n+64,"u8",false⟩ := by
    have same : c.frame.buffer "b" = d.frame.buffer "b" := by
      rw [paired.frozenEffect.1,paired.variantEffect.1]
      exact i.entries.buffers ⟨"b","u8",false⟩ bufferFormal
    rw [← same,source.2,i.same.1,i.same.2.2.2.2.1]
  have namesV : distinct (d.frame.buffers.map (·.name)) = true := by
    rw [paired.variantEffect.1]; exact i.entries.variantBufferDistinct
  let parentF := {c with todo := restF}
  let parentV := {d with todo := tail ++ i.variant.todo}
  let baseF := {numberCallee i.af parentF dst start limit with todo := []}
  let baseV := {numberCallee i.av parentV dst start limit with todo := []}
  let frozen : CallSetup lexerS3 LaserFragment.fn_938 c baseF :=
    ⟨[dst],"number_overflows",[.buffer "b",.value (.local arg1),.value (.local arg2)],site,restF,pending,rfl,
      number_call_prepared i.af parentF dst arg1 arg2 start limit destination typed read1 read2 source
        (fun b member => (liveF.bounds b member).1) rankF ranksF⟩
  let variant : CallSetup q LaserFragment.fn_938 d baseV :=
    ⟨[dst],"number_overflows",[.buffer "b",.value (.local arg1),.value (.local arg2)],site,
      tail ++ i.variant.todo,pendingV,rfl,
      number_prepare_from_buffer q lookup i.av parentV dst arg1 arg2 start limit destinationV typedV
        ((paired.reads arg1).symm.trans read1) ((paired.reads arg2).symm.trans read2)
        bufferV namesV (fun b member => (liveV.bounds b member).1) rankV ranksV⟩
  have readyF : FrameReady LaserFragment.fn_938 baseF := number_ready i.af parentF dst start limit liveF.fresh rankF ranksF
  have readyV : FrameReady LaserFragment.fn_938 baseV := number_ready i.av parentV dst start limit liveV.fresh rankV ranksV
  have pre : NumberPre i.af baseF :=
    ⟨start,limit,⟨rfl,readyF⟩,number_source (dst := dst) source,number_pool (dst := dst) source pool,slice,number_inputs i.af parentF dst start limit⟩
  have formals : ∀ name ∈ LaserFragment.fn_938.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name := by
    intro name member
    change name ∈ ["begin@4894","end@4907"] at member
    rcases List.mem_cons.mp member with rfl | member
    · exact (number_inputs i.af parentF dst start limit ("begin@4894",u64 start) (by simp)).trans
        (number_inputs i.av parentV dst start limit ("begin@4894",u64 start) (by simp)).symm
    · have same := List.mem_singleton.mp member
      subst name
      exact (number_inputs i.af parentF dst start limit ("end@4907",u64 limit) (by simp)).trans
        (number_inputs i.av parentV dst start limit ("end@4907",u64 limit) (by simp)).symm
  have buffers : ∀ spec, Param.buffer spec ∈ LaserFragment.fn_938.params →
      baseF.frame.buffer spec.name = baseV.frame.buffer spec.name := by
    intro spec member
    have named : spec = ⟨"b","u8",false⟩ := by simpa [LaserFragment.fn_938] using member
    subst spec
    simp only [baseF,baseV,numberCallee,numberFrame,Frame.buffer,
      List.find?,beq_self_eq_true,Option.toExcept]
    rw [i.same.1,i.same.2.2.2.2.1]
  let map := suspended_cell_map_of_sync i paired
  let entries := scalar_entry_of_sync interface i paired frozen variant (by rfl) lookup (by rfl)
    readyF readyV rfl formals buffers map
  let setup := preparedPair_of_entries interface i paired frozen variant pre entries footprint
  refine ⟨setup,rfl,rfl,?_,tail,restEq,rfl⟩
  intro name b e source target
  change map.rename b.cell = e.cell
  exact map.named name b e source target

#print axioms number_prepared_pair_of_sync
end S4Shape.Callee
