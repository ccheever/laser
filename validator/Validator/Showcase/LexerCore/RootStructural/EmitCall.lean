import Validator.Showcase.LexerCore.RootStructural.EmitMetadata
import Validator.Showcase.LexerCore.TemplateCall
import Validator.Showcase.LexerCore.StateBundleReads
import Validator.Showcase.LexerCore.Rules.FreshReads

/-!
[inferred] Emit first snapshots kind/span/column, then aliases the caller's
entire state root. Its writable token descriptor is reserved independently.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual mixed value/inout call preparation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def emitFrame (a : EntryInput) (c : Config) (slots : StateSlots) : Frame :=
  ⟨"emit",emitBindings c.state.nextCell slots,
    ⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩ ::
      c.frame.buffers.filter (·.role == .constant),[]⟩

def emitState (c : Config) (kind begin finish col : Nat) : State :=
  (((({ c.state with nextCell := c.state.nextCell+40 }).setCell c.state.nextCell (u32 kind)).setCell
    (c.state.nextCell+1) (u64 begin)).setCell (c.state.nextCell+2) (u64 finish)).setCell
    (c.state.nextCell+3) (u64 col)

def emitCallee (a : EntryInput) (c : Config) (slots : StateSlots) (kind begin finish col : Nat) : Config :=
  ⟨emitState c kind begin finish col,emitFrame a c slots,[.stmt LaserFragment.fn_933.body],
    ⟨c.frame,c.todo,[]⟩::c.callers⟩

private theorem initial_kind (base : Nat) (buffers : List Buffer) :
    (Frame.mk "emit" ((indexedBindings LaserFragment.fn_933.locals).map (shiftBinding base)) buffers []).binding "kind@937" =
      .ok ⟨⟨"kind@937",.int .w32 .unsigned .machine,"kind@937"⟩,base,base⟩ := rfl
private theorem initial_begin (base : Nat) (buffers : List Buffer) :
    (Frame.mk "emit" ((indexedBindings LaserFragment.fn_933.locals).map (shiftBinding base)) buffers []).binding "begin@948" =
      .ok ⟨⟨"begin@948",.int .w64 .unsigned .size,"begin@948"⟩,base+1,base+1⟩ := rfl
private theorem initial_finish (base : Nat) (buffers : List Buffer) :
    (Frame.mk "emit" ((indexedBindings LaserFragment.fn_933.locals).map (shiftBinding base)) buffers []).binding "end@961" =
      .ok ⟨⟨"end@961",.int .w64 .unsigned .size,"end@961"⟩,base+2,base+2⟩ := rfl
