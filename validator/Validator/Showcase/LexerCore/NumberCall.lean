import Validator.Showcase.LexerCore.NumberMetadata
import Validator.Showcase.LexerCore.AtCall

/-!
[inferred] Actual source-buffer and two-size-argument preparation shared by
number_overflows. The checked return is composed separately below.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — copied numbers and forwarded source permission.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def numberFrame (a : EntryInput) (c : Config) : Frame :=
  ⟨LaserFragment.fn_938.name,(indexedBindings LaserFragment.fn_938.locals).map (shiftBinding c.state.nextCell),
    ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ ::
      c.frame.buffers.filter (·.role == .constant),LaserFragment.fn_938.results⟩

def numberState (c : Config) (begin finish : Nat) : State :=
  (({ c.state with nextCell := c.state.nextCell+LaserFragment.fn_938.locals.length }).setCell
    c.state.nextCell (u64 begin)).setCell (c.state.nextCell+1) (u64 finish)

def numberCallee (a : EntryInput) (c : Config) (dst : Name)
    (begin finish : Nat) : Config :=
  ⟨numberState c begin finish,numberFrame a c,[.stmt LaserFragment.fn_938.body],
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

 theorem number_call_prepared (a : EntryInput) (c : Config)
    (dst arg0 arg1 : Name) (begin finish : Nat)
    (destination : c.frame.binding dst = .ok target)
    (type : target.decl.ty = .bool)
    (read0 : c.frame.read c.state arg0 = .ok (u64 begin))
    (read1 : c.frame.read c.state arg1 = .ok (u64 finish)) (src : Source a c)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (currentRank : callRank LaserFragment.fn_938.name < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, callRank LaserFragment.fn_938.name < callRank caller.frame.function) :
    prepareCall lexerS3 c [dst] LaserFragment.fn_938.name
      [.buffer "b",.value (.local arg0),.value (.local arg1)] =
      .ok (numberCallee a c dst begin finish) := by
  have self : (c.frame.function == LaserFragment.fn_938.name) = false := by
    have ne : c.frame.function ≠ LaserFragment.fn_938.name := by intro eq; simp [eq] at currentRank
    simpa using ne
  have ancestors : c.callers.any (·.frame.function == LaserFragment.fn_938.name) = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have rank := callerRanks caller hc
    have ne : caller.frame.function ≠ LaserFragment.fn_938.name := by intro eq; simp [eq] at rank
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
  have distinctParams : "end@4907" ≠ "begin@4894" := by decide
  have collisionProp : ¬ ∃ x ∈ c.frame.buffers,
      instBEqBufferRole.beq x.role .constant = true ∧ "b" = x.name := collision
  have allocation := allocate_frame_from_zero LaserFragment.fn_938 c.state (number_unique)
    (number_locals_valid) (by rw [number_results]; rfl) (number_allocation)
  have read0After : c.frame.read { c.state with nextCell := c.state.nextCell+LaserFragment.fn_938.locals.length }
      arg0 = .ok (u64 begin) := read0
  have read1After : c.frame.read
      (({ c.state with nextCell := c.state.nextCell+LaserFragment.fn_938.locals.length }).setCell
        c.state.nextCell (u64 begin)) arg1 = .ok (u64 finish) :=
    (read_fresh c arg1 (u64 begin) bounds).trans read1
  have accepts64 : ∀ n, (.int .w64 .unsigned .size : Ty).accepts (u64 n) = true := by intro n; rfl
  have dstType : (target.decl.ty == .bool) = true := by rw [type]; rfl
  simp only [prepareCall,self,ancestors,Bool.false_or,Bool.false_eq_true,↓reduceIte,
    number_lookup,Bind.bind,Except.bind,number_results,List.length_cons,List.length_nil,Nat.reduceAdd,
    show distinct [dst] = true from by simp [distinct,List.eraseDups_cons],
    Bool.not_true,Bool.or_self,beq_self_eq_true,List.mapM,List.mapM.loop,destination,
    Pure.pure,Except.pure,List.zip_cons_cons,List.zip_nil_right,List.all_cons,List.all_nil,
    dstType,Bool.true_and,Bool.not_false]
  rw [allocation]
  simp [number_params,prepareArgs,prepareArg,type,instBEqTy.beq,instBEqWidth.beq,
    instBEqSourceKind.beq,instBEqSignedness.beq,distinctParams,collisionProp,src.2,reads,overlap,binding0,binding1,
    eval,read0After,read1After,Frame.write,number_first_binding,number_last_binding,
    numberCallee,numberState,numberFrame,accepts64,BEq.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem number_ready (a : EntryInput) (c : Config) (dst : Name)
    (begin finish : Nat)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : callRank LaserFragment.fn_938.name < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, callRank LaserFragment.fn_938.name < callRank caller.frame.function) :
    FrameReady LaserFragment.fn_938 (numberCallee a c dst begin finish) := by
  apply frame_ready_two LaserFragment.fn_938 c.state _ _ _ "begin@4894" "end@4907" (u64 begin) (u64 finish)
    ⟨⟨"begin@4894",.int .w64 .unsigned .size,"begin@4894"⟩,c.state.nextCell,c.state.nextCell⟩
    ⟨⟨"end@4907",.int .w64 .unsigned .size,"end@4907"⟩,c.state.nextCell+1,c.state.nextCell+1⟩
    (by rw [number_params]; rfl) (number_first_binding _ _) (number_last_binding _ _)
    rfl rfl (by rfl) (by rfl) fresh
  intro caller hc
  rcases List.mem_cons.mp hc with rfl | hc
  · exact currentRank
  · exact callerRanks caller hc

 theorem number_inputs (a : EntryInput) (c : Config) (dst : Name)
    (begin finish : Nat) : Inputs (numberCallee a c dst begin finish)
      [("begin@4894",u64 begin),("end@4907",u64 finish)] := by
  intro nv hn
  simp only [List.mem_cons,List.not_mem_nil,or_false] at hn
  rcases hn with rfl | rfl
  all_goals simp [numberCallee,numberFrame,numberState,Frame.read,
    number_first_binding,number_last_binding,State.setCell,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem number_source (src : Source a c) :
    Source a (numberCallee a c dst begin finish) := by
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
  · simp [numberCallee,numberFrame,Frame.buffer,Option.toExcept]

 theorem number_pool (src : Source a c) (pool : Pool a c) :
    Pool a (numberCallee a c dst begin finish) := by
  have afterSource := number_source (dst := dst) (begin := begin) (finish := finish) src
  obtain ⟨context,placement,member,name,lookup⟩ := pool
  refine ⟨afterSource.1,placement,member,name,?_⟩
  apply buffer_of_mem (b := ⟨"$threshold","$threshold",.constant,placement.base,309,"u8",false⟩)
    (nodup_of_distinct afterSource.1.2.1)
  change _ ∈ _ :: c.frame.buffers.filter (·.role == .constant)
  apply List.mem_cons_of_mem
  exact List.mem_filter.mpr ⟨buffer_member lookup,rfl⟩

#print axioms number_call_prepared
#print axioms number_ready
end Validator.Showcase.FragmentV1.Lexer
