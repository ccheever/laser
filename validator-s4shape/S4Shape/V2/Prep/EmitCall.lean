import S4Shape.V2.Prep.Borrows
import S4Shape.V2.Prep.AtEntry
import Validator.Showcase.LexerCore.EmitInputs
import Validator.Showcase.LexerCore.EmitReady
import Validator.Showcase.LexerCore.RootIndentScan.EmitReady

/-!
[inferred] Allocate precisely V2's twelve emit formals, snapshot its four
value arguments, and borrow the caller's complete lexer-state root.
-- @ref LLP 0002.003#118-s4-the-route — prepare the actual compact emit activation without scalar-root coincidence.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

variable {c : Config} {a : EntryInput} {slots : StateSlots} {stem : Name}

def flatEmitFrame (a : EntryInput) (c : Config) (slots : StateSlots) : Frame :=
  ⟨"emit", ((indexedBindings LaserFragment.fn_933.locals).take 4).map (shiftBinding c.state.nextCell) ++
      stateBindings "s@989" slots,
    ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩ ::
      c.frame.buffers.filter (·.role == .constant),[]⟩

def flatEmitState (c : Config) (kind begin finish col : Nat) : State :=
  (((({c.state with nextCell := c.state.nextCell+12}).setCell c.state.nextCell (u32 kind)).setCell
    (c.state.nextCell+1) (u64 begin)).setCell (c.state.nextCell+2) (u64 finish)).setCell
    (c.state.nextCell+3) (u64 col)

def flatEmitCallee (a : EntryInput) (c : Config) (slots : StateSlots) (kind begin finish col : Nat) : Config :=
  ⟨flatEmitState c kind begin finish col,flatEmitFrame a c slots,[],⟨c.frame,c.todo,[]⟩ :: c.callers⟩

theorem flatEmit_allocate (s : State) : allocateFrame V2.shapeEmit s = .ok
    (⟨"emit",(indexedBindings V2.shapeEmit.locals).map (shiftBinding s.nextCell),[],[]⟩,
      {s with nextCell := s.nextCell+12}) := rfl

