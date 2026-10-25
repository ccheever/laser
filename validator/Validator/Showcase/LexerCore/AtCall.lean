import Validator.Showcase.LexerCore.StateFacts
import Validator.Showcase.LexerCore.Rules.Names
import Validator.Showcase.LexerCore.Rules.Calls

/-!
[inferred] Preparation of the three `at` lookaheads. The index is unrestricted;
fresh callee cells and the forwarded source descriptor are established here.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — actual call preparation and borrowed descriptors.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare Hoare.CoreRules
set_option maxRecDepth 4096
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

 theorem role_constant_of_beq (h : (role == BufferRole.constant) = true) : role = .constant := by
  cases role <;> simp_all [BEq.beq,instBEqBufferRole.beq,BufferRole.ctorIdx]

 theorem constant_name_ne_source (src : Source a c) (b : Buffer)
    (member : b ∈ c.frame.buffers) (constant : b.role = .constant) : b.name ≠ "b" := by
  intro name
  have same : b = ⟨"b", "b", .source, a.source, a.n+64, "u8", false⟩ :=
    name_injective (nodup_of_distinct src.1.2.1) member (buffer_member src.2) name
  have := congrArg Buffer.role same
  rw [constant] at this
  contradiction

private def atBindings (base : Nat) : List Binding :=
  LaserFragment.fn_944.locals.zipIdx.map fun (decl, index) => ⟨decl, base+index, base+index⟩

private def atFrame (a : EntryInput) (c : Config) : Frame :=
  ⟨"at", atBindings c.state.nextCell,
    ⟨"b", "b", .source, a.source, a.n+64, "u8", false⟩ ::
      c.frame.buffers.filter (·.role == .constant), LaserFragment.fn_944.results⟩

private def atState (c : Config) (i : BitVec 64) : State :=
  ({ c.state with nextCell := c.state.nextCell+6 }).setCell c.state.nextCell (.bits .w64 i)

private def atCallee (a : EntryInput) (c : Config) (dst : Name) (i : BitVec 64) : Config :=
  ⟨atState c i, atFrame a c, [.stmt LaserFragment.fn_944.body],
    ⟨c.frame,c.todo,[dst]⟩ :: c.callers⟩

 theorem at_lookup : lexerS3.function "at" = .ok LaserFragment.fn_944 := rfl

