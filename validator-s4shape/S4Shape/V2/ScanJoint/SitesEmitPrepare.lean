import S4Shape.V2.ScanJoint.SitesEmitBundle
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SourceArguments

-- @ref LLP 0002.003#118-s4-the-route — prepare literal emit directly from expression arguments and the scan's borrowed state.
namespace S4Shape.V2.ScanJoint.Sites.Emit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory.DirectEmit
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem eval_cell_above (f : Frame) (base : Nat)
    (bounds : ∀ b ∈ f.bindings, b.cell < base) (s : State) (cell : Nat) (value : Value)
    (expr : Expr) (lower : base ≤ cell) : eval f (s.setCell cell value) expr = eval f s expr := by
  apply Lower.FragmentV1.Simulation.Frames.CallEntry.eval_cells
  intro binding member
  have bound := bounds binding member
  simp [State.setCell,show binding.cell ≠ cell from by omega]

private theorem eval_nextCell (f : Frame) (s : State) (counter : Nat) (expr : Expr) :
    eval f {s with nextCell := counter} expr = eval f s expr :=
  Lower.FragmentV1.Simulation.Frames.CallEntry.eval_cells f {s with nextCell := counter} s (fun _ _ => rfl) expr

private theorem initial_kind (base : Nat) (buffers : List Buffer) :
    (Frame.mk "emit" ((indexedBindings shapeEmit.locals).map (shiftBinding base)) buffers []).binding "kind@937" =
      .ok ⟨⟨"kind@937",.int .w32 .unsigned .machine,"kind@937"⟩,base,base⟩ := rfl
private theorem initial_begin (base : Nat) (buffers : List Buffer) :
    (Frame.mk "emit" ((indexedBindings shapeEmit.locals).map (shiftBinding base)) buffers []).binding "begin@948" =
      .ok ⟨⟨"begin@948",.int .w64 .unsigned .size,"begin@948"⟩,base+1,base+1⟩ := rfl
private theorem initial_finish (base : Nat) (buffers : List Buffer) :
    (Frame.mk "emit" ((indexedBindings shapeEmit.locals).map (shiftBinding base)) buffers []).binding "end@961" =
      .ok ⟨⟨"end@961",.int .w64 .unsigned .size,"end@961"⟩,base+2,base+2⟩ := rfl
private theorem initial_col (base : Nat) (buffers : List Buffer) :
    (Frame.mk "emit" ((indexedBindings shapeEmit.locals).map (shiftBinding base)) buffers []).binding "col@972" =
      .ok ⟨⟨"col@972",.int .w64 .unsigned .size,"col@972"⟩,base+3,base+3⟩ := rfl

