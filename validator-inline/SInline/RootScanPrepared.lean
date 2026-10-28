import SInline.Boundary
import SInline.BorrowedRuns
import SInline.ScanCallPrepare
import SInline.ScanCallInputs
import SInline.RootStateBundle
import SInline.RootPairRead
import SInline.RootScanCalls
import S4Shape.V2.RootJoint.CallsBorrowedRoots
import S4Shape.V2.RootJoint.CallsEmitFamilies
import S4Shape.V2.Prep.ScanPolicy

-- @ref LLP 0002.003#118-s4-the-route — admit the literal root scan through an isolated nine-inout EntryPair, with both actual preparations proved.
namespace SInline.RootScan
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.IndentScan
open S4Shape.Callee
open S4Shape.V2.RootJoint.CallsReadTransport
open SInline.BorrowedEntries
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def ScanAt (s : LexState) (start finish available : Nat) (a : EntryInput) (c : Config) : Prop :=
  Entry LaserFragment.fn_934 c c ∧ ScanReady a c s start finish available ∧
    Inputs c (s.values "s@1319" ++ [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)])

theorem scan_at_refines {s : LexState} {start finish available : Nat} (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan) :
    S4Shape.Callee.FunctionRefines inlineProgram LaserFragment.fn_934 inlineScan
      (ScanAt s start finish available) scanWritesFor scanMutable := by
  intro af av c d pre entries same contract pools
  exact scan af av c d ⟨s,start,finish,available,pre⟩ entries same contract pools