private theorem initial_col (base : Nat) (buffers : List Buffer) :
    (Frame.mk "emit" ((indexedBindings LaserFragment.fn_933.locals).map (shiftBinding base)) buffers []).binding "col@972" =
      .ok ⟨⟨"col@972",.int .w64 .unsigned .size,"col@972"⟩,base+3,base+3⟩ := rfl

 theorem emit_call_prepared (a : EntryInput) (c : Config) (slots : StateSlots)
    (arg0 arg1 arg2 arg3 : Name) (kind begin finish col : Nat)
    (read0 : c.frame.read c.state arg0 = .ok (u32 kind))
    (read1 : c.frame.read c.state arg1 = .ok (u64 begin))
    (read2 : c.frame.read c.state arg2 = .ok (u64 finish))
    (read3 : c.frame.read c.state arg3 = .ok (u64 col)) (tokens : Tokens a c)
    (bundle : StateBundle c "s@5117" slots)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    prepareCall lexerS3 c [] "emit"
      [.buffer "toks",.value (.local arg0),.value (.local arg1),.value (.local arg2),.value (.local arg3),
        .inout (LexState.names "s@5117")] = .ok (emitCallee a c slots kind begin finish col) := by
  have self : (c.frame.function == "emit") = false := by
    have ne : c.frame.function ≠ "emit" := by intro eq; simp [eq,callRank] at currentRank
    simpa using ne
  have ancestors : c.callers.any (·.frame.function == "emit") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have rank := callerRanks caller hc
    have ne : caller.frame.function ≠ "emit" := by intro eq; simp [eq,callRank] at rank
    simpa using ne
  have getBinding : ∀ arg value, c.frame.read c.state arg = .ok value → ∃ b, c.frame.binding arg = .ok b := by
    intro arg value read
    unfold Frame.read at read
    cases hb : c.frame.binding arg with
    | error msg => simp [hb,Bind.bind,Except.bind] at read
    | ok b => exact ⟨b,rfl⟩
  obtain ⟨b0,binding0⟩ := getBinding arg0 _ read0
  obtain ⟨b1,binding1⟩ := getBinding arg1 _ read1
  obtain ⟨b2,binding2⟩ := getBinding arg2 _ read2
  obtain ⟨b3,binding3⟩ := getBinding arg3 _ read3
  have collision : ¬ ∃ x ∈ c.frame.buffers,
      instBEqBufferRole.beq x.role .constant = true ∧ "toks" = x.name := by
    rintro ⟨x,hx,hr,hn⟩
    exact constant_name_ne_tokens tokens x hx (role_constant_of_beq hr) hn.symm
  have allocation : allocateFrame LaserFragment.fn_933 c.state = .ok
      (emitInitialFrame c.state.nextCell [],{ c.state with nextCell := c.state.nextCell+40 }) :=
    allocate_frame_from_zero LaserFragment.fn_933 c.state emit_unique emit_locals_valid rfl emit_allocation
  have read1After : c.frame.read
      (({ c.state with nextCell := c.state.nextCell+40 }).setCell c.state.nextCell (u32 kind)) arg1 = .ok (u64 begin) :=
    (read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega)).trans read1
  have read2After : c.frame.read
      ((({ c.state with nextCell := c.state.nextCell+40 }).setCell c.state.nextCell (u32 kind)).setCell
        (c.state.nextCell+1) (u64 begin)) arg2 = .ok (u64 finish) := by
    rw [read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega),
      read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega)]
    exact read2
  have read3After : c.frame.read
      (((({ c.state with nextCell := c.state.nextCell+40 }).setCell c.state.nextCell (u32 kind)).setCell
        (c.state.nextCell+1) (u64 begin)).setCell (c.state.nextCell+2) (u64 finish)) arg3 = .ok (u64 col) := by
    rw [read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega),
      read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega),
      read_cell_above c.frame c.state.nextCell bounds _ _ _ _ (by omega)]
    exact read3
  have read0After : c.frame.read { c.state with nextCell := c.state.nextCell+40 } arg0 = .ok (u32 kind) := read0
  have sourceRoot := bundle.1
  have targetRoot := emit_initial_root c.state.nextCell
    [⟨"toks","toks",.tokens,a.tokens,a.tokenCapacity,"Token",true⟩]
  simp [LexState.names] at sourceRoot targetRoot
  have accepts32 : ∀ n, (.int .w32 .unsigned .machine : Ty).accepts (u32 n) = true := by intro n; rfl
  have accepts64 : ∀ n, (.int .w64 .unsigned .size : Ty).accepts (u64 n) = true := by intro n; rfl
  simp only [prepareCall,self,ancestors,Bool.false_or,Bool.false_eq_true,↓reduceIte,
    emit_lookup,Bind.bind,Except.bind,emit_results,List.length_nil,Nat.reduceAdd,
    show distinct [] = true from rfl,Bool.not_true,Bool.or_self,beq_self_eq_true,
    List.mapM,List.mapM.loop,Pure.pure,Except.pure,List.zip_nil_right,List.all_nil,Bool.not_false]
  rw [allocation]
  simp [emit_params,prepareArgs,prepareArg,tokens.2,reads,overlap,binding0,binding1,binding2,binding3,
    eval,read0After,read1After,read2After,read3After,Frame.write,initial_kind,initial_begin,initial_finish,initial_col,
    accepts32,accepts64,targetRoot,sourceRoot,emitInitialFrame,emit_borrowed_layout,
    stateBindings,emitInitialSlots,LexState.names,collision,instBEqTy.beq,instBEqWidth.beq,
    instBEqSourceKind.beq,instBEqSignedness.beq,emitCallee,emitFrame,emitState,
    BEq.beq,instBEqRoot.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

  rfl

#print axioms emit_call_prepared
end Validator.Showcase.FragmentV1.Lexer.RootSplit.RootEmit
