import S4Shape.V2.Prep.EmitPolicy

-- @ref LLP 0002.003#118-s4-the-route — construct the compact borrowed emit EntryPair and retain the exact frozen EmitPre.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

theorem emit_prepared_pair_of_sync {writes : EntryInput → Config → Addr → Prop}
    (parent : EmitParent) (interface : SameInterface q) (lookup : q.function "emit" = .ok V2.shapeEmit)
    (i : Invocation q parent.fn parent.fn P) (paired : Sync writes mutable i c d)
    (footprint : WritableFootprint q i.av (writes i.af i.frozen))
    (s : LexState) (kind begin finish col available : Nat)
    (tokens : Tokens i.af c) (bounded : s.Bounded i.af) (prefix_ : TokenPrefix i.af c s.ntok)
    (credit : Credit i.af s.ntok available) (kindBound : kind ≤ 41) (ordered : begin ≤ finish)
    (finishBound : finish ≤ i.af.n) (colLower : 1 ≤ col) (colUpper : col+(finish-begin) ≤ i.af.n+1)
    (space : s.nref = 0 → 1 ≤ available) (stateInputs : Inputs c (s.values parent.stem))
    (arg0 arg1 arg2 arg3 : Name)
    (read0 : c.frame.read c.state arg0 = .ok (u32 kind))
    (read1 : c.frame.read c.state arg1 = .ok (u64 begin))
    (read2 : c.frame.read c.state arg2 = .ok (u64 finish))
    (read3 : c.frame.read c.state arg3 = .ok (u64 col))
    (pending : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local arg0),.value (.local arg1),
      .value (.local arg2),.value (.local arg3),.inout (LexState.names parent.stem)] site) :: restF) :
    ∃ setup : PreparedPair q LaserFragment.fn_933 V2.shapeEmit EmitPre c d,
      setup.entry.af = i.af ∧ setup.entry.av = i.av ∧ CallerCellsAligned setup ∧
      ∃ tail, setup.frozen.rest = tail ++ i.frozen.todo ∧ setup.variant.rest = tail ++ i.variant.todo ∧
        StateForwarding parent.stem "s@989" c setup.entry.frozen ∧
        StateForwarding parent.stem "s@989" d setup.entry.variant ∧
        emitWrites setup.entry.af setup.entry.frozen = TokenRange i.af s.ntok (if s.nref = 0 then 1 else 0) := by
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  obtain ⟨tail,restEq,pendingV⟩ := sync_call_tasks i paired pending
  obtain ⟨slotsF,bundleF⟩ := parent.bundle liveF
  obtain ⟨slotsV,bundleV⟩ := parent.bundle liveV
  have stateInputsV := inputs_of_readEqual paired.reads stateInputs
  have tokenBufferV : d.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,i.av.tokens,i.av.tokenCapacity,"Token",true⟩ := by
    have same : c.frame.buffer "toks" = d.frame.buffer "toks" := by
      rw [paired.frozenEffect.1,paired.variantEffect.1]
      exact i.entries.buffers _ parent.tokens
    rw [← same,tokens.2,i.same.2.1,i.same.2.2.2.2.2.1]
  have namesV : distinct (d.frame.buffers.map (·.name)) = true := by
    rw [paired.variantEffect.1]; exact i.entries.variantBufferDistinct
  have rankF : 0 < callRank c.frame.function := by rw [liveF.function]; exact parent.rank
  have rankV : 0 < callRank d.frame.function := by rw [liveV.function]; exact parent.rank
  have ranksF : ∀ saved ∈ c.callers, 0 < callRank saved.frame.function := fun saved member => Nat.lt_trans parent.rank (liveF.callers saved member)
  have ranksV : ∀ saved ∈ d.callers, 0 < callRank saved.frame.function := fun saved member => Nat.lt_trans parent.rank (liveV.callers saved member)
  let parentF := {c with todo := restF}
  let parentV := {d with todo := tail ++ i.variant.todo}
  let baseF := {emitCallee i.af parentF slotsF kind begin finish col with todo := []}
  let baseV := flatEmitCallee i.av parentV slotsV kind begin finish col
  let frozen : CallSetup lexerS3 LaserFragment.fn_933 c baseF :=
    ⟨[],"emit",[.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),.value (.local arg3),
      .inout (LexState.names parent.stem)],site,restF,pending,rfl,
      parent.prepare i.af parentF slotsF arg0 arg1 arg2 arg3 kind begin finish col read0 read1 read2 read3 tokens bundleF
        (fun b member => (liveF.bounds b member).1) rankF ranksF⟩
  let variant : CallSetup q V2.shapeEmit d baseV :=
    ⟨[],"emit",[.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),.value (.local arg3),
      .inout (LexState.names parent.stem)],site,tail ++ i.variant.todo,pendingV,rfl,
      flatEmit_prepare q lookup i.av parentV slotsV parent.stem arg0 arg1 arg2 arg3 kind begin finish col
        ((paired.reads arg0).symm.trans read0) ((paired.reads arg1).symm.trans read1)
        ((paired.reads arg2).symm.trans read2) ((paired.reads arg3).symm.trans read3)
        tokenBufferV namesV bundleV (fun b member => (liveV.bounds b member).1) rankV ranksV⟩
  have readyF : FrameReady LaserFragment.fn_933 baseF :=
    parent.ready i.af parentF slotsF s kind begin finish col bundleF (bundleF.holds stateInputs) liveF.fresh rankF ranksF
  have oldReadyV := parent.ready i.av parentV slotsV s kind begin finish col bundleV (bundleV.holds stateInputsV) liveV.fresh rankV ranksV
  have readyV : FrameReady V2.shapeEmit baseV := flatEmit_ready parent.stem bundleV oldReadyV liveV.fresh
  have inputsF := parent.inputs (a := i.af) (kind := kind) (begin := begin) (finish := finish) (col := col) bundleF (bundleF.holds stateInputs)
  have oldInputsV := parent.inputs (a := i.av) (kind := kind) (begin := begin) (finish := finish) (col := col) bundleV (bundleV.holds stateInputsV)
  have present : ∀ pair ∈ ([("kind@937",u32 kind),("begin@948",u64 begin),("end@961",u64 finish),("col@972",u64 col)] ++ s.values "s@989"),
      pair.1 ∈ LaserFragment.fn_933.params.flatMap paramNames := by
    intro pair member
    simp only [List.mem_append,List.mem_cons,List.not_mem_nil,or_false,LexState.values] at member
    rcases member with (rfl | rfl | rfl | rfl) | (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl)
    all_goals simp [emit_params,paramNames,LexState.names]
  have inputsV := flatEmit_inputs oldInputsV present
  have pre : EmitPre i.af baseF := ⟨s,kind,begin,finish,col,available,⟨rfl,readyF⟩,emit_tokens tokens,bounded,prefix_,credit,
    kindBound,ordered,finishBound,colLower,colUpper,space,inputsF⟩
  have formals : ∀ name ∈ LaserFragment.fn_933.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name := by
    apply common_inputs_formals inputsF inputsV
    intro name member
    change name ∈ ["kind@937","begin@948","end@961","col@972","s@989.ntok","s@989.nref","s@989.depth",
      "s@989.line","s@989.base","s@989.seen","s@989.first","s@989.second"] at member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    · exact ⟨u32 kind,by simp [LexState.values]⟩
    · exact ⟨u64 begin,by simp [LexState.values]⟩
    · exact ⟨u64 finish,by simp [LexState.values]⟩
    · exact ⟨u64 col,by simp [LexState.values]⟩
    · exact ⟨u64 s.ntok,by simp [LexState.values]⟩
    · exact ⟨u64 s.nref,by simp [LexState.values]⟩
    · exact ⟨u64 s.depth,by simp [LexState.values]⟩
    · exact ⟨u32 s.line,by simp [LexState.values]⟩
    · exact ⟨u64 s.base,by simp [LexState.values]⟩
    · exact ⟨u64 s.seen,by simp [LexState.values]⟩
    · exact ⟨u32 s.first,by simp [LexState.values]⟩
    · exact ⟨u32 s.second,by simp [LexState.values]⟩
  have buffers : ∀ spec, Param.buffer spec ∈ LaserFragment.fn_933.params → baseF.frame.buffer spec.name = baseV.frame.buffer spec.name := by
    intro spec member
    have named : spec = ⟨"toks","Token",true⟩ := by simpa [emit_params] using member
    subst spec
    change Except.ok (Buffer.mk "toks" "toks" .tokens i.af.tokens i.af.tokenCapacity "Token" true) = Except.ok (Buffer.mk "toks" "toks" .tokens i.av.tokens i.av.tokenCapacity "Token" true)
    rw [i.same.2.1,i.same.2.2.2.2.2.1]
  let map := suspended_cell_map_of_sync i paired
  have inouts : ∀ ns, Param.inout ns ∈ LaserFragment.fn_933.params → ∀ name ∈ ns,
      ∃ b e, baseF.frame.binding name = .ok b ∧ baseV.frame.binding name = .ok e ∧ map.owns b.cell ∧ map.rename b.cell = e.cell := by
    intro ns formal name member
    have named : ns = LexState.names "s@989" := by simpa [emit_params] using formal
    subst ns
    simp only [LexState.names,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    · exact mapped_borrowed_field map
        (bundleF.lookup ⟨⟨parent.stem ++ ".ntok",.int .w64 .unsigned .size,parent.stem⟩,slotsF.ntok,slotsF.root⟩ (by simp [stateBindings]))
        (bundleV.lookup ⟨⟨parent.stem ++ ".ntok",.int .w64 .unsigned .size,parent.stem⟩,slotsV.ntok,slotsV.root⟩ (by simp [stateBindings]))
        (bf := ⟨⟨"s@989.ntok",.int .w64 .unsigned .size,"s@989"⟩,slotsF.ntok,slotsF.root⟩)
        (ev := ⟨⟨"s@989.ntok",.int .w64 .unsigned .size,"s@989"⟩,slotsV.ntok,slotsV.root⟩) rfl rfl rfl rfl
    · exact mapped_borrowed_field map
        (bundleF.lookup ⟨⟨parent.stem ++ ".nref",.int .w64 .unsigned .size,parent.stem⟩,slotsF.nref,slotsF.root⟩ (by simp [stateBindings]))
        (bundleV.lookup ⟨⟨parent.stem ++ ".nref",.int .w64 .unsigned .size,parent.stem⟩,slotsV.nref,slotsV.root⟩ (by simp [stateBindings]))
        (bf := ⟨⟨"s@989.nref",.int .w64 .unsigned .size,"s@989"⟩,slotsF.nref,slotsF.root⟩)
        (ev := ⟨⟨"s@989.nref",.int .w64 .unsigned .size,"s@989"⟩,slotsV.nref,slotsV.root⟩) rfl rfl rfl rfl
    · exact mapped_borrowed_field map
        (bundleF.lookup ⟨⟨parent.stem ++ ".depth",.int .w64 .unsigned .size,parent.stem⟩,slotsF.depth,slotsF.root⟩ (by simp [stateBindings]))
        (bundleV.lookup ⟨⟨parent.stem ++ ".depth",.int .w64 .unsigned .size,parent.stem⟩,slotsV.depth,slotsV.root⟩ (by simp [stateBindings]))
        (bf := ⟨⟨"s@989.depth",.int .w64 .unsigned .size,"s@989"⟩,slotsF.depth,slotsF.root⟩)
        (ev := ⟨⟨"s@989.depth",.int .w64 .unsigned .size,"s@989"⟩,slotsV.depth,slotsV.root⟩) rfl rfl rfl rfl
    · exact mapped_borrowed_field map
        (bundleF.lookup ⟨⟨parent.stem ++ ".line",.int .w32 .unsigned .machine,parent.stem⟩,slotsF.line,slotsF.root⟩ (by simp [stateBindings]))
        (bundleV.lookup ⟨⟨parent.stem ++ ".line",.int .w32 .unsigned .machine,parent.stem⟩,slotsV.line,slotsV.root⟩ (by simp [stateBindings]))
        (bf := ⟨⟨"s@989.line",.int .w32 .unsigned .machine,"s@989"⟩,slotsF.line,slotsF.root⟩)
        (ev := ⟨⟨"s@989.line",.int .w32 .unsigned .machine,"s@989"⟩,slotsV.line,slotsV.root⟩) rfl rfl rfl rfl
    · exact mapped_borrowed_field map
        (bundleF.lookup ⟨⟨parent.stem ++ ".base",.int .w64 .unsigned .size,parent.stem⟩,slotsF.base,slotsF.root⟩ (by simp [stateBindings]))
        (bundleV.lookup ⟨⟨parent.stem ++ ".base",.int .w64 .unsigned .size,parent.stem⟩,slotsV.base,slotsV.root⟩ (by simp [stateBindings]))
        (bf := ⟨⟨"s@989.base",.int .w64 .unsigned .size,"s@989"⟩,slotsF.base,slotsF.root⟩)
        (ev := ⟨⟨"s@989.base",.int .w64 .unsigned .size,"s@989"⟩,slotsV.base,slotsV.root⟩) rfl rfl rfl rfl
    · exact mapped_borrowed_field map
        (bundleF.lookup ⟨⟨parent.stem ++ ".seen",.int .w64 .unsigned .size,parent.stem⟩,slotsF.seen,slotsF.root⟩ (by simp [stateBindings]))
        (bundleV.lookup ⟨⟨parent.stem ++ ".seen",.int .w64 .unsigned .size,parent.stem⟩,slotsV.seen,slotsV.root⟩ (by simp [stateBindings]))
        (bf := ⟨⟨"s@989.seen",.int .w64 .unsigned .size,"s@989"⟩,slotsF.seen,slotsF.root⟩)
        (ev := ⟨⟨"s@989.seen",.int .w64 .unsigned .size,"s@989"⟩,slotsV.seen,slotsV.root⟩) rfl rfl rfl rfl
    · exact mapped_borrowed_field map
        (bundleF.lookup ⟨⟨parent.stem ++ ".first",.int .w32 .unsigned .machine,parent.stem⟩,slotsF.first,slotsF.root⟩ (by simp [stateBindings]))
        (bundleV.lookup ⟨⟨parent.stem ++ ".first",.int .w32 .unsigned .machine,parent.stem⟩,slotsV.first,slotsV.root⟩ (by simp [stateBindings]))
        (bf := ⟨⟨"s@989.first",.int .w32 .unsigned .machine,"s@989"⟩,slotsF.first,slotsF.root⟩)
        (ev := ⟨⟨"s@989.first",.int .w32 .unsigned .machine,"s@989"⟩,slotsV.first,slotsV.root⟩) rfl rfl rfl rfl
    · exact mapped_borrowed_field map
        (bundleF.lookup ⟨⟨parent.stem ++ ".second",.int .w32 .unsigned .machine,parent.stem⟩,slotsF.second,slotsF.root⟩ (by simp [stateBindings]))
        (bundleV.lookup ⟨⟨parent.stem ++ ".second",.int .w32 .unsigned .machine,parent.stem⟩,slotsV.second,slotsV.root⟩ (by simp [stateBindings]))
        (bf := ⟨⟨"s@989.second",.int .w32 .unsigned .machine,"s@989"⟩,slotsF.second,slotsF.root⟩)
        (ev := ⟨⟨"s@989.second",.int .w32 .unsigned .machine,"s@989"⟩,slotsV.second,slotsV.root⟩) rfl rfl rfl rfl
  have aliases : AliasEqual LaserFragment.fn_933 baseF baseV := by
    intro ns formal x hx y hy b e b' e' bx by_ vx vy
    have nx : x ∈ inoutNames LaserFragment.fn_933 := List.mem_flatMap.mpr ⟨.inout ns,formal,hx⟩
    have ny : y ∈ inoutNames LaserFragment.fn_933 := List.mem_flatMap.mpr ⟨.inout ns,formal,hy⟩
    change (flatEmitFrame i.av parentV slotsV).binding x = .ok b' at vx
    change (flatEmitFrame i.av parentV slotsV).binding y = .ok e' at vy
    rw [flatEmit_binding_formal x (inout_param x nx)] at vx
    rw [flatEmit_binding_formal y (inout_param y ny)] at vy
    exact alias_equal_same_ready readyF oldReadyV ns formal x hx y hy b e b' e' bx by_ vx vy
  let entries := prepared_entry_of_sync interface i paired frozen variant (by rfl) lookup readyF readyV V2.emit_params
    formals buffers map inouts aliases
  let setup := preparedPair_of_entries interface i paired frozen variant pre entries footprint
  refine ⟨setup,rfl,rfl,?_,tail,restEq,rfl,?_,?_,?_⟩
  · intro name b e source target
    exact map.named name b e source target
  · refine ⟨slotsF,bundleF,?_⟩
    intro b member
    simp only [stateBindings,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals rfl
  · refine ⟨slotsV,bundleV,?_⟩
    intro b member
    simp only [stateBindings,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    all_goals rfl

  · have tokenBound : i.af.tokenCapacity < 2^53 := tokens.1.1.2.2.1
    have ntok : localNat baseF "s@989.ntok" = s.ntok := by
      have read : baseF.frame.read baseF.state "s@989.ntok" = .ok (u64 s.ntok) := inputsF ("s@989.ntok",u64 s.ntok) (by simp [LexState.values])
      simp only [localNat,read,u64]
      exact Nat.mod_eq_of_lt (by have := bounded.1; omega)
    have nref : localNat baseF "s@989.nref" = s.nref := by
      have read : baseF.frame.read baseF.state "s@989.nref" = .ok (u64 s.nref) := inputsF ("s@989.nref",u64 s.nref) (by simp [LexState.values])
      simp only [localNat,read,u64]
      exact Nat.mod_eq_of_lt (by have := bounded.2.1; omega)
    change emitWrites i.af baseF = _
    simp only [emitWrites,ntok,nref]

#print axioms emit_prepared_pair_of_sync
end S4Shape.Callee