private theorem at_call_prepared (a : EntryInput) (c : Config) (dst arg : Name)
    (i : BitVec 64) (binding : c.frame.binding dst = .ok b)
    (type : b.decl.ty = .int .w8 .unsigned .machine)
    (argument : c.frame.read c.state arg = .ok (.bits .w64 i)) (src : Source a c)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    prepareCall lexerS3 c [dst] "at" [.buffer "b", .value (.local arg)] =
      .ok (atCallee a c dst i) := by
  have self : c.frame.function ≠ "at" := by intro he; simp [he,callRank] at currentRank
  have ancestors : c.callers.any (·.frame.function == "at") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have rank := callerRanks caller hc
    have ne : caller.frame.function ≠ "at" := by intro he; simp [he,callRank] at rank
    simpa using ne
  have collision : (c.frame.buffers.filter (·.role == .constant)).any
      (fun b => b.name == "b") = false := by
    apply List.any_eq_false.mpr
    intro pool hp
    have hp' := List.mem_filter.mp hp
    have role : pool.role = .constant := role_constant_of_beq hp'.2
    simpa using constant_name_ne_source src pool hp'.1 role
  have argAfter : c.frame.read { c.state with nextCell := c.state.nextCell+6 } arg =
      .ok (.bits .w64 i) := argument
  have selfBool : (c.frame.function == "at") = false := by simpa using self
  have dstType : (b.decl.ty == .int .w8 .unsigned .machine) = true := by rw [type]; rfl
  obtain ⟨ab, argBinding⟩ : ∃ ab, c.frame.binding arg = .ok ab := by
    unfold Frame.read at argument
    cases h : c.frame.binding arg with
    | error msg => simp [h,Bind.bind,Except.bind] at argument
    | ok ab => exact ⟨ab,rfl⟩
  have allocation : allocateFrame LaserFragment.fn_944 c.state =
      .ok (⟨"at", atBindings c.state.nextCell, [], LaserFragment.fn_944.results⟩,
        { c.state with nextCell := c.state.nextCell+6 }) := by rfl
  have paramBinding :
      (Frame.mk "at" (atBindings c.state.nextCell)
        [⟨"b","b",.source,a.source,a.n+64,"u8",false⟩] LaserFragment.fn_944.results).binding "i@698" =
        .ok ⟨⟨"i@698",.int .w64 .unsigned .size,"i@698"⟩,
          c.state.nextCell,c.state.nextCell⟩ := rfl
  have noCollision : (c.frame.buffers.filter (·.role == .constant)).any
      (fun p => ([⟨"b","b",.source,a.source,a.n+64,"u8",false⟩] : List Buffer).any
        (·.name == p.name)) = false := by
    apply List.any_eq_false.mpr
    intro p hp
    have ne := constant_name_ne_source src p (List.mem_filter.mp hp).1
      (role_constant_of_beq (List.mem_filter.mp hp).2)
    simpa [ne,Ne.symm ne]
  simp only [prepareCall, selfBool, ancestors, Bool.false_or, Bool.false_eq_true,
    ↓reduceIte, at_lookup, Bind.bind, Except.bind]
  have results : LaserFragment.fn_944.results = [.int .w8 .unsigned .machine] := rfl
  have params : LaserFragment.fn_944.params =
      [.buffer ⟨"b","u8",false⟩,.value "i@698"] := rfl
  simp only [results,List.length_cons,List.length_nil, Nat.reduceAdd,
    show distinct [dst] = true from by simp [distinct,List.eraseDups_cons],
    Bool.not_true,Bool.or_self,Bool.false_eq_true,beq_self_eq_true,↓reduceIte,
    List.mapM,List.mapM.loop,binding,Bind.bind,Except.bind,Pure.pure,Except.pure,
    List.zip_cons_cons,List.zip_nil_right,List.all_cons,List.all_nil,
    dstType,Bool.true_and,Bool.not_false]
  rw [allocation]
  have collisionProp : ¬ ∃ x ∈ c.frame.buffers,
      (x.role == BufferRole.constant) = true ∧ "b" = x.name := by
    rintro ⟨x,hx,hr,hn⟩
    exact constant_name_ne_source src x hx (role_constant_of_beq hr) hn.symm
  simp [params, prepareArgs, prepareArg, type,instBEqTy.beq,instBEqWidth.beq,
    instBEqSourceKind.beq, instBEqSignedness.beq,
    show (¬ ∃ x ∈ c.frame.buffers, instBEqBufferRole.beq x.role .constant = true ∧ "b" = x.name)
      from collisionProp,
    src.2, reads, overlap, argBinding, eval, argAfter, Frame.write,
    paramBinding, noCollision, atCallee, atFrame, atState,
    show distinct [dst] = true from by simp [distinct,List.eraseDups_cons],
    Ty.accepts, BEq.beq,instBEqWidth.beq,Option.toExcept, Bind.bind, Except.bind, Pure.pure, Except.pure]

