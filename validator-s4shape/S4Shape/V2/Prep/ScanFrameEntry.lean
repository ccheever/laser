import S4Shape.V2.Prep.TemplateEntry
import S4Shape.V2.Prep.Footprints
import S4Shape.Callee.LiteWireLeaves
import Validator.Showcase.LexerLeaf.Scanners.FramePrepare

-- @ref LLP 0002.003#118-s4-the-route — prepare the unchanged scratch-frame helper from source slot bounds and scalar arguments, preserving the repaired caller map.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

theorem frame_prepare_program (lookup : q.function "frame" = .ok LaserFragment.fn_946) :
    prepareCall q c [] "frame" args = prepareCall lexerS3 c [] "frame" args := by
  simp only [prepareCall,lookup,show lexerS3.function "frame" = .ok LaserFragment.fn_946 from rfl]

theorem frame_prepare_from_buffer
    (buffer : c.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩)
    (names : distinct (c.frame.buffers.map (·.name)) = true) (live : Scanners.Live c)
    (arg1 arg2 : Name) (ba1 ba2 : Binding)
    (harg1 : c.frame.binding arg1 = .ok ba1) (hread1 : c.frame.read c.state arg1 = .ok (u64 index))
    (harg2 : c.frame.binding arg2 = .ok ba2) (hread2 : c.frame.read c.state arg2 = .ok (.bits .w32 depth)) :
    prepareCall lexerS3 c [] "frame" [.buffer "toks",.value (.local arg1),.value (.local arg2)] =
      .ok {frameCallee a c index depth with todo := [.stmt LaserFragment.fn_946.body]} := by
  have noName : c.frame.function ≠ "frame" := by intro he; have := live.rank; rw [he] at this; contradiction
  have noCallers : c.callers.any (·.frame.function == "frame") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have hn : caller.frame.function ≠ "frame" := by
      intro he; have := live.ranks caller hc; rw [he] at this; contradiction
    simp [hn]
  have noRec : (c.frame.function == "frame" || c.callers.any (·.frame.function == "frame")) = false := by simp [noName,noCallers]
  have collisionProp : ¬ ∃ b ∈ c.frame.buffers, (b.role == .constant) = true ∧ b.name = "toks" := by
    rintro ⟨b,hb,hr,hn⟩
    have same := buffer_name_injective (distinct_nodup names) hb (Hoare.buffer_member buffer) hn
    rw [same] at hr
    contradiction
  have hc1 : ba1.cell < c.state.nextCell := live.bounds ba1 (binding_member harg1)
  have hc2 : ba2.cell < c.state.nextCell := live.bounds ba2 (binding_member harg2)
  have hr1 : c.state.cells ba1.cell = some (u64 index) := by
    cases he : c.state.cells ba1.cell <;> simp_all [Frame.read,harg1,Option.toExcept,Bind.bind,Except.bind]
  have hr2 : c.state.cells ba2.cell = some (.bits .w32 depth) := by
    cases he : c.state.cells ba2.cell <;> simp_all [Frame.read,harg2,Option.toExcept,Bind.bind,Except.bind]
  have hf1 : c.frame.bindings.find? (·.decl.name == arg1) = some ba1 := by
    cases he : c.frame.bindings.find? (·.decl.name == arg1) <;> simp_all [Frame.binding,Option.toExcept]
  have hf2 : c.frame.bindings.find? (·.decl.name == arg2) = some ba2 := by
    cases he : c.frame.bindings.find? (·.decl.name == arg2) <;> simp_all [Frame.binding,Option.toExcept]
  simp only [prepareCall,noRec,Bool.false_eq_true,↓reduceIte,
    show lexerS3.function "frame" = .ok LaserFragment.fn_946 from rfl,
    show LaserFragment.fn_946.results = [] from rfl,
    Bind.bind,Except.bind,List.length_nil,bne_self_eq_false,show distinct [] = true from rfl,
    Bool.not_true,Bool.or_false,List.mapM_nil,List.zip_nil_left,List.all_nil,frame_allocate]
  simp (disch := omega) [show LaserFragment.fn_946.params = [.buffer ⟨"toks","Token",true⟩,.value "at@1288",.value "depth@1298"] from rfl,
    prepareArgs,prepareArg,Showcase.FragmentV1.reads,harg1,harg2,buffer,Frame.write,Frame.binding,Frame.read,State.setCell,
    hf1,hf2,frameFrame,frameCallee,tokenBuffer,Showcase.FragmentV1.eval,hr1,hr2,collisionProp,
    show ba2.cell ≠ c.state.nextCell from by omega,
    show (Width.w64 == Width.w64) = true from rfl,
    show (Width.w32 == Width.w32) = true from rfl,
    overlap,show (Root.scalar ba1.root == Root.region "toks") = false from rfl,
    show (Root.scalar ba2.root == Root.region "toks") = false from rfl,Option.toExcept,Bind.bind,Except.bind,
    Pure.pure,Except.pure,List.find?,Ty.accepts,u64]
  all_goals
    intro b hb hr hn
    exact collisionProp ⟨b,hb,hr,hn.symm⟩


