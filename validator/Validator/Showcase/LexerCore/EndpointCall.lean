import Validator.Showcase.LexerCore.EndpointMetadata
import Validator.Showcase.LexerCore.AtCall

/-!
[inferred] Actual source-buffer and two-size-argument preparation shared by
ident_end and vendor_end. The checked return is composed separately below.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — copied endpoints and forwarded source permission.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def endpointFrame (h : EndpointHelper) (a : EntryInput) (c : Config) : Frame :=
  ⟨h.fn.name,(indexedBindings h.fn.locals).map (shiftBinding c.state.nextCell),
    ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ ::
      c.frame.buffers.filter (·.role == .constant),h.fn.results⟩

def endpointState (h : EndpointHelper) (c : Config) (begin finish : Nat) : State :=
  (({ c.state with nextCell := c.state.nextCell+h.fn.locals.length }).setCell
    c.state.nextCell (u64 begin)).setCell (c.state.nextCell+1) (u64 finish)

def endpointCallee (h : EndpointHelper) (a : EntryInput) (c : Config) (dst : Name)
    (begin finish : Nat) : Config :=
  ⟨endpointState h c begin finish,endpointFrame h a c,[.stmt h.fn.body],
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

 theorem endpoint_call_prepared (h : EndpointHelper) (a : EntryInput) (c : Config)
    (dst arg0 arg1 : Name) (begin finish : Nat)
    (destination : c.frame.binding dst = .ok target)
    (type : target.decl.ty = .int .w64 .unsigned .size)
    (read0 : c.frame.read c.state arg0 = .ok (u64 begin))
    (read1 : c.frame.read c.state arg1 = .ok (u64 finish)) (src : Source a c)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (currentRank : callRank h.fn.name < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, callRank h.fn.name < callRank caller.frame.function) :
    prepareCall lexerS3 c [dst] h.fn.name
      [.buffer "b",.value (.local arg0),.value (.local arg1)] =
      .ok (endpointCallee h a c dst begin finish) := by
  have self : (c.frame.function == h.fn.name) = false := by
    have ne : c.frame.function ≠ h.fn.name := by intro eq; simp [eq] at currentRank
    simpa using ne
  have ancestors : c.callers.any (·.frame.function == h.fn.name) = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have rank := callerRanks caller hc
    have ne : caller.frame.function ≠ h.fn.name := by intro eq; simp [eq] at rank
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
  have distinctParams : h.last ≠ h.first := by cases h <;> decide
  have collisionProp : ¬ ∃ x ∈ c.frame.buffers,
      instBEqBufferRole.beq x.role .constant = true ∧ "b" = x.name := collision
  have allocation := allocate_frame_from_zero h.fn c.state (endpoint_unique h)
    (endpoint_locals_valid h) (by rw [endpoint_results]; rfl) (endpoint_allocation h)
  have read0After : c.frame.read { c.state with nextCell := c.state.nextCell+h.fn.locals.length }
      arg0 = .ok (u64 begin) := read0
  have read1After : c.frame.read
      (({ c.state with nextCell := c.state.nextCell+h.fn.locals.length }).setCell
        c.state.nextCell (u64 begin)) arg1 = .ok (u64 finish) :=
    (read_fresh c arg1 (u64 begin) bounds).trans read1
  have accepts64 : ∀ n, (.int .w64 .unsigned .size : Ty).accepts (u64 n) = true := by intro n; rfl
  have dstType : (target.decl.ty == .int .w64 .unsigned .size) = true := by rw [type]; rfl
  simp only [prepareCall,self,ancestors,Bool.false_or,Bool.false_eq_true,↓reduceIte,
    endpoint_lookup,Bind.bind,Except.bind,endpoint_results,List.length_cons,List.length_nil,Nat.reduceAdd,
    show distinct [dst] = true from by simp [distinct,List.eraseDups_cons],
    Bool.not_true,Bool.or_self,beq_self_eq_true,List.mapM,List.mapM.loop,destination,
    Pure.pure,Except.pure,List.zip_cons_cons,List.zip_nil_right,List.all_cons,List.all_nil,
    dstType,Bool.true_and,Bool.not_false]
  rw [allocation]
  simp [endpoint_params,prepareArgs,prepareArg,type,instBEqTy.beq,instBEqWidth.beq,
    instBEqSourceKind.beq,instBEqSignedness.beq,distinctParams,collisionProp,src.2,reads,overlap,binding0,binding1,
    eval,read0After,read1After,Frame.write,endpoint_first_binding,endpoint_last_binding,
    endpointCallee,endpointState,endpointFrame,accepts64,BEq.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem endpoint_ready (h : EndpointHelper) (a : EntryInput) (c : Config) (dst : Name)
    (begin finish : Nat)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : callRank h.fn.name < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, callRank h.fn.name < callRank caller.frame.function) :
    FrameReady h.fn (endpointCallee h a c dst begin finish) := by
  apply frame_ready_two h.fn c.state _ _ _ h.first h.last (u64 begin) (u64 finish)
    ⟨⟨h.first,.int .w64 .unsigned .size,h.first⟩,c.state.nextCell,c.state.nextCell⟩
    ⟨⟨h.last,.int .w64 .unsigned .size,h.last⟩,c.state.nextCell+1,c.state.nextCell+1⟩
    (by rw [endpoint_params]; rfl) (endpoint_first_binding h _ _) (endpoint_last_binding h _ _)
    rfl rfl (by rfl) (by rfl) fresh
  intro caller hc
  rcases List.mem_cons.mp hc with rfl | hc
  · exact currentRank
  · exact callerRanks caller hc

 theorem endpoint_inputs (h : EndpointHelper) (a : EntryInput) (c : Config) (dst : Name)
    (begin finish : Nat) : Inputs (endpointCallee h a c dst begin finish)
      [(h.first,u64 begin),(h.last,u64 finish)] := by
  intro nv hn
  simp only [List.mem_cons,List.not_mem_nil,or_false] at hn
  rcases hn with rfl | rfl
  all_goals simp [endpointCallee,endpointFrame,endpointState,Frame.read,
    endpoint_first_binding,endpoint_last_binding,State.setCell,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem endpoint_source (h : EndpointHelper) (src : Source a c) :
    Source a (endpointCallee h a c dst begin finish) := by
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
  · simp [endpointCallee,endpointFrame,Frame.buffer,Option.toExcept]

#print axioms endpoint_call_prepared
#print axioms endpoint_ready
end Validator.Showcase.FragmentV1.Lexer