private theorem flatEmit_initial_root (base : Nat) (buffers : List Buffer) :
    rootBindings (Frame.mk "emit" ((indexedBindings V2.shapeEmit.locals).map (shiftBinding base)) buffers [])
      (LexState.names "s@989") = .ok (stateBindings "s@989" (emitInitialSlots base)) := by
  simp [rootBindings,V2.emit_locals,S4Shape.EmitProof.flatLocals,LexState.names,Frame.binding,indexedBindings,
    LaserFragment.fn_933,List.zipIdx,List.idxOf_cons,distinct,List.eraseDups_cons,shiftBinding,emitInitialSlots,stateBindings,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem flatEmit_borrowed_layout (base : Nat) (slots : StateSlots) (stem : Name) :
    ((indexedBindings V2.shapeEmit.locals).map (shiftBinding base)).map
      (fun b => match ((stateBindings "s@989" (emitInitialSlots base)).zip (stateBindings stem slots)).find?
          (fun pair => pair.1.decl.name == b.decl.name) with
        | none => b
        | some (_,src) => { b with cell := src.cell,root := src.root }) =
      ((indexedBindings LaserFragment.fn_933.locals).take 4).map (shiftBinding base) ++ stateBindings "s@989" slots := by
  rfl

theorem flatEmit_prepare (p : Program) (lookup : p.function "emit" = .ok V2.shapeEmit)
    (a : EntryInput) (c : Config) (slots : StateSlots) (stem : Name)
    (arg0 arg1 arg2 arg3 : Name) (kind begin finish col : Nat)
    (read0 : c.frame.read c.state arg0 = .ok (u32 kind))
    (read1 : c.frame.read c.state arg1 = .ok (u64 begin))
    (read2 : c.frame.read c.state arg2 = .ok (u64 finish))
    (read3 : c.frame.read c.state arg3 = .ok (u64 col))
    (tokens : c.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩)
    (names : distinct (c.frame.buffers.map (·.name)) = true)
    (bundle : StateBundle c stem slots)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    prepareCall p c [] "emit"
      [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),.value (.local arg3),
        .inout (LexState.names stem)] = .ok {flatEmitCallee a c slots kind begin finish col with todo := [.stmt V2.shapeEmit.body]} := by
  have self : (c.frame.function == "emit") = false := by
    have ne : c.frame.function ≠ "emit" := by intro eq; simp [eq,callRank] at currentRank
    simpa using ne
  have ancestors : c.callers.any (·.frame.function == "emit") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have rank := callerRanks caller hc
    have ne : caller.frame.function ≠ "emit" := by intro eq; simp [eq,callRank] at rank
    simpa using ne
  obtain ⟨b0,binding0⟩ := read_binding read0
  obtain ⟨b1,binding1⟩ := read_binding read1
  obtain ⟨b2,binding2⟩ := read_binding read2
  obtain ⟨b3,binding3⟩ := read_binding read3
  have collision : ¬ ∃ x ∈ c.frame.buffers,
      instBEqBufferRole.beq x.role .constant = true ∧ "toks" = x.name := by
    rintro ⟨x,hx,hr,hn⟩
    have same := Hoare.buffer_name_injective (Hoare.distinct_nodup names) hx (Hoare.buffer_member tokens) hn.symm
    rw [same] at hr
    contradiction
  have read1After : c.frame.read
      (({c.state with nextCell := c.state.nextCell+12}).setCell c.state.nextCell (u32 kind)) arg1 = .ok (u64 begin) :=
    (read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega)).trans read1
  have read2After : c.frame.read
      ((({c.state with nextCell := c.state.nextCell+12}).setCell c.state.nextCell (u32 kind)).setCell
        (c.state.nextCell+1) (u64 begin)) arg2 = .ok (u64 finish) := by
    rw [read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega),
      read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega)]
    exact read2
  have read3After : c.frame.read
      (((({c.state with nextCell := c.state.nextCell+12}).setCell c.state.nextCell (u32 kind)).setCell
        (c.state.nextCell+1) (u64 begin)).setCell (c.state.nextCell+2) (u64 finish)) arg3 = .ok (u64 col) := by
    rw [read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega),
      read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega),
      read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega)]
    exact read3
  have read0After : c.frame.read {c.state with nextCell := c.state.nextCell+12} arg0 = .ok (u32 kind) := read0
  have sourceRoot := bundle.1
  have targetRoot := flatEmit_initial_root c.state.nextCell
    [⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩]
  simp only [LexState.names,String.reduceAppend] at sourceRoot targetRoot
  have initial_kind : ∀ buffers, (Frame.mk "emit" ((indexedBindings V2.shapeEmit.locals).map (shiftBinding c.state.nextCell)) buffers []).binding "kind@937" =
      .ok ⟨⟨"kind@937",.int .w32 .unsigned .machine,"kind@937"⟩,c.state.nextCell,c.state.nextCell⟩ := by intro buffers; rfl
  have initial_begin : ∀ buffers, (Frame.mk "emit" ((indexedBindings V2.shapeEmit.locals).map (shiftBinding c.state.nextCell)) buffers []).binding "begin@948" =
      .ok ⟨⟨"begin@948",.int .w64 .unsigned .size,"begin@948"⟩,c.state.nextCell+1,c.state.nextCell+1⟩ := by intro buffers; rfl
  have initial_finish : ∀ buffers, (Frame.mk "emit" ((indexedBindings V2.shapeEmit.locals).map (shiftBinding c.state.nextCell)) buffers []).binding "end@961" =
      .ok ⟨⟨"end@961",.int .w64 .unsigned .size,"end@961"⟩,c.state.nextCell+2,c.state.nextCell+2⟩ := by intro buffers; rfl
  have initial_col : ∀ buffers, (Frame.mk "emit" ((indexedBindings V2.shapeEmit.locals).map (shiftBinding c.state.nextCell)) buffers []).binding "col@972" =
      .ok ⟨⟨"col@972",.int .w64 .unsigned .size,"col@972"⟩,c.state.nextCell+3,c.state.nextCell+3⟩ := by intro buffers; rfl
  have accepts32 : ∀ n, (.int .w32 .unsigned .machine : Ty).accepts (u32 n) = true := by intro n; rfl
  have accepts64 : ∀ n, (.int .w64 .unsigned .size : Ty).accepts (u64 n) = true := by intro n; rfl
  simp only [prepareCall,self,ancestors,Bool.false_or,Bool.false_eq_true,↓reduceIte,
    lookup,Bind.bind,Except.bind,show V2.shapeEmit.results = [] from rfl,List.length_nil,Nat.reduceAdd,
    show distinct [] = true from rfl,Bool.not_true,Bool.or_self,beq_self_eq_true,
    List.mapM,List.mapM.loop,Pure.pure,Except.pure,List.zip_nil_right,List.all_nil,Bool.not_false,flatEmit_allocate]
  simp [V2.emit_params,emit_params,prepareArgs,prepareArg,tokens,Showcase.FragmentV1.reads,overlap,binding0,binding1,binding2,binding3,
    Showcase.FragmentV1.eval,read0After,read1After,read2After,read3After,Frame.write,initial_kind,initial_begin,initial_finish,initial_col,
    accepts32,accepts64,targetRoot,sourceRoot,flatEmit_borrowed_layout,
    stateBindings,emitInitialSlots,LexState.names,collision,instBEqTy.beq,instBEqWidth.beq,
    instBEqSourceKind.beq,instBEqSignedness.beq,BEq.beq,instBEqRoot.beq,
    flatEmitCallee,flatEmitFrame,flatEmitState,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

  rfl

#print axioms flatEmit_prepare
end S4Shape.Callee
