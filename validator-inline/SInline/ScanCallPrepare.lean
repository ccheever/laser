import SInline.RootScalarResources
import SInline.ScanCallRoots
import S4Shape.V2.Prep.Borrows

-- @ref LLP 0002.003#118-s4-the-route — prepare V2's actual 129-local scan from its literal root arguments, preserving all nine borrowed cells.
namespace SInline.ScanCallFrame
open S4Shape S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem scan_allocation : allocatedBindings 0 inlineScan.locals = indexedBindings inlineScan.locals := by decide +kernel
 theorem scan_unique : distinct (inlineScan.locals.map (·.name)) = true := by decide +kernel
 theorem scan_locals_valid : inlineScan.locals.all (·.ty.valid) = true := by decide +kernel

private theorem buffer_pool_names {frame : Frame} {buffer : Buffer} (descriptor : frame.buffer buffer.name = .ok buffer)
    (names : distinct (frame.buffers.map (·.name)) = true) (nonconstant : buffer.role ≠ .constant) :
    ∀ b ∈ frame.buffers.filter (·.role == .constant), b.name ≠ buffer.name := by
  intro b member same
  have equal := Hoare.buffer_name_injective (Hoare.distinct_nodup names)
    (List.mem_filter.mp member).1 (Hoare.buffer_member descriptor) same
  subst b
  have constant : buffer.role = .constant := role_constant_of_beq (List.mem_filter.mp member).2
  exact nonconstant constant