private theorem at_frame_ready (c : Config) (a : EntryInput) (dst : Name) (i : BitVec 64)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    FrameReady LaserFragment.fn_944 (atCallee a c dst i) := by
  have afterFresh : ∀ cell, c.state.nextCell+6 ≤ cell → (atState c i).cells cell = none := by
    intro cell hcell
    simp [atState, State.setCell, show cell ≠ c.state.nextCell from by omega,
      fresh cell (by omega)]
  have tempFresh : ∀ j, 1 ≤ j → (atState c i).cells (c.state.nextCell+j) = none := by
    intro j hj
    simp [atState, State.setCell, show j ≠ 0 from by omega, fresh]
  refine ⟨rfl,rfl,?_,?_,?_,?_,?_,?_,afterFresh,?_⟩
  · rfl
  · simp [atCallee,atFrame,atBindings,LaserFragment.fn_944,List.zipIdx,
      List.pairwise_cons] <;> omega
  · simp [atCallee,atFrame,atBindings,LaserFragment.fn_944,List.zipIdx,
      atState,State.setCell,Ty.accepts,BEq.beq,instBEqWidth.beq,fresh] <;> omega
  · simp [atCallee,atFrame,atBindings,LaserFragment.fn_944,List.zipIdx] <;> omega
  · simp [atCallee,atFrame,atBindings,LaserFragment.fn_944,List.zipIdx,
      paramNames,Frame.read,Frame.binding,atState,State.setCell,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp [atCallee,atFrame,atBindings,LaserFragment.fn_944,List.zipIdx,
      paramNames,atState,State.setCell,fresh]
  · intro caller hc
    change caller ∈ ⟨c.frame,c.todo,[dst]⟩ :: c.callers at hc
    rcases List.mem_cons.mp hc with rfl | hc
    · exact currentRank
    · exact callerRanks caller hc

private theorem at_source (src : Source a c) : Source a (atCallee a c dst i) := by
  have unique := nodup_of_distinct src.1.2.1
  have poolsUnique : ((c.frame.buffers.filter (·.role == .constant)).map (·.name)).Nodup :=
    List.Sublist.nodup (List.Sublist.map (fun b : Buffer => b.name) List.filter_sublist) unique
  have notB : "b" ∉ (c.frame.buffers.filter (·.role == .constant)).map (·.name) := by
    intro h
    obtain ⟨b,hb,hn⟩ := List.mem_map.mp h
    have hr : b.role = .constant := role_constant_of_beq (List.mem_filter.mp hb).2
    exact constant_name_ne_source src b (List.mem_filter.mp hb).1 hr hn
  refine ⟨⟨src.1.1, ?_, ?_, ?_⟩, ?_⟩
  · apply distinct_of_nodup
    exact List.nodup_cons.mpr ⟨notB,poolsUnique⟩
  · intro b hb
    change b ∈ ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ ::
      c.frame.buffers.filter (·.role == .constant) at hb
    rcases List.mem_cons.mp hb with rfl | hb
    · exact src.1.2.2.1 _ (buffer_member src.2)
    · exact src.1.2.2.1 _ (List.mem_filter.mp hb).1
  · exact src.1.2.2.2
  · simp [atCallee,atFrame,Frame.buffer,Option.toExcept]

 theorem at_preparation (a : EntryInput) (c : Config) (dst arg : Name)
    (i : BitVec 64) (binding : c.frame.binding dst = .ok b)
    (type : b.decl.ty = .int .w8 .unsigned .machine)
    (argument : c.frame.read c.state arg = .ok (.bits .w64 i)) (src : Source a c)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    ∃ callee, prepareCall lexerS3 c [dst] "at" [.buffer "b", .value (.local arg)] = .ok callee ∧
      FrameReady LaserFragment.fn_944 callee ∧ Source a callee ∧
      Inputs callee [("i@698", .bits .w64 i)] ∧
      callee.state.mem = c.state.mem ∧ callee.state.accesses = c.state.accesses := by
  refine ⟨atCallee a c dst i,
    at_call_prepared a c dst arg i binding type argument src currentRank callerRanks,
    at_frame_ready c a dst i fresh currentRank callerRanks, at_source src, ?_, rfl, rfl⟩
  intro nv hn
  simp only [List.mem_singleton] at hn
  subst nv
  simp [atCallee,atFrame,atBindings,LaserFragment.fn_944,Frame.read,Frame.binding,
    atState,State.setCell,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

/-- Execute a prepared lookahead through the helper's pending return and restore
its real caller. No successful-execution premise is added to the call site. -/
theorem at_call_checked (a : EntryInput) (summary : at_contract a) (c : Config)
    (dst arg : Name) (site : Site) (i : BitVec 64)
    (binding : c.frame.binding dst = .ok b)
    (type : b.decl.ty = .int .w8 .unsigned .machine) (dstBound : b.cell < c.state.nextCell)
    (argument : c.frame.read c.state arg = .ok (.bits .w64 i)) (src : Source a c)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    let value := u8 (if i.toNat < a.n+64 then byteAt a c.state.mem i.toNat else 0)
    ∃ t, Checked lexerS3 a (.call [dst] "at" [.buffer "b", .value (.local arg)] site)
      c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      t.frame.read t.state dst = .ok value ∧
      t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized ∧
      c.state.nextCell+6 ≤ t.state.nextCell ∧
      (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
      (∀ cell, cell < c.state.nextCell → cell ≠ b.cell → t.state.cells cell = c.state.cells cell) ∧
      (∃ delta, t.state.accesses = delta ++ c.state.accesses ∧
        ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes → False) := by
  let entry := { atCallee a c dst i with todo := [] }
  let value := u8 (if i.toNat < a.n+64 then byteAt a c.state.mem i.toNat else 0)
  have prepared : prepareCall lexerS3 c [dst] "at" [.buffer "b", .value (.local arg)] =
      .ok { entry with todo := .stmt LaserFragment.fn_944.body :: entry.todo } :=
    at_call_prepared a c dst arg i binding type argument src currentRank callerRanks
  have entryReady : FrameReady LaserFragment.fn_944 entry :=
    at_frame_ready c a dst i fresh currentRank callerRanks
  have entrySource : Source a entry := at_source (dst := dst) (i := i) src
  have entryInputs : Inputs entry [("i@698", .bits .w64 i)] := by
    intro nv hn
    simp only [List.mem_singleton] at hn
    subst nv
    simp [entry,atCallee,atFrame,atBindings,LaserFragment.fn_944,Frame.read,Frame.binding,
      atState,State.setCell,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  let post : Assertion := fun t => t.frame = c.frame ∧ t.callers = c.callers ∧
    t.frame.read t.state dst = .ok value ∧ t.state.mem = c.state.mem ∧
    t.state.initialized = c.state.initialized ∧ c.state.nextCell+6 ≤ t.state.nextCell ∧
    (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
    (∀ cell, cell < c.state.nextCell → cell ≠ b.cell → t.state.cells cell = c.state.cells cell) ∧
    (∃ delta, t.state.accesses = delta ++ c.state.accesses ∧
      ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes → False)
  obtain ⟨resumed,checked,hpost⟩ := checked_call_summary lexerS3 a c entry
    LaserFragment.fn_944 [dst] "at" [.buffer "b", .value (.local arg)] site
    (fun t => t.frame.function = "at" ∧ Entry LaserFragment.fn_944 entry t ∧
      Source a t ∧ Inputs t [("i@698", .bits .w64 i)])
    (fun vs t => vs = [value] ∧ Effect LaserFragment.fn_944 entry t (fun _ => False))
    post prepared
    (summary entry i LaserFragment.fn_944 at_lookup)
    ⟨rfl,⟨rfl,entryReady⟩,entrySource,entryInputs⟩
    (Or.inl rfl) (immutable_refl lexerS3 a _) (by
      intro vs t es rest returned pending values
      rcases returned with ⟨rfl, effect⟩
      rcases effect with ⟨frame,callers,next,future,bytes,initialized,cells,params,accesses⟩
      let resumed : Config := ⟨t.state.setCell b.cell value,c.frame,c.todo,c.callers⟩
      have write : c.frame.write t.state dst value = .ok (t.state.setCell b.cell value) := by
        simp [Frame.write,binding,type,value,u8,Ty.accepts,BEq.beq,instBEqWidth.beq,
          Bind.bind,Except.bind,Pure.pure,Except.pure]
      have mem : t.state.mem = c.state.mem := by
        funext addr; exact (bytes addr (by simp)).1
      have init : t.state.initialized = c.state.initialized := by
        funext addr; exact (bytes addr (by simp)).2
      have stepReturn : step lexerS3 t = .next resumed := by
        simp only [step,perform,pending,performStmt,values,Bind.bind,Except.bind]
        simp [returnValues,frame,callers,entry,
          atCallee,atFrame,LaserFragment.fn_944,assignValues,Frame.write,binding,type,value,u8,Ty.accepts,
          BEq.beq,instBEqWidth.beq,resumed,Bind.bind,Except.bind,Pure.pure,Except.pure]
      refine ⟨resumed,stepReturn,Or.inl rfl,?_,rfl,rfl,rfl,rfl,?_,mem,init,next,?_,?_,?_⟩
      · simpa only [resumed,State.setCell,mem] using immutable_refl lexerS3 a c.state.mem
      · exact read_setCell_same binding
      · intro cell hcell
        change t.state.nextCell ≤ cell at hcell
        have lower : c.state.nextCell+6 ≤ t.state.nextCell := next
        have ne : cell ≠ b.cell := by omega
        simpa only [resumed,State.setCell,if_neg ne] using future cell hcell
      · intro cell old notDestination
        have beforeAllocation : cell ≠ c.state.nextCell := by omega
        have outside : ∀ binding ∈ entry.frame.bindings, binding.cell ≠ cell := by
          intro binding member
          change binding ∈ atBindings c.state.nextCell at member
          obtain ⟨⟨decl,index⟩,hm,eq⟩ := List.mem_map.mp member
          cases eq
          dsimp
          omega
        have preserved := cells cell (by change cell < c.state.nextCell+6; omega) outside
        change (t.state.setCell b.cell value).cells cell = c.state.cells cell
        simp only [State.setCell,if_neg notDestination]
        exact preserved.trans (by
          change (if cell = c.state.nextCell then some (.bits .w64 i) else c.state.cells cell) = _
          rw [if_neg beforeAllocation])
      · exact accesses)
  exact ⟨resumed,checked,hpost⟩

#print axioms at_preparation
#print axioms at_call_checked
end Validator.Showcase.FragmentV1.Lexer
