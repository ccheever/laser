import Validator.Showcase.LexerCore.RootSnapshot.DeclarationMetadata
import Validator.Showcase.LexerCore.AtCall

/-!
[inferred] Actual source-buffer and two-size-argument preparation shared by
ident_end and vendor_end. The checked return is composed separately below.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — copied decls and forwarded source permission.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot.Declaration
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def declFrame (a : EntryInput) (c : Config) : Frame :=
  ⟨fn.name,(indexedBindings fn.locals).map (shiftBinding c.state.nextCell),
    ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ ::
      c.frame.buffers.filter (·.role == .constant),fn.results⟩

def declState (c : Config) (begin finish : Nat) : State :=
  (({ c.state with nextCell := c.state.nextCell+fn.locals.length }).setCell
    c.state.nextCell (u64 begin)).setCell (c.state.nextCell+1) (u64 finish)

def declCallee (a : EntryInput) (c : Config) (dst : Name)
    (begin finish : Nat) : Config :=
  ⟨declState c begin finish,declFrame a c,[.stmt fn.body],
    ⟨c.frame,c.todo,[dst]⟩::c.callers⟩

private theorem read_fresh (c : Config) (arg : Name) (value : Value)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell) :
    c.frame.read (c.state.setCell c.state.nextCell value) arg = c.frame.read c.state arg := by
  unfold Frame.read
  cases hb : c.frame.binding arg with
  | error msg => rfl
  | ok b =>
    have bound := bounds b (binding_member hb)
    simp [Bind.bind,Except.bind,State.setCell,show b.cell ≠ c.state.nextCell from by omega]

 theorem decl_call_prepared (a : EntryInput) (c : Config)
    (dst arg0 arg1 : Name) (begin finish : Nat)
    (destination : c.frame.binding dst = .ok target)
    (type : target.decl.ty = .bool)
    (read0 : c.frame.read c.state arg0 = .ok (u64 begin))
    (read1 : c.frame.read c.state arg1 = .ok (u64 finish)) (src : Source a c)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (currentRank : callRank fn.name < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, callRank fn.name < callRank caller.frame.function) :
    prepareCall lexerS3 c [dst] fn.name
      [.buffer "b",.value (.local arg0),.value (.local arg1)] =
      .ok (declCallee a c dst begin finish) := by
  have self : (c.frame.function == fn.name) = false := by
    have ne : c.frame.function ≠ fn.name := by intro eq; simp [eq] at currentRank
    simpa using ne
  have ancestors : c.callers.any (·.frame.function == fn.name) = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have rank := callerRanks caller hc
    have ne : caller.frame.function ≠ fn.name := by intro eq; simp [eq] at rank
    simpa using ne
  obtain ⟨b0,binding0⟩ : ∃ b, c.frame.binding arg0 = .ok b := by
    unfold Frame.read at read0
    cases hb : c.frame.binding arg0 with
    | error msg => simp [hb,Bind.bind,Except.bind] at read0
    | ok b => exact ⟨b,rfl⟩
  obtain ⟨b1,binding1⟩ : ∃ b, c.frame.binding arg1 = .ok b := by
    unfold Frame.read at read1
    cases hb : c.frame.binding arg1 with
    | error msg => simp [hb,Bind.bind,Except.bind] at read1
    | ok b => exact ⟨b,rfl⟩
  have collision : ¬ ∃ x ∈ c.frame.buffers,
      (x.role == BufferRole.constant) = true ∧ "b" = x.name := by
    rintro ⟨x,hx,hr,hn⟩
    exact constant_name_ne_source src x hx (role_constant_of_beq hr) hn.symm
  have distinctParams : last ≠ first := by decide
  have collisionProp : ¬ ∃ x ∈ c.frame.buffers,
      instBEqBufferRole.beq x.role .constant = true ∧ "b" = x.name := collision
  have allocation := allocate_frame_from_zero fn c.state (decl_unique)
    (decl_locals_valid) (by rw [decl_results]; rfl) (decl_allocation)
  have read0After : c.frame.read { c.state with nextCell := c.state.nextCell+fn.locals.length }
      arg0 = .ok (u64 begin) := read0
  have read1After : c.frame.read
      (({ c.state with nextCell := c.state.nextCell+fn.locals.length }).setCell
        c.state.nextCell (u64 begin)) arg1 = .ok (u64 finish) :=
    (read_fresh c arg1 (u64 begin) bounds).trans read1
  have accepts64 : ∀ n, (.int .w64 .unsigned .size : Ty).accepts (u64 n) = true := by intro n; rfl
  have dstType : (target.decl.ty == .bool) = true := by rw [type]; rfl
  simp only [prepareCall,self,ancestors,Bool.false_or,Bool.false_eq_true,↓reduceIte,
    decl_lookup,Bind.bind,Except.bind,decl_results,List.length_cons,List.length_nil,Nat.reduceAdd,
    show distinct [dst] = true from by simp [distinct,List.eraseDups_cons],
    Bool.not_true,Bool.or_self,beq_self_eq_true,List.mapM,List.mapM.loop,destination,
    Pure.pure,Except.pure,List.zip_cons_cons,List.zip_nil_right,List.all_cons,List.all_nil,
    dstType,Bool.true_and,Bool.not_false]
  rw [allocation]
  simp [decl_params,prepareArgs,prepareArg,type,instBEqTy.beq,instBEqWidth.beq,
    instBEqSourceKind.beq,instBEqSignedness.beq,distinctParams,collisionProp,src.2,reads,overlap,binding0,binding1,
    eval,read0After,read1After,Frame.write,decl_first_binding,decl_last_binding,
    declCallee,declState,declFrame,accepts64,BEq.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem decl_ready (a : EntryInput) (c : Config) (dst : Name)
    (begin finish : Nat)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : callRank fn.name < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, callRank fn.name < callRank caller.frame.function) :
    FrameReady fn (declCallee a c dst begin finish) := by
  apply frame_ready_two fn c.state _ _ _ first last (u64 begin) (u64 finish)
    ⟨⟨first,.int .w64 .unsigned .size,first⟩,c.state.nextCell,c.state.nextCell⟩
    ⟨⟨last,.int .w64 .unsigned .size,last⟩,c.state.nextCell+1,c.state.nextCell+1⟩
    (by rw [decl_params]; rfl) (decl_first_binding _ _) (decl_last_binding _ _)
    rfl rfl (by rfl) (by rfl) fresh
  intro caller hc
  rcases List.mem_cons.mp hc with rfl | hc
  · exact currentRank
  · exact callerRanks caller hc

 theorem decl_inputs (a : EntryInput) (c : Config) (dst : Name)
    (begin finish : Nat) : Inputs (declCallee a c dst begin finish)
      [(first,u64 begin),(last,u64 finish)] := by
  intro nv hn
  simp only [List.mem_cons,List.not_mem_nil,or_false] at hn
  rcases hn with rfl | rfl
  all_goals simp [declCallee,declFrame,declState,Frame.read,
    decl_first_binding,decl_last_binding,State.setCell,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem decl_source (src : Source a c) :
    Source a (declCallee a c dst begin finish) := by
  have unique := nodup_of_distinct src.1.2.1
  have poolsUnique : ((c.frame.buffers.filter (·.role == .constant)).map (·.name)).Nodup :=
    List.Sublist.nodup (List.Sublist.map (fun b : Buffer => b.name) List.filter_sublist) unique
  have notB : "b" ∉ (c.frame.buffers.filter (·.role == .constant)).map (·.name) := by
    intro member
    obtain ⟨b,hb,hn⟩ := List.mem_map.mp member
    exact constant_name_ne_source src b (List.mem_filter.mp hb).1
      (role_constant_of_beq (List.mem_filter.mp hb).2) hn
  refine ⟨⟨src.1.1,distinct_of_nodup (List.nodup_cons.mpr ⟨notB,poolsUnique⟩),?_,src.1.2.2.2⟩,?_⟩
  · intro b hb
    change b ∈ ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ ::
      c.frame.buffers.filter (·.role == .constant) at hb
    rcases List.mem_cons.mp hb with rfl | hb
    · exact src.1.2.2.1 _ (buffer_member src.2)
    · exact src.1.2.2.1 _ (List.mem_filter.mp hb).1
  · simp [declCallee,declFrame,Frame.buffer,Option.toExcept]

#print axioms decl_call_prepared
#print axioms decl_ready
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot.Declaration