theorem scan_prepare_from_buffers (p : Program)
    (lookup : p.function "scan_line" = .ok inlineScan) (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding)
    (start finish : Nat) (live : LiveFrame inlineRoot c) (callersEmpty : c.callers = [])
    (source : c.frame.buffer "b" = .ok ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩)
    (tokens : c.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩)
    (names : distinct (c.frame.buffers.map (·.name)) = true) (bundle : StateBundle c "s@5117" slots)
    (badBinding : c.frame.binding "bad_col@6782" = .ok bad)
    (badDecl : bad.decl = ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩)
    (endRead : c.frame.read c.state "end@5725" = .ok (u64 finish))
    (startRead : c.frame.read c.state "pos@5780" = .ok (u64 start)) :
    prepareCall p c ["$callResult267"] "scan_line"
      [.buffer "b",.value (.local "end@5725"),.value (.local "pos@5780"),
       .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]] =
      .ok (scanCallee a c slots bad start finish) := by
  have targetDecl : inlineRoot.locals.find? (·.name == "$callResult267") =
      some ⟨"$callResult267",.int .w32 .unsigned .machine,"$callResult267"⟩ := rfl
  obtain ⟨target,targetBinding,targetType⟩ := Hoare.binding_of_decl live.shape targetDecl
  have sourceBad := root_bad_root c bad live badBinding badDecl
  have rootNe := scan_roots_different c slots bad live bundle badBinding badDecl
  have allocation := allocate_frame_from_zero inlineScan c.state scan_unique scan_locals_valid
    (by rw [scan_results]; rfl) scan_allocation
  have self : (c.frame.function == "scan_line") = false := by rw [live.function]; rfl
  have ancestors : c.callers.any (·.frame.function == "scan_line") = false := by rw [callersEmpty]; rfl
  have getBinding (arg : Name) (value : Value) (read : c.frame.read c.state arg = .ok value) :
      ∃ b, c.frame.binding arg = .ok b := by
    unfold Frame.read at read
    cases hb : c.frame.binding arg with
    | error msg => simp [hb,Bind.bind,Except.bind] at read
    | ok b => exact ⟨b,rfl⟩
  obtain ⟨endBinding,endLookup⟩ := getBinding _ _ endRead
  obtain ⟨startBinding,startLookup⟩ := getBinding _ _ startRead
  have endAfter : c.frame.read {c.state with nextCell := c.state.nextCell+129} "end@5725" =
      .ok (u64 finish) := endRead
  have startAfter : c.frame.read
      (({c.state with nextCell := c.state.nextCell+129}).setCell c.state.nextCell (u64 finish))
      "pos@5780" = .ok (u64 start) := by
    exact (read_cell_above c.frame c.state.nextCell (fun b hb => (live.bounds b hb).1)
      _ _ _ _ (by omega)).trans startRead
  have initialEnd : ∀ buffers, (Frame.mk "scan_line"
      ((indexedBindings inlineScan.locals).map (shiftBinding c.state.nextCell)) buffers
      [.int .w32 .unsigned .machine]).binding "end@1289" =
      .ok ⟨⟨"end@1289",.int .w64 .unsigned .size,"end@1289"⟩,c.state.nextCell,c.state.nextCell⟩ := by intro buffers; rfl
  have initialStart : ∀ buffers, (Frame.mk "scan_line"
      ((indexedBindings inlineScan.locals).map (shiftBinding c.state.nextCell)) buffers
      [.int .w32 .unsigned .machine]).binding "start@1300" =
      .ok ⟨⟨"start@1300",.int .w64 .unsigned .size,"start@1300"⟩,c.state.nextCell+1,c.state.nextCell+1⟩ := by intro buffers; rfl
  have collision : ¬ ∃ x ∈ c.frame.buffers,
      instBEqBufferRole.beq x.role .constant = true ∧ ("b" = x.name ∨ "toks" = x.name) := by
    rintro ⟨x,hx,hr,hn⟩
    rcases hn with hn | hn
    · exact buffer_pool_names (buffer := ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩) source names (by intro impossible; cases impossible) x (List.mem_filter.mpr ⟨hx,hr⟩) hn.symm
    · exact buffer_pool_names (buffer := ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩) tokens names (by intro impossible; cases impossible) x (List.mem_filter.mpr ⟨hx,hr⟩) hn.symm
  have sourceRoot := bundle.1
  have targetRoot : rootBindings (Frame.mk "scan_line"
      ((indexedBindings inlineScan.locals).map (shiftBinding c.state.nextCell))
      [⟨"b","b",.source,a.source,a.n+64,"u8",false⟩] [.int .w32 .unsigned .machine])
      (LexState.names "s@1319") = .ok (stateBindings "s@1319" (scanInitialSlots c.state.nextCell)) :=
    scan_initial_root c.state.nextCell [⟨"b","b",.source,a.source,a.n+64,"u8",false⟩]
  have targetBad : rootBindings (Frame.mk "scan_line"
      (scanBindings c.state.nextCell slots (scanInitialBad c.state.nextCell))
      [⟨"b","b",.source,a.source,a.n+64,"u8",false⟩,
       ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩] [.int .w32 .unsigned .machine])
      ["bad_col@1360"] = .ok [scanInitialBad c.state.nextCell] :=
    scan_partial_bad_root c.state.nextCell slots
      [⟨"b","b",.source,a.source,a.n+64,"u8",false⟩,
       ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩] bundle.2.2.2.2
  simp only [LexState.names,String.reduceAppend] at sourceRoot targetRoot
  have stateLayout := scan_borrow_state_layout c.state.nextCell slots
  simp only [scanInitialSlots,stateBindings,scanPartialFrame,scanInitialBad,
    List.zip_cons_cons,List.zip_nil_right,List.map_map,Function.comp_def,shiftBinding,BEq.beq] at stateLayout
  have badLayout := scan_borrow_bad_layout c.state.nextCell slots bad
  simp only [scanPartialFrame,scanInitialBad,List.zip_cons_cons,List.zip_nil_right,
    List.find?_cons,List.find?_nil,BEq.beq] at badLayout
  simp only [scanInitialBad] at targetBad
  have accepts64 : ∀ n, (.int .w64 .unsigned .size : Ty).accepts (u64 n) = true := by intro n; rfl
  have targetTyped : (target.decl.ty == (.int .w32 .unsigned .machine : Ty)) = true := by
    rw [targetType]; rfl
  simp only [prepareCall,self,ancestors,Bool.false_or,Bool.false_eq_true,↓reduceIte,
    lookup,Bind.bind,Except.bind,scan_results,List.length_cons,List.length_nil,Nat.reduceAdd,
    show distinct ["$callResult267"] = true from rfl,Bool.not_true,Bool.or_self,
    List.mapM,List.mapM.loop,Pure.pure,Except.pure,targetBinding,List.zip_cons_cons,
    List.zip_nil_right,List.all_cons,List.all_nil,targetTyped,Bool.true_and,Bool.not_false]
  rw [allocation]
  simp [targetType,scan_results,show inlineScan.name = "scan_line" from rfl,scan_params,prepareArgs,prepareArg,source,tokens,Showcase.FragmentV1.reads,overlap,endLookup,startLookup,
    Showcase.FragmentV1.eval,endAfter,startAfter,Frame.write,initialEnd,initialStart,accepts64,targetRoot,sourceRoot,
    sourceBad,targetBad,badDecl,rootNe,Ne.symm rootNe,scanInitialFrame,scanInitialSlots,scanInitialBad,
    stateLayout,badLayout,scanPartialFrame,scanCallee,scanState,scanFrame,
    templateBuffers,scan_length,LexState.names,stateBindings,scanCells,StateSlots.cells,collision,
    Function.comp_def,shiftBinding,instBEqTy.beq,instBEqWidth.beq,instBEqSourceKind.beq,instBEqSignedness.beq,BEq.beq,instBEqRoot.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rw (config := {transparency := .all}) [stateLayout]
  simp [targetBad,badLayout,badDecl,rootNe,Ne.symm rootNe,scanInitialBad,
    BEq.beq,instBEqRoot.beq,instBEqTy.beq,instBEqWidth.beq,instBEqSignedness.beq,
    instBEqSourceKind.beq,collision,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  rfl



#print axioms scan_prepare_from_buffers
end SInline.ScanCallFrame
