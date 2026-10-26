import S4Shape.V2.Prep.ScanCall
import S4Shape.V2.Prep.ScanPolicy
import S4Shape.V2.Prep.Inputs
import S4Shape.V2.Prep.Footprints
import S4Shape.V2.Prep.AtEntry

/-!
[inferred] Construct the actual borrowed scan EntryPair from a root call cut.
Both scalar maps and root partitions are proved; no root equals a field cell.
The ScanReady and scalar facts are the original frozen site resources.
-- @ref LLP 0002.003#118-s4-the-route — discharge nested scan entry and caller-cell alignment after the shared repair.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false


theorem scan_prepared_pair_of_sync
    (interface : SameInterface q) (lookup : q.function "scan_line" = .ok LaserFragment.fn_934)
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre)
    (paired : Sync (fun a _ => rootWrites a) [] i c d)
    (s : LexState) (start finish available : Nat)
    (ready : ScanReady i.af c s start finish available)
    (stateInputs : Inputs c (s.values "s@5117"))
    (badRead : c.frame.read c.state "bad_col@6782" = .ok (u32 1))
    (endRead : c.frame.read c.state "$callArgument265" = .ok (u64 finish))
    (startRead : c.frame.read c.state "$callArgument266" = .ok (u64 start))
    (pending : c.todo = .stmt (scanStatement site) :: restF) :
    ∃ setup : PreparedPair q LaserFragment.fn_934 LaserFragment.fn_934 ScanPre c d,
      setup.entry.af = i.af ∧ setup.entry.av = i.av ∧ CallerCellsAligned setup ∧
      ∃ tail, setup.frozen.rest = tail ++ i.frozen.todo ∧ setup.variant.rest = tail ++ i.variant.todo ∧
        ForwardedReadonly LaserFragment.fn_935 LaserFragment.fn_934 [] scanMutable c setup.entry.frozen ∧
        ForwardedReadonly LaserFragment.fn_935 LaserFragment.fn_934 [] scanMutable d setup.entry.variant ∧
        scanWritesFor setup.entry.af setup.entry.frozen = TokenRange i.af s.ntok (finish-start) := by
  have footprint := root_variant_footprint interface i
  obtain ⟨liveF,liveV⟩ := sync_live_frames i paired
  obtain ⟨tail,restEq,pendingV⟩ := sync_call_tasks i paired pending
  obtain ⟨slotsF,bundleF⟩ := RootSplit.EofEmit.root_state_bundle liveF
  obtain ⟨slotsV,bundleV⟩ := RootSplit.EofEmit.root_state_bundle liveV
  obtain ⟨badF,badBindingF,badDeclF⟩ := Hoare.binding_of_decl liveF.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "bad_col@6782") =
      some ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩ from rfl)
  obtain ⟨badV,badBindingV,badDeclV⟩ := Hoare.binding_of_decl liveV.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "bad_col@6782") =
      some ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩ from rfl)
  have sourceV : d.frame.buffer "b" = .ok ⟨"b","b",.source,i.av.source,i.av.n+64,"u8",false⟩ := by
    have same : c.frame.buffer "b" = d.frame.buffer "b" := by
      rw [paired.frozenEffect.1,paired.variantEffect.1]
      exact i.entries.buffers ⟨"b","u8",false⟩ (by decide)
    rw [← same,ready.1.2,i.same.1,i.same.2.2.2.2.1]
  have tokensV : d.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,i.av.tokens,i.av.tokenCapacity,"Token",true⟩ := by
    have same : c.frame.buffer "toks" = d.frame.buffer "toks" := by
      rw [paired.frozenEffect.1,paired.variantEffect.1]
      exact i.entries.buffers ⟨"toks","Token",true⟩ (by decide)
    rw [← same,ready.2.1.2,i.same.2.1,i.same.2.2.2.2.2.1]
  have namesV : distinct (d.frame.buffers.map (·.name)) = true := by
    rw [paired.variantEffect.1]; exact i.entries.variantBufferDistinct
  have stateInputsV := inputs_of_readEqual paired.reads stateInputs
  have badReadV := (paired.reads "bad_col@6782").symm.trans badRead
  let parentF := {c with todo := restF}
  let parentV := {d with todo := tail ++ i.variant.todo}
  have liveParentF : LiveFrame LaserFragment.fn_935 parentF := liveF.after rfl rfl (Nat.le_refl _) liveF.fresh
  have liveParentV : LiveFrame LaserFragment.fn_935 parentV := liveV.after rfl rfl (Nat.le_refl _) liveV.fresh
  let baseF := {scanCallee i.af parentF slotsF badF start finish with todo := []}
  let baseV := {scanCallee i.av parentV slotsV badV start finish with todo := []}
  let frozen : CallSetup lexerS3 LaserFragment.fn_934 c baseF :=
    ⟨["$callResult267"],"scan_line",[.buffer "b",.value (.local "$callArgument265"),
      .value (.local "$callArgument266"),.inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]],
      site,restF,pending,rfl,
      scan_call_prepared i.af parentF slotsF badF start finish liveParentF (root_callers_empty liveParentF)
        ready.1 ready.2.1 bundleF badBindingF badDeclF endRead startRead⟩
  let variant : CallSetup q LaserFragment.fn_934 d baseV :=
    ⟨["$callResult267"],"scan_line",[.buffer "b",.value (.local "$callArgument265"),
      .value (.local "$callArgument266"),.inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]],
      site,tail ++ i.variant.todo,pendingV,rfl,
      scan_prepare_from_buffers q lookup i.av parentV slotsV badV start finish liveParentV (root_callers_empty liveParentV)
        sourceV tokensV namesV bundleV badBindingV badDeclV
        ((paired.reads "$callArgument265").symm.trans endRead) ((paired.reads "$callArgument266").symm.trans startRead)⟩
  have entryReadyF : FrameReady LaserFragment.fn_934 baseF :=
    scan_frame_ready i.af parentF slotsF badF s start finish liveParentF (root_callers_empty liveParentF)
      bundleF (bundleF.holds stateInputs) badBindingF badDeclF badRead
  have entryReadyV : FrameReady LaserFragment.fn_934 baseV :=
    scan_frame_ready i.av parentV slotsV badV s start finish liveParentV (root_callers_empty liveParentV)
      bundleV (bundleV.holds stateInputsV) badBindingV badDeclV badReadV
  have inputsF := scan_entry_inputs i.af parentF slotsF badF s start finish bundleF (bundleF.holds stateInputs)
    entryReadyF badBindingF (liveF.bounds badF (Hoare.binding_member badBindingF)).1 badRead
  have inputsV := scan_entry_inputs i.av parentV slotsV badV s start finish bundleV (bundleV.holds stateInputsV)
    entryReadyV badBindingV (liveV.bounds badV (Hoare.binding_member badBindingV)).1 badReadV
  have pre : ScanPre i.af baseF := ⟨s,start,finish,available,⟨rfl,entryReadyF⟩,scan_ready_entry ready,inputsF⟩
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name := by
    apply common_inputs_formals inputsF inputsV
    intro name member
    simp only [scan_params,paramNames,LexState.names,List.flatMap_cons,List.flatMap_nil,List.cons_append,
      List.nil_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    · exact ⟨u64 finish,by simp [LexState.values]⟩
    · exact ⟨u64 start,by simp [LexState.values]⟩
    · exact ⟨u64 s.ntok,by simp [LexState.values]⟩
    · exact ⟨u64 s.nref,by simp [LexState.values]⟩
    · exact ⟨u64 s.depth,by simp [LexState.values]⟩
    · exact ⟨u32 s.line,by simp [LexState.values]⟩
    · exact ⟨u64 s.base,by simp [LexState.values]⟩
    · exact ⟨u64 s.seen,by simp [LexState.values]⟩
    · exact ⟨u32 s.first,by simp [LexState.values]⟩
    · exact ⟨u32 s.second,by simp [LexState.values]⟩
    · exact ⟨u32 1,by simp [LexState.values]⟩
  have buffers : ∀ spec, Param.buffer spec ∈ LaserFragment.fn_934.params →
      baseF.frame.buffer spec.name = baseV.frame.buffer spec.name := by
    intro spec member
    have named : spec = ⟨"b","u8",false⟩ ∨ spec = ⟨"toks","Token",true⟩ := by
      simpa [scan_params] using member
    rcases named with rfl | rfl
    · change Except.ok (Buffer.mk "b" "b" .source i.af.source (i.af.n+64) "u8" false) =
        Except.ok (Buffer.mk "b" "b" .source i.av.source (i.av.n+64) "u8" false)
      rw [i.same.1,i.same.2.2.2.2.1]
    · change Except.ok (Buffer.mk "toks" "toks" .tokens i.af.tokens i.af.tokenCapacity "Token" true) =
        Except.ok (Buffer.mk "toks" "toks" .tokens i.av.tokens i.av.tokenCapacity "Token" true)
      rw [i.same.2.1,i.same.2.2.2.2.2.1]
  let map := suspended_cell_map_of_sync i paired
  have inouts : ∀ ns, Param.inout ns ∈ LaserFragment.fn_934.params → ∀ name ∈ ns,
      ∃ b e, baseF.frame.binding name = .ok b ∧ baseV.frame.binding name = .ok e ∧
        map.owns b.cell ∧ map.rename b.cell = e.cell := by
    intro ns formal name member
    have named : ns = LexState.names "s@1319" ∨ ns = ["bad_col@1360"] := by simpa [scan_params] using formal
    rcases named with rfl | rfl
    · simp only [LexState.names,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
      · exact mapped_borrowed_field map
          (bundleF.lookup ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slotsF.ntok,slotsF.root⟩ (by simp [stateBindings]))
          (bundleV.lookup ⟨⟨"s@5117.ntok",.int .w64 .unsigned .size,"s@5117"⟩,slotsV.ntok,slotsV.root⟩ (by simp [stateBindings]))
          (bf := ⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,slotsF.ntok,slotsF.root⟩)
          (ev := ⟨⟨"s@1319.ntok",.int .w64 .unsigned .size,"s@1319"⟩,slotsV.ntok,slotsV.root⟩) rfl rfl rfl rfl
      · exact mapped_borrowed_field map
          (bundleF.lookup ⟨⟨"s@5117.nref",.int .w64 .unsigned .size,"s@5117"⟩,slotsF.nref,slotsF.root⟩ (by simp [stateBindings]))
          (bundleV.lookup ⟨⟨"s@5117.nref",.int .w64 .unsigned .size,"s@5117"⟩,slotsV.nref,slotsV.root⟩ (by simp [stateBindings]))
          (bf := ⟨⟨"s@1319.nref",.int .w64 .unsigned .size,"s@1319"⟩,slotsF.nref,slotsF.root⟩)
          (ev := ⟨⟨"s@1319.nref",.int .w64 .unsigned .size,"s@1319"⟩,slotsV.nref,slotsV.root⟩) rfl rfl rfl rfl
      · exact mapped_borrowed_field map
          (bundleF.lookup ⟨⟨"s@5117.depth",.int .w64 .unsigned .size,"s@5117"⟩,slotsF.depth,slotsF.root⟩ (by simp [stateBindings]))
          (bundleV.lookup ⟨⟨"s@5117.depth",.int .w64 .unsigned .size,"s@5117"⟩,slotsV.depth,slotsV.root⟩ (by simp [stateBindings]))
          (bf := ⟨⟨"s@1319.depth",.int .w64 .unsigned .size,"s@1319"⟩,slotsF.depth,slotsF.root⟩)
          (ev := ⟨⟨"s@1319.depth",.int .w64 .unsigned .size,"s@1319"⟩,slotsV.depth,slotsV.root⟩) rfl rfl rfl rfl
      · exact mapped_borrowed_field map
          (bundleF.lookup ⟨⟨"s@5117.line",.int .w32 .unsigned .machine,"s@5117"⟩,slotsF.line,slotsF.root⟩ (by simp [stateBindings]))
          (bundleV.lookup ⟨⟨"s@5117.line",.int .w32 .unsigned .machine,"s@5117"⟩,slotsV.line,slotsV.root⟩ (by simp [stateBindings]))
          (bf := ⟨⟨"s@1319.line",.int .w32 .unsigned .machine,"s@1319"⟩,slotsF.line,slotsF.root⟩)
          (ev := ⟨⟨"s@1319.line",.int .w32 .unsigned .machine,"s@1319"⟩,slotsV.line,slotsV.root⟩) rfl rfl rfl rfl
      · exact mapped_borrowed_field map
          (bundleF.lookup ⟨⟨"s@5117.base",.int .w64 .unsigned .size,"s@5117"⟩,slotsF.base,slotsF.root⟩ (by simp [stateBindings]))
          (bundleV.lookup ⟨⟨"s@5117.base",.int .w64 .unsigned .size,"s@5117"⟩,slotsV.base,slotsV.root⟩ (by simp [stateBindings]))
          (bf := ⟨⟨"s@1319.base",.int .w64 .unsigned .size,"s@1319"⟩,slotsF.base,slotsF.root⟩)
          (ev := ⟨⟨"s@1319.base",.int .w64 .unsigned .size,"s@1319"⟩,slotsV.base,slotsV.root⟩) rfl rfl rfl rfl
      · exact mapped_borrowed_field map
          (bundleF.lookup ⟨⟨"s@5117.seen",.int .w64 .unsigned .size,"s@5117"⟩,slotsF.seen,slotsF.root⟩ (by simp [stateBindings]))
          (bundleV.lookup ⟨⟨"s@5117.seen",.int .w64 .unsigned .size,"s@5117"⟩,slotsV.seen,slotsV.root⟩ (by simp [stateBindings]))
          (bf := ⟨⟨"s@1319.seen",.int .w64 .unsigned .size,"s@1319"⟩,slotsF.seen,slotsF.root⟩)
          (ev := ⟨⟨"s@1319.seen",.int .w64 .unsigned .size,"s@1319"⟩,slotsV.seen,slotsV.root⟩) rfl rfl rfl rfl
      · exact mapped_borrowed_field map
          (bundleF.lookup ⟨⟨"s@5117.first",.int .w32 .unsigned .machine,"s@5117"⟩,slotsF.first,slotsF.root⟩ (by simp [stateBindings]))
          (bundleV.lookup ⟨⟨"s@5117.first",.int .w32 .unsigned .machine,"s@5117"⟩,slotsV.first,slotsV.root⟩ (by simp [stateBindings]))
          (bf := ⟨⟨"s@1319.first",.int .w32 .unsigned .machine,"s@1319"⟩,slotsF.first,slotsF.root⟩)
          (ev := ⟨⟨"s@1319.first",.int .w32 .unsigned .machine,"s@1319"⟩,slotsV.first,slotsV.root⟩) rfl rfl rfl rfl
      · exact mapped_borrowed_field map
          (bundleF.lookup ⟨⟨"s@5117.second",.int .w32 .unsigned .machine,"s@5117"⟩,slotsF.second,slotsF.root⟩ (by simp [stateBindings]))
          (bundleV.lookup ⟨⟨"s@5117.second",.int .w32 .unsigned .machine,"s@5117"⟩,slotsV.second,slotsV.root⟩ (by simp [stateBindings]))
          (bf := ⟨⟨"s@1319.second",.int .w32 .unsigned .machine,"s@1319"⟩,slotsF.second,slotsF.root⟩)
          (ev := ⟨⟨"s@1319.second",.int .w32 .unsigned .machine,"s@1319"⟩,slotsV.second,slotsV.root⟩) rfl rfl rfl rfl
    · have named := List.mem_singleton.mp member
      subst name
      exact mapped_borrowed_field map badBindingF badBindingV
        (bf := ⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,badF.cell,badF.root⟩)
        (ev := ⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,badV.cell,badV.root⟩) rfl rfl rfl rfl
  let entries := prepared_entry_of_sync interface i paired frozen variant (by rfl) lookup
    entryReadyF entryReadyV rfl formals buffers map inouts (alias_equal_same_ready entryReadyF entryReadyV)
  let setup := preparedPair_of_entries interface i paired frozen variant pre entries footprint
  refine ⟨setup,rfl,rfl,?_,tail,restEq,rfl,?_,?_,?_⟩
  · intro name b e source target
    change map.rename b.cell = e.cell
    exact map.named name b e source target
  · apply scan_forwarded_readonly
    · refine ⟨slotsF,bundleF,?_⟩
      intro b member
      simp only [stateBindings,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
      all_goals rfl
    · exact ⟨badF,⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,badF.cell,badF.root⟩,badBindingF,rfl,rfl⟩
  · apply scan_forwarded_readonly
    · refine ⟨slotsV,bundleV,?_⟩
      intro b member
      simp only [stateBindings,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
      all_goals rfl
    · exact ⟨badV,⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,badV.cell,badV.root⟩,badBindingV,rfl,rfl⟩

  · exact V2.ScanMemory.scan_writes_eq (scan_ready_entry ready) inputsF

#print axioms scan_prepared_pair_of_sync
end S4Shape.Callee