private theorem scan_borrowed_layout (base : Nat) (slots : StateSlots) :
    ((indexedBindings shapeEmit.locals).map (shiftBinding base)).map
      (fun b => match ((stateBindings "s@989" (RootMemory.DirectEmit.emitInitialSlots base)).zip (stateBindings "s@1319" slots)).find?
          (fun pair => pair.1.decl.name == b.decl.name) with
        | none => b
        | some (_,src) => { b with cell := src.cell,root := src.root }) = RootMemory.DirectEmit.emitBindings base slots := rfl

 theorem variant_emit_prepared (a : EntryInput) (c : Config) (slots : StateSlots)
    (arg0 arg1 arg2 arg3 : Expr) (kind begin finish col : Nat)
    (read0 : eval c.frame c.state arg0 = .ok (u32 kind))
    (read1 : eval c.frame c.state arg1 = .ok (u64 begin))
    (read2 : eval c.frame c.state arg2 = .ok (u64 finish))
    (read3 : eval c.frame c.state arg3 = .ok (u64 col))
    (arg0Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg0 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (arg1Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg1 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (arg2Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg2 = .ok roots ∧ overlap roots [.region "toks"] = false)
    (arg3Safe : ∃ roots, Showcase.FragmentV1.reads c.frame arg3 = .ok roots ∧ overlap roots [.region "toks"] = false) (tokens : c.frame.buffer "toks" = .ok (Simple.tokenBuffer a))
    (bufferDistinct : distinct (c.frame.buffers.map (·.name)) = true)
    (bundle : StateBundle c "s@1319" slots)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    prepareCall shapeProgram c [] "emit"
      [.buffer "toks",.value arg0,.value arg1,.value arg2,.value arg3,
        .inout (LexState.names "s@1319")] = .ok (RootMemory.DirectEmit.emitCallee a c slots kind begin finish col) := by
  obtain ⟨roots0,uses0,safe0⟩ := arg0Safe
  obtain ⟨roots1,uses1,safe1⟩ := arg1Safe
  obtain ⟨roots2,uses2,safe2⟩ := arg2Safe
  obtain ⟨roots3,uses3,safe3⟩ := arg3Safe
  have self : (c.frame.function == "emit") = false := by
    have ne : c.frame.function ≠ "emit" := by intro eq; simp [eq,callRank] at currentRank
    simpa using ne
  have ancestors : c.callers.any (·.frame.function == "emit") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have rank := callerRanks caller hc
    have ne : caller.frame.function ≠ "emit" := by intro eq; simp [eq,callRank] at rank
    simpa using ne
  have collision : ¬ ∃ x ∈ c.frame.buffers,
      instBEqBufferRole.beq x.role .constant = true ∧ "toks" = x.name := by
    rintro ⟨x,hx,hr,hn⟩
    have eq := Hoare.buffer_name_injective (Hoare.distinct_nodup bufferDistinct) hx
      (Hoare.buffer_member tokens) hn.symm
    have role := congrArg Buffer.role eq
    have constant := role_constant_of_beq hr
    simp only [Simple.tokenBuffer,constant] at role
    cases role
  have allocation : allocateFrame shapeEmit c.state = .ok
      (RootMemory.DirectEmit.emitInitialFrame c.state.nextCell [],{ c.state with nextCell := c.state.nextCell+12 }) :=
    allocate_frame_from_zero shapeEmit c.state RootMemory.DirectEmit.emit_unique RootMemory.DirectEmit.emit_locals_valid rfl emit_allocation
  have read1After : eval c.frame
      (({ c.state with nextCell := c.state.nextCell+12 }).setCell c.state.nextCell (u32 kind)) arg1 = .ok (u64 begin) :=
    (eval_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega)).trans ((eval_nextCell _ _ _ _).trans read1)
  have read2After : eval c.frame
      ((({ c.state with nextCell := c.state.nextCell+12 }).setCell c.state.nextCell (u32 kind)).setCell
        (c.state.nextCell+1) (u64 begin)) arg2 = .ok (u64 finish) := by
    rw [eval_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega),
      eval_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega)]
    exact (eval_nextCell _ _ _ _).trans read2
  have read3After : eval c.frame
      (((({ c.state with nextCell := c.state.nextCell+12 }).setCell c.state.nextCell (u32 kind)).setCell
        (c.state.nextCell+1) (u64 begin)).setCell (c.state.nextCell+2) (u64 finish)) arg3 = .ok (u64 col) := by
    rw [eval_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega),
      eval_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega),
      eval_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega)]
    exact (eval_nextCell _ _ _ _).trans read3
  have read0After : eval c.frame { c.state with nextCell := c.state.nextCell+12 } arg0 = .ok (u32 kind) := (eval_nextCell _ _ _ _).trans read0
  have sourceRoot := bundle.1
  have targetRoot := RootMemory.DirectEmit.emit_initial_root c.state.nextCell
    [⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩]
  simp [LexState.names] at sourceRoot targetRoot
  have accepts32 : ∀ n, (.int .w32 .unsigned .machine : Ty).accepts (u32 n) = true := by intro n; rfl
  have accepts64 : ∀ n, (.int .w64 .unsigned .size : Ty).accepts (u64 n) = true := by intro n; rfl
  simp only [prepareCall,self,ancestors,Bool.false_or,Bool.false_eq_true,↓reduceIte,
    RootMemory.DirectEmit.emit_lookup,Bind.bind,Except.bind,RootMemory.DirectEmit.emit_results,List.length_nil,Nat.reduceAdd,
    show distinct [] = true from rfl,Bool.not_true,Bool.or_self,beq_self_eq_true,
    List.mapM,List.mapM.loop,Pure.pure,Except.pure,List.zip_nil_right,List.all_nil,Bool.not_false]
  rw [allocation]
  simp [RootMemory.DirectEmit.emit_params,prepareArgs,prepareArg,tokens,uses0,uses1,uses2,uses3,safe0,safe1,safe2,safe3,
    eval,read0After,read1After,read2After,read3After,Frame.write,initial_kind,initial_begin,initial_finish,initial_col,
    Simple.tokenBuffer,accepts32,accepts64,targetRoot,sourceRoot,RootMemory.DirectEmit.emitInitialFrame,scan_borrowed_layout,
    stateBindings,RootMemory.DirectEmit.emitInitialSlots,LexState.names,collision,instBEqTy.beq,instBEqWidth.beq,
    instBEqSourceKind.beq,instBEqSignedness.beq,RootMemory.DirectEmit.emitCallee,RootMemory.DirectEmit.emitFrame,RootMemory.DirectEmit.emitState,
    BEq.beq,instBEqRoot.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

  rfl


#print axioms variant_emit_prepared
end S4Shape.V2.ScanJoint.Sites.Emit
