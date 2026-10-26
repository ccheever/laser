import S4Shape.V2.Prep.ScalarEntry
import Validator.Showcase.LexerLeaf.Scanners.Common

/-!
[inferred] An actual pending at call constructs both CallSetups, the frozen
original AtPre, the repaired EntryPair and caller-name alignment. The caller
inputs are retained verbatim.
-- @ref LLP 0002.003#118-s4-the-route — discharge prepared scalar lookahead entries from current Sync and the frozen source view.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

private theorem at_prepare_from_buffer
    (lookup : p.function "at" = .ok LaserFragment.fn_944)
    (buffer : c.frame.buffer "b" = .ok ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩)
    (names : distinct (c.frame.buffers.map (·.name)) = true)
    (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function)
    (arg dst : Name) (ba bd : Binding) (index : BitVec 64)
    (harg : c.frame.binding arg = .ok ba) (hread : c.frame.read c.state arg = .ok (.bits .w64 index))
    (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = .int .w8 .unsigned .machine) :
    prepareCall p c [dst] "at" [.buffer "b",.value (.local arg)] =
      .ok {atCallee a c dst index with todo := [.stmt LaserFragment.fn_944.body]} := by
  have noRec := no_at_recursion rank ranks
  have hpools := source_pool_names buffer names
  have collisionProp : ¬ ∃ b ∈ c.frame.buffers, (b.role == .constant) = true ∧ b.name = "b" := by
    rintro ⟨b,hb,hr,hn⟩
    exact hpools b (List.mem_filter.mpr ⟨hb,hr⟩) hn
  have hd : distinct [dst] = true := by simp [distinct,List.eraseDups_cons]
  have ht : (bd.decl.ty == .int .w8 .unsigned .machine) = true := by rw [htype]; rfl
  have roots : Showcase.FragmentV1.reads c.frame (.local arg) = .ok [.scalar ba.root] := by
    simp [Showcase.FragmentV1.reads,harg,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have snapshot : Showcase.FragmentV1.eval c.frame {c.state with nextCell := c.state.nextCell+6}
      (.local arg) = .ok (.bits .w64 index) := hread
  simp only [prepareCall,noRec,Bool.false_eq_true,↓reduceIte,lookup,
    show LaserFragment.fn_944.results = [.int .w8 .unsigned .machine] from rfl,
    Bind.bind,Except.bind,List.length_cons,List.length_nil,bne_self_eq_false,hd,
    Bool.not_true,Bool.or_false,List.mapM,List.mapM.loop,hdst,List.zip_cons_cons,
    List.zip_nil_right,List.all_cons,List.all_nil,ht,Bool.and_self,at_allocate]
  simp [show LaserFragment.fn_944.params = [.buffer ⟨"b","u8",false⟩,.value "i@698"] from rfl,
    prepareArgs,prepareArg,roots,snapshot,buffer,Frame.write,Frame.binding,List.find?,State.setCell,htype,ht,
    at_binding,atFrame,atCallee,overlap,collisionProp,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
    Ty.accepts,show (Ty.int .w8 .unsigned .machine == Ty.int .w8 .unsigned .machine) = true from rfl,
    show (Width.w64 == Width.w64) = true from rfl]
  intro b hb hr hn
  exact collisionProp ⟨b,hb,hr,hn.symm⟩

theorem sync_call_tasks {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (pending : c.todo = .stmt (.call dst name args site) :: restF) :
    ∃ tail, restF = tail ++ i.frozen.todo ∧
      d.todo = .stmt (.call dst name args site) :: (tail ++ i.variant.todo) := by
  obtain ⟨active,nonempty,todoF,todoV,_⟩ := paired.control
  cases active with
  | nil => exact False.elim (nonempty rfl)
  | cons task tail =>
    have same := List.cons.inj (todoF.symm.trans pending)
    rw [same.1] at todoV
    exact ⟨tail,same.2.symm,todoV⟩

theorem read_binding {frame : Frame} {state : State} (read : frame.read state name = .ok value) :
    ∃ b, frame.binding name = .ok b := by
  unfold Frame.read at read
  cases found : frame.binding name with
  | error message => simp only [found,Bind.bind,Except.bind] at read; contradiction
  | ok b => exact ⟨b,rfl⟩

/-- No prepared-entry hypothesis, target execution, or call-budget hypothesis.
The frozen helper precondition and original caller inputs are constructed. -/
theorem at_prepared_pair_of_sync {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (lookup : q.function "at" = .ok LaserFragment.fn_944)
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (source : Source i.af c) (bufferFormal : Param.buffer ⟨"b","u8",false⟩ ∈ caller.params)
    (rank : 0 < callRank caller.name) (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (arg dst : Name) (index : BitVec 64) (bd : Binding)
    (read : c.frame.read c.state arg = .ok (.bits .w64 index))
    (destination : c.frame.binding dst = .ok bd) (typed : bd.decl.ty = .int .w8 .unsigned .machine)
    (pending : c.todo = .stmt (.call [dst] "at" [.buffer "b",.value (.local arg)] site) :: restF) :
    ∃ setup : PreparedPair q LaserFragment.fn_944 LaserFragment.fn_944 AtPre c d,
      setup.entry.af = i.af ∧ setup.entry.av = i.av ∧ CallerCellsAligned setup ∧
      ∃ tail, setup.frozen.rest = tail ++ i.frozen.todo ∧ setup.variant.rest = tail ++ i.variant.todo := by
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  obtain ⟨tail,restEq,pendingV⟩ := sync_call_tasks i paired pending
  obtain ⟨ba,binding⟩ := read_binding read
  obtain ⟨baV,bindingV⟩ := sync_binding_exists i paired binding
  obtain ⟨bdV,destinationV⟩ := sync_binding_exists i paired destination
  have shape : c.frame.bindings.map (·.decl) = d.frame.bindings.map (·.decl) := liveF.shape.trans liveV.shape.symm
  have decl : bd.decl = bdV.decl := by
    simpa only [destination,destinationV,Except.map,Except.ok.injEq] using binding_declarations_equal shape dst
  have typedV : bdV.decl.ty = .int .w8 .unsigned .machine := by rw [← decl]; exact typed
  have rankF : 0 < callRank c.frame.function := by rw [liveF.function]; exact rank
  have rankV : 0 < callRank d.frame.function := by rw [liveV.function]; exact rank
  have ranksF : ∀ saved ∈ c.callers, 0 < callRank saved.frame.function :=
    fun saved member => Nat.lt_trans rank (liveF.callers saved member)
  have ranksV : ∀ saved ∈ d.callers, 0 < callRank saved.frame.function :=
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
  let baseF := atCallee i.af parentF dst index
  let baseV := atCallee i.av parentV dst index
  let frozen : CallSetup lexerS3 LaserFragment.fn_944 c baseF :=
    ⟨[dst],"at",[.buffer "b",.value (.local arg)],site,restF,pending,rfl,
      at_prepare (c := parentF) source rankF ranksF (fun b member => (liveF.bounds b member).1)
        arg dst ba bd binding read destination typed⟩
  let variant : CallSetup q LaserFragment.fn_944 d baseV :=
    ⟨[dst],"at",[.buffer "b",.value (.local arg)],site,tail ++ i.variant.todo,pendingV,rfl,
      at_prepare_from_buffer (c := parentV) lookup bufferV namesV rankV ranksV arg dst baV bdV index bindingV
        ((paired.reads arg).symm.trans read) destinationV typedV⟩
  have readyF : FrameReady LaserFragment.fn_944 baseF := at_ready liveF.fresh rankF ranksF
  have readyV : FrameReady LaserFragment.fn_944 baseV := at_ready liveV.fresh rankV ranksV
  have pre : AtPre i.af baseF :=
    ⟨index,⟨rfl,readyF⟩,at_source source,at_inputs i.af parentF dst index⟩
  have formals : ∀ name ∈ LaserFragment.fn_944.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name := by
    intro name member
    have named : name = "i@698" := by simpa [LaserFragment.fn_944,paramNames] using member
    subst name
    exact (at_inputs i.af parentF dst index ("i@698",.bits .w64 index) (by simp)).trans (at_inputs i.av parentV dst index ("i@698",.bits .w64 index) (by simp)).symm
  have buffers : ∀ spec, Param.buffer spec ∈ LaserFragment.fn_944.params →
      baseF.frame.buffer spec.name = baseV.frame.buffer spec.name := by
    intro spec member
    have named : spec = ⟨"b","u8",false⟩ := by simpa [LaserFragment.fn_944] using member
    subst spec
    simp only [baseF,baseV,atCallee,atFrame,Frame.buffer,List.find?,beq_self_eq_true,ite_true,Option.toExcept]
    rw [i.same.1,i.same.2.2.2.2.1]
  let map := suspended_cell_map_of_sync i paired
  let entries := scalar_entry_of_sync interface i paired frozen variant (by rfl) lookup (by rfl)
    readyF readyV rfl formals buffers map
  let setup := preparedPair_of_entries interface i paired frozen variant pre entries footprint
  refine ⟨setup,rfl,rfl,?_,tail,restEq,rfl⟩
  intro name b e source target
  change map.rename b.cell = e.cell
  exact map.named name b e source target

#print axioms at_prepared_pair_of_sync
end S4Shape.Callee