theorem frame_prepared_pair_of_sync {writes : EntryInput → Config → Addr → Prop}
    (interface : SameInterface q) (lookup : q.function "frame" = .ok LaserFragment.fn_946)
    (i : Invocation q caller caller P) (paired : Sync writes mutable i c d)
    (tokens : Tokens i.af c) (tokensFormal : Param.buffer ⟨"toks","Token",true⟩ ∈ caller.params)
    (rank : 0 < callRank caller.name) (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (arg0 arg1 : Name) (index : Nat) (depth : BitVec 32) (bound : index < i.af.tokenCapacity)
    (read0 : c.frame.read c.state arg0 = .ok (u64 index))
    (read1 : c.frame.read c.state arg1 = .ok (.bits .w32 depth))
    (pending : c.todo = .stmt (.call [] "frame" [.buffer "toks",.value (.local arg0),.value (.local arg1)] site) :: restF) :
    ∃ setup : PreparedPair q LaserFragment.fn_946 LaserFragment.fn_946 LiteWire.FramePre c d,
      setup.entry.af = i.af ∧ setup.entry.av = i.av ∧ CallerCellsAligned setup ∧
      ∃ tail, setup.frozen.rest = tail ++ i.frozen.todo ∧ setup.variant.rest = tail ++ i.variant.todo ∧
        LiteWire.frameWrites setup.entry.af setup.entry.frozen = TokenRange i.af index 1 := by
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  obtain ⟨tail,restEq,pendingV⟩ := sync_call_tasks i paired pending
  obtain ⟨ba,binding0⟩ := read_binding read0
  obtain ⟨bb,binding1⟩ := read_binding read1
  obtain ⟨baV,binding0V⟩ := sync_binding_exists i paired binding0
  obtain ⟨bbV,binding1V⟩ := sync_binding_exists i paired binding1
  have liveSource : Scanners.Live c := ⟨fun b member => (liveF.bounds b member).1,liveF.fresh,
    by rw [liveF.function]; exact rank,
    fun saved member => Nat.lt_trans rank (liveF.callers saved member)⟩
  have liveTarget : Scanners.Live d := ⟨fun b member => (liveV.bounds b member).1,liveV.fresh,
    by rw [liveV.function]; exact rank,
    fun saved member => Nat.lt_trans rank (liveV.callers saved member)⟩
  have tokensV : d.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,i.av.tokens,i.av.tokenCapacity,"Token",true⟩ := by
    have same : c.frame.buffer "toks" = d.frame.buffer "toks" := by
      rw [paired.frozenEffect.1,paired.variantEffect.1]
      exact i.entries.buffers _ tokensFormal
    rw [←same,tokens.2,i.same.2.1,i.same.2.2.2.2.2.1]
  have namesV : distinct (d.frame.buffers.map (·.name)) = true := by
    rw [paired.variantEffect.1]; exact i.entries.variantBufferDistinct
  let parentF := {c with todo := restF}
  let parentV := {d with todo := tail ++ i.variant.todo}
  let baseF := frameCallee i.af parentF index depth
  let baseV := frameCallee i.av parentV index depth
  let frozen : CallSetup lexerS3 LaserFragment.fn_946 c baseF :=
    ⟨[],"frame",[.buffer "toks",.value (.local arg0),.value (.local arg1)],site,restF,pending,rfl,
      frame_prepare (c := parentF) tokens liveSource arg0 arg1 ba bb binding0 read0 binding1 read1⟩
  let variant : CallSetup q LaserFragment.fn_946 d baseV := by
    refine ⟨[],"frame",[.buffer "toks",.value (.local arg0),.value (.local arg1)],site,tail ++ i.variant.todo,pendingV,rfl,?_⟩
    rw [frame_prepare_program lookup]
    exact frame_prepare_from_buffer (c := parentV) tokensV namesV liveTarget arg0 arg1 baV bbV binding0V
      ((paired.reads arg0).symm.trans read0) binding1V ((paired.reads arg1).symm.trans read1)
  have readyF : FrameReady LaserFragment.fn_946 baseF := frame_ready liveSource
  have readyV : FrameReady LaserFragment.fn_946 baseV := frame_ready liveTarget
  have inputsF := frame_inputs i.af parentF index depth
  have inputsV := frame_inputs i.av parentV index depth
  have prefixZero : TokenPrefix i.af baseF 0 := by
    refine ⟨by omega,?_,?_⟩
    · intro j impossible; omega
    · intro j impossible; omega
  have pre : LiteWire.FramePre i.af baseF :=
    ⟨0,0,i.af.tokenCapacity,index,depth,⟨rfl,readyF⟩,frame_tokens tokens,
      ⟨by omega,by omega,tokens.1.1.2.2.1⟩,by omega,by simpa using bound,prefixZero,inputsF⟩
  have formals : ∀ name ∈ LaserFragment.fn_946.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name := by
    intro name member
    have named : name = "at@1288" ∨ name = "depth@1298" := by
      simpa [LaserFragment.fn_946,paramNames] using member
    rcases named with rfl | rfl
    · exact (inputsF ("at@1288",u64 index) (by simp)).trans (inputsV ("at@1288",u64 index) (by simp)).symm
    · exact (inputsF ("depth@1298",.bits .w32 depth) (by simp)).trans (inputsV ("depth@1298",.bits .w32 depth) (by simp)).symm
  have buffers : ∀ spec, Param.buffer spec ∈ LaserFragment.fn_946.params →
      baseF.frame.buffer spec.name = baseV.frame.buffer spec.name := by
    intro spec member
    have named : spec = ⟨"toks","Token",true⟩ := by simpa [LaserFragment.fn_946] using member
    subst spec
    change Except.ok (Buffer.mk "toks" "toks" .tokens i.af.tokens i.af.tokenCapacity "Token" true) =
      Except.ok (Buffer.mk "toks" "toks" .tokens i.av.tokens i.av.tokenCapacity "Token" true)
    rw [i.same.2.1,i.same.2.2.2.2.2.1]
  let map := suspended_cell_map_of_sync i paired
  let entries := scalar_entry_of_sync interface i paired frozen variant (by rfl) lookup (by rfl)
    readyF readyV rfl formals buffers map
  let setup := preparedPair_of_entries interface i paired frozen variant pre entries footprint
  refine ⟨setup,rfl,rfl,?_,tail,restEq,rfl,?_⟩
  · intro name b e source target
    exact map.named name b e source target
  · have indexValue : localNat baseF "at@1288" = index := by
      have read : baseF.frame.read baseF.state "at@1288" = .ok (u64 index) := inputsF ("at@1288",u64 index) (by simp)
      simp only [localNat,read,u64]
      exact Nat.mod_eq_of_lt (by have := tokens.1.1.2.2.1; omega)
    change TokenRange i.af (localNat baseF "at@1288") 1 = _
    rw [indexValue]

#print axioms frame_prepared_pair_of_sync
end S4Shape.Callee
