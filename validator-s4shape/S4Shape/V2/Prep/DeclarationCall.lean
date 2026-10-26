import S4Shape.V2.Prep.AtEntry
import Validator.Showcase.LexerCore.RootSnapshot.DeclarationCall

-- @ref LLP 0002.003#118-s4-the-route — reuse frozen scalar call preparation at the actual target descriptor.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit.Snapshot.Declaration
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {target : Binding}

private theorem read_fresh (c : Config) (arg : Name) (value : Value)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell) :
    c.frame.read (c.state.setCell c.state.nextCell value) arg = c.frame.read c.state arg := by
  unfold Frame.read
  cases hb : c.frame.binding arg with
  | error msg => rfl
  | ok b =>
    have bound := bounds b (Hoare.binding_member hb)
    simp [Bind.bind,Except.bind,State.setCell,show b.cell ≠ c.state.nextCell from by omega]

theorem decl_prepare_from_buffer (p : Program)
    (lookup : p.function fn.name = .ok fn) (a : EntryInput) (c : Config)
    (dst arg0 arg1 : Name) (begin finish : Nat)
    (destination : c.frame.binding dst = .ok target)
    (type : target.decl.ty = .bool)
    (read0 : c.frame.read c.state arg0 = .ok (u64 begin))
    (read1 : c.frame.read c.state arg1 = .ok (u64 finish))
    (buffer : c.frame.buffer "b" = .ok ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩)
    (names : distinct (c.frame.buffers.map (·.name)) = true)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (currentRank : callRank fn.name < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, callRank fn.name < callRank caller.frame.function) :
    prepareCall p c [dst] fn.name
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
    exact source_pool_names buffer names x (List.mem_filter.mpr ⟨hx,hr⟩) hn.symm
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
    lookup,Bind.bind,Except.bind,decl_results,List.length_cons,List.length_nil,Nat.reduceAdd,
    show distinct [dst] = true from by simp [distinct,List.eraseDups_cons],
    Bool.not_true,Bool.or_self,beq_self_eq_true,List.mapM,List.mapM.loop,destination,
    Pure.pure,Except.pure,List.zip_cons_cons,List.zip_nil_right,List.all_cons,List.all_nil,
    dstType,Bool.true_and,Bool.not_false]
  rw [allocation]
  simp [decl_params,prepareArgs,prepareArg,type,instBEqTy.beq,instBEqWidth.beq,
    instBEqSourceKind.beq,instBEqSignedness.beq,distinctParams,collisionProp,buffer,Showcase.FragmentV1.reads,overlap,binding0,binding1,
    Showcase.FragmentV1.eval,read0After,read1After,Frame.write,decl_first_binding,decl_last_binding,
    declCallee,declState,declFrame,accepts64,BEq.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]


#print axioms decl_prepare_from_buffer
end S4Shape.Callee