structure Setup (a : EntryInput) (c d : Config) (s : LexState) (start finish available : Nat) where
  core : BorrowedSetup inlineProgram LaserFragment.fn_934 inlineScan (ScanAt s start finish available) a c d
  sourceDestinations : core.frozen.destinations = ["$callResult267"]
  targetDestinations : core.variant.destinations = ["$callResult267"]
  sourceArguments : core.frozen.arguments = [.buffer "b",.value (.local "$callArgument265"),.value (.local "$callArgument266"),
    .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]]
  targetArguments : core.variant.arguments = [.buffer "b",.value (.local "end@5725"),.value (.local "pos@5780"),
    .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]]
  sourceSite : core.frozen.site = scanSite
  targetSite : core.variant.site = scanSite
  sourceState : StateForwarding "s@5117" "s@1319" c core.source
  targetState : StateForwarding "s@5117" "s@1319" d core.target
  sourceBad : ∃ b e, c.frame.binding "bad_col@6782" = .ok b ∧ core.source.frame.binding "bad_col@1360" = .ok e ∧ e.cell = b.cell
  targetBad : ∃ b e, d.frame.binding "bad_col@6782" = .ok b ∧ core.target.frame.binding "bad_col@1360" = .ok e ∧ e.cell = b.cell

 theorem scan_setup (a : EntryInput) (c d : Config) (l : Line) (s : LexState) (count savedDepth : Nat)
    (boundary : ScanBoundary a c l s count savedDepth) (pair : Stages.StatePair a (.recovery l.header.s.base) c (Projection.config S4Shape.V2.shapeRoot.locals.length d))
    (liveV : LiveFrame inlineRoot d)
    (todoF : c.todo = .stmt (scanStatement scanSite) :: restF) (todoV : d.todo = .stmt callV :: restV) :
    Nonempty (Setup a c d s l.pos l.finish (l.finish-l.pos)) := by
  have current := boundary.current
  have liveF := current.2.1
  have source := RootSplit.IndentScan.root_source current.1
  have tokens := RootSplit.IndentScan.root_tokens current.1
  have ready := scan_ready a c l s l.header.count count boundary.facts current boundary.base
    (by have := boundary.depth; have := boundary.depthBound; omega) boundary.line boundary.nref
    boundary.seen boundary.first boundary.second boundary.balance
  have stateF : Inputs c (s.values "s@5117") := current.2.2.2.2.1.append.1
  have stateV : Inputs d (s.values "s@5117") := RootRead.inputs (CallsEmitFamilies.state_inputs current pair (by
    intro name member
    simp only [Stages.readNames,List.mem_append]
    exact Or.inl (Or.inl member)))
  obtain ⟨slotsF,bundleF⟩ := RootSplit.EofEmit.root_state_bundle liveF
  obtain ⟨slotsV,bundleV⟩ := RootStateBundle.root_state_bundle liveV
  obtain ⟨badF,badBindingF,badDeclF⟩ := Hoare.binding_of_decl liveF.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "bad_col@6782") =
      some ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩ from rfl)
  obtain ⟨badV,badBindingV,badDeclV⟩ := Hoare.binding_of_decl liveV.shape
    (show inlineRoot.locals.find? (·.name == "bad_col@6782") =
      some ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩ from rfl)
  have badReadF := boundary.arguments ("bad_col@6782",u32 1) (by simp)
  have badReadV := (RootPairRead.named pair liveV "bad_col@6782" (by simp [Stages.readNames])).symm.trans badReadF
  have endF := boundary.arguments ("$callArgument265",u64 l.finish) (by simp)
  have startF := boundary.arguments ("$callArgument266",u64 l.pos) (by simp)
  have endV := (RootPairRead.named pair liveV "end@5725" (by simp [Stages.readNames,Stages.lineNames])).symm.trans
    (boundary.facts.2.2.2.2.2.2.2.2.2 ("end@5725",u64 l.finish) (by simp))
  have startV := (RootPairRead.named pair liveV "pos@5780" (by simp [Stages.readNames,Stages.lineNames])).symm.trans
    (boundary.facts.2.2.2.2.2.2.2.2.2 ("pos@5780",u64 l.pos) (by simp))
  let parentF := {c with todo := restF}
  let parentV := {d with todo := restV}
  let baseF := {scanCallee a parentF slotsF badF l.pos l.finish with todo := []}
  let baseV := {ScanCallFrame.scanCallee a parentV slotsV badV l.pos l.finish with todo := []}
  let frozen : CallSetup lexerS3 LaserFragment.fn_934 c baseF :=
    ⟨["$callResult267"],"scan_line",[.buffer "b",.value (.local "$callArgument265"),.value (.local "$callArgument266"),
      .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]],scanSite,restF,todoF,rfl,
      scan_call_prepared a parentF slotsF badF l.pos l.finish (Split.live_todo liveF _) current.2.2.1
        source tokens bundleF badBindingF badDeclF endF startF⟩
  let variant : CallSetup inlineProgram inlineScan d baseV :=
    ⟨["$callResult267"],"scan_line",[.buffer "b",.value (.local "end@5725"),.value (.local "pos@5780"),
      .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]],scanSite,restV,todoV,rfl,
      ScanCallFrame.scan_prepare_from_buffers inlineProgram (by rfl) a parentV slotsV badV l.pos l.finish
        (liveV.after rfl rfl (Nat.le_refl _) liveV.fresh) pair.callers
        ((pair.buffers "b" (by simp)).symm.trans source.2) ((pair.buffers "toks" (by simp)).symm.trans tokens.2)
        pair.bufferDistinct bundleV badBindingV badDeclV endV startV⟩
  have readyF : FrameReady LaserFragment.fn_934 baseF := scan_frame_ready a parentF slotsF badF s l.pos l.finish
    (Split.live_todo liveF _) current.2.2.1 bundleF (bundleF.holds stateF) badBindingF badDeclF badReadF
  have readyV : FrameReady inlineScan baseV := ScanCallFrame.scan_frame_ready a parentV slotsV badV s l.pos l.finish
    (liveV.after rfl rfl (Nat.le_refl _) liveV.fresh) pair.callers bundleV (bundleV.holds stateV) badBindingV badDeclV badReadV
  have inputsF := scan_entry_inputs a parentF slotsF badF s l.pos l.finish bundleF (bundleF.holds stateF)
    readyF badBindingF (liveF.bounds badF (Hoare.binding_member badBindingF)).1 badReadF
  have inputsV := ScanCallFrame.scan_entry_inputs a parentV slotsV badV s l.pos l.finish bundleV (bundleV.holds stateV)
    readyV badBindingV (liveV.bounds badV (Hoare.binding_member badBindingV)).1 badReadV
  have pre : ScanAt s l.pos l.finish (l.finish-l.pos) a (withCallers [] baseF) :=
    ⟨⟨rfl,ready_callers readyF (by simp)⟩,scan_ready_entry ready,inputsF⟩
  have formals : ∀ name ∈ LaserFragment.fn_934.params.flatMap paramNames,
      baseF.frame.read baseF.state name = baseV.frame.read baseV.state name := by
    apply common_inputs_formals inputsF inputsV
    intro name member
    simp only [RootSplit.IndentScan.scan_params,paramNames,LexState.names,List.flatMap_cons,List.flatMap_nil,List.cons_append,
      List.nil_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
    · exact ⟨u64 l.finish,by simp [LexState.values]⟩
    · exact ⟨u64 l.pos,by simp [LexState.values]⟩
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
      simpa [RootSplit.IndentScan.scan_params] using member
    rcases named with rfl | rfl
    · change Except.ok (Buffer.mk "b" "b" .source a.source (a.n+64) "u8" false) =
        Except.ok (Buffer.mk "b" "b" .source a.source (a.n+64) "u8" false)
      rfl
    · change Except.ok (Buffer.mk "toks" "toks" .tokens a.tokens a.tokenCapacity "Token" true) =
        Except.ok (Buffer.mk "toks" "toks" .tokens a.tokens a.tokenCapacity "Token" true)
      rfl
  have roots := borrowed_roots_of_declarations readyF readyV (by decide +kernel)
  have poolsF := root_pools current.1
  have poolsV := RootScalarResources.paired_pools current.1 pair
  let entries := BorrowedEntries.borrowed_entries frozen variant readyF readyV rfl pair.bufferDistinct formals buffers
    (RootScalarResources.constants frozen variant poolsF poolsV) roots (RootScalarResources.public_equal frozen variant pair)
  have same := RootScalarResources.same frozen variant pair
  have calleePools := variant.pools poolsV
  let entry : Invocation inlineProgram LaserFragment.fn_934 inlineScan (ScanAt s l.pos l.finish (l.finish-l.pos)) :=
    ⟨a,a,withCallers [] baseF,withCallers [] baseV,pre,entries,same,?_,calleePools⟩
  · refine ⟨⟨⟨baseF,baseV,frozen,variant,readyF,readyV,entry,rfl,rfl,rfl,rfl⟩,rfl,rfl,rfl,rfl,rfl,rfl,?_,?_,?_,?_⟩⟩
    · exact ⟨slotsF,bundleF,(scan_bundle a parentF slotsF badF l.pos l.finish bundleF readyF).lookup⟩
    · exact ⟨slotsV,bundleV,(ScanCallFrame.scan_bundle a parentV slotsV badV l.pos l.finish bundleV readyV).lookup⟩
    · exact ⟨badF,⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,badF.cell,badF.root⟩,badBindingF,rfl,rfl⟩
    · exact ⟨badV,⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,badV.cell,badV.root⟩,badBindingV,rfl,rfl⟩
  · change InputContract inlineProgram a baseV.state.mem
    rw [variant.memory.1]
    exact (SInline.input_contract_eq a d.state.mem).mpr (contract_of_public source (show PublicEqual (Public a) c d from pair.memory))

#print axioms scan_setup
end SInline.RootScan
