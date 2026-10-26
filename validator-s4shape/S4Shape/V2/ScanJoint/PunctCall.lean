import S4Shape.V2.ScanJoint.PunctLeaf
import Validator.Showcase.LexerCore.AtCall
import Validator.Showcase.LexerCore.LiveFrame

/-!
[inferred] The punctuation call has two copied byte arguments and no borrowed
buffer. Fresh argument slots cannot change the second caller read.
-- @ref LLP 0002.003#118-s4-the-route — reuse the frozen punct calling convention under shapeProgram; no EntryPair is constructed.
-/
namespace S4Shape.V2.ScanJoint.PunctCall
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare Hoare.CoreRules
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private def punctBindings (base : Nat) : List Binding :=
  LaserFragment.fn_951.locals.zipIdx.map fun (decl,index) => ⟨decl,base+index,base+index⟩

private def punctFrame (c : Config) : Frame :=
  ⟨"punct",punctBindings c.state.nextCell,c.frame.buffers.filter (·.role == .constant),
    LaserFragment.fn_951.results⟩

private def punctState (c : Config) (left right : BitVec 8) : State :=
  (({ c.state with nextCell := c.state.nextCell+32 }).setCell c.state.nextCell (.bits .w8 left)).setCell
    (c.state.nextCell+1) (.bits .w8 right)

private def punctCallee (c : Config) (dst : Name) (left right : BitVec 8) : Config :=
  ⟨punctState c left right,punctFrame c,[.stmt LaserFragment.fn_951.body],
    ⟨c.frame,c.todo,[dst]⟩::c.callers⟩

 theorem punct_lookup : shapeProgram.function "punct" = .ok LaserFragment.fn_951 := by
  unfold Program.function
  rw [functions_exact]
  rfl

private theorem read_fresh_cell (c : Config) (name : Name) (value : Value)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell) :
    c.frame.read (c.state.setCell c.state.nextCell value) name = c.frame.read c.state name := by
  unfold Frame.read
  cases hb : c.frame.binding name with
  | error msg => rfl
  | ok b =>
    have bound := bounds b (Hoare.CoreRules.binding_member hb)
    have ne : b.cell ≠ c.state.nextCell := by omega
    simp [Bind.bind,Except.bind,State.setCell,ne]

private theorem punct_call_prepared (c : Config) (dst arg0 arg1 : Name) (left right : BitVec 8)
    (destination : c.frame.binding dst = .ok target)
    (type : target.decl.ty = .int .w32 .unsigned .machine)
    (read0 : c.frame.read c.state arg0 = .ok (.bits .w8 left))
    (read1 : c.frame.read c.state arg1 = .ok (.bits .w8 right))
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    prepareCall shapeProgram c [dst] "punct" [.value (.local arg0),.value (.local arg1)] =
      .ok (punctCallee c dst left right) := by
  have self : (c.frame.function == "punct") = false := by
    have ne : c.frame.function ≠ "punct" := by intro eq; simp [eq,callRank] at currentRank
    simpa using ne
  have ancestors : c.callers.any (·.frame.function == "punct") = false := by
    apply List.any_eq_false.mpr
    intro caller hc
    have rank := callerRanks caller hc
    have ne : caller.frame.function ≠ "punct" := by intro eq; simp [eq,callRank] at rank
    simpa using ne
  obtain ⟨binding0,argBinding0⟩ : ∃ b, c.frame.binding arg0 = .ok b := by
    unfold Frame.read at read0
    cases h : c.frame.binding arg0 with
    | error msg => simp [h,Bind.bind,Except.bind] at read0
    | ok b => exact ⟨b,rfl⟩
  obtain ⟨binding1,argBinding1⟩ : ∃ b, c.frame.binding arg1 = .ok b := by
    unfold Frame.read at read1
    cases h : c.frame.binding arg1 with
    | error msg => simp [h,Bind.bind,Except.bind] at read1
    | ok b => exact ⟨b,rfl⟩
  have allocation : allocateFrame LaserFragment.fn_951 c.state =
      .ok (⟨"punct",punctBindings c.state.nextCell,[],LaserFragment.fn_951.results⟩,
        { c.state with nextCell := c.state.nextCell+32 }) := by
    simp [allocateFrame,LaserFragment.fn_951,distinct,List.eraseDups_cons,Ty.valid,
      punctBindings,List.zipIdx,BEq.beq,instBEqWidth.beq,instBEqSignedness.beq,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have params : LaserFragment.fn_951.params = [.value "c@5734",.value "next@5741"] := rfl
  have results : LaserFragment.fn_951.results = [.int .w32 .unsigned .machine] := rfl
  have read0After : c.frame.read { c.state with nextCell := c.state.nextCell+32 } arg0 = .ok (.bits .w8 left) := read0
  have read1After : c.frame.read
      (({ c.state with nextCell := c.state.nextCell+32 }).setCell c.state.nextCell (.bits .w8 left)) arg1 =
      .ok (.bits .w8 right) := (read_fresh_cell c arg1 (.bits .w8 left) bounds).trans read1
  have parameter0 :
      (Frame.mk "punct" (punctBindings c.state.nextCell) [] LaserFragment.fn_951.results).binding "c@5734" =
      .ok ⟨⟨"c@5734",.int .w8 .unsigned .machine,"c@5734"⟩,c.state.nextCell,c.state.nextCell⟩ := rfl
  have parameter1 :
      (Frame.mk "punct" (punctBindings c.state.nextCell) [] LaserFragment.fn_951.results).binding "next@5741" =
      .ok ⟨⟨"next@5741",.int .w8 .unsigned .machine,"next@5741"⟩,c.state.nextCell+1,c.state.nextCell+1⟩ := rfl
  have dstType : (target.decl.ty == .int .w32 .unsigned .machine) = true := by rw [type]; rfl
  simp only [prepareCall,self,ancestors,Bool.false_or,Bool.false_eq_true,↓reduceIte,
    punct_lookup,Bind.bind,Except.bind,results,List.length_cons,List.length_nil,Nat.reduceAdd,
    show distinct [dst] = true from by simp [distinct,List.eraseDups_cons],
    Bool.not_true,Bool.or_self,beq_self_eq_true,List.mapM,List.mapM.loop,destination,
    Pure.pure,Except.pure,List.zip_cons_cons,List.zip_nil_right,List.all_cons,List.all_nil,
    dstType,Bool.true_and,Bool.not_false]
  rw [allocation]
  simp [type,instBEqTy.beq,instBEqSignedness.beq,instBEqSourceKind.beq,
    params,prepareArgs,prepareArg,Showcase.FragmentV1.reads,overlap,argBinding0,argBinding1,eval,
    read0After,read1After,Frame.write,parameter0,parameter1,Ty.accepts,
    punctCallee,punctState,punctFrame,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem punct_frame_ready (c : Config) (dst : Name) (left right : BitVec 8)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    FrameReady LaserFragment.fn_951 (punctCallee c dst left right) := by
  have afterFresh : ∀ cell, c.state.nextCell+32 ≤ cell → (punctState c left right).cells cell = none := by
    intro cell lower
    simp [punctState,State.setCell,show cell ≠ c.state.nextCell+1 from by omega,
      show cell ≠ c.state.nextCell from by omega,fresh cell (by omega)]
  refine ⟨rfl,rfl,?_,?_,?_,?_,?_,?_,afterFresh,?_⟩
  · rfl
  · simp [punctCallee,punctFrame,punctBindings,LaserFragment.fn_951,List.zipIdx,
      List.pairwise_cons] <;> omega
  · simp [punctCallee,punctFrame,punctBindings,LaserFragment.fn_951,List.zipIdx,
      punctState,State.setCell,Ty.accepts,BEq.beq,instBEqWidth.beq,fresh] <;> omega
  · simp [punctCallee,punctFrame,punctBindings,LaserFragment.fn_951,List.zipIdx] <;> omega
  · simp [punctCallee,punctFrame,punctBindings,LaserFragment.fn_951,List.zipIdx,paramNames,
      Frame.read,Frame.binding,punctState,State.setCell,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp [punctCallee,punctFrame,punctBindings,LaserFragment.fn_951,List.zipIdx,
      paramNames,punctState,State.setCell,fresh]
  · intro caller hc
    change caller ∈ ⟨c.frame,c.todo,[dst]⟩ :: c.callers at hc
    rcases List.mem_cons.mp hc with rfl | hc
    · exact currentRank
    · exact callerRanks caller hc

 theorem punct_preparation (c : Config) (dst arg0 arg1 : Name) (left right : BitVec 8)
    (destination : c.frame.binding dst = .ok target)
    (type : target.decl.ty = .int .w32 .unsigned .machine)
    (read0 : c.frame.read c.state arg0 = .ok (.bits .w8 left))
    (read1 : c.frame.read c.state arg1 = .ok (.bits .w8 right))
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    ∃ callee, prepareCall shapeProgram c [dst] "punct" [.value (.local arg0),.value (.local arg1)] = .ok callee ∧
      FrameReady LaserFragment.fn_951 callee ∧
      Inputs callee [("c@5734",.bits .w8 left),("next@5741",.bits .w8 right)] ∧
      callee.state.mem = c.state.mem ∧ callee.state.accesses = c.state.accesses := by
  refine ⟨punctCallee c dst left right,
    punct_call_prepared c dst arg0 arg1 left right destination type read0 read1 bounds currentRank callerRanks,
    punct_frame_ready c dst left right fresh currentRank callerRanks,?_,rfl,rfl⟩
  intro nv hn
  simp only [List.mem_cons,List.not_mem_nil,or_false] at hn
  rcases hn with rfl | rfl
  all_goals simp [punctCallee,punctFrame,punctBindings,LaserFragment.fn_951,Frame.read,Frame.binding,
    punctState,State.setCell,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem punct_call_checked (a : EntryInput) (summary : PunctLeaf.contract a)
    (c : Config) (dst arg0 arg1 : Name) (site : Site) (left right : BitVec 8)
    (destination : c.frame.binding dst = .ok target)
    (type : target.decl.ty = .int .w32 .unsigned .machine) (dstBound : target.cell < c.state.nextCell)
    (read0 : c.frame.read c.state arg0 = .ok (.bits .w8 left))
    (read1 : c.frame.read c.state arg1 = .ok (.bits .w8 right))
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (currentRank : 0 < callRank c.frame.function)
    (callerRanks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function) :
    let code := punctCode left.toNat right.toNat
    ∃ t, Hoare.Checked shapeProgram a (.call [dst] "punct" [.value (.local arg0),.value (.local arg1)] site)
      c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      t.frame.read t.state dst = .ok (u32 code) ∧
      t.state.mem = c.state.mem ∧ t.state.initialized = c.state.initialized ∧
      c.state.nextCell+32 ≤ t.state.nextCell ∧
      (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
      (∀ cell, cell < c.state.nextCell → cell ≠ target.cell → t.state.cells cell = c.state.cells cell) ∧
      t.state.accesses = c.state.accesses ∧ code ≤ 41 ∧
      (0 < code → code ≤ 22 → right ≠ 0) := by
  let entry := { punctCallee c dst left right with todo := [] }
  let code := punctCode left.toNat right.toNat
  let value := u32 code
  have prepared : prepareCall shapeProgram c [dst] "punct" [.value (.local arg0),.value (.local arg1)] =
      .ok { entry with todo := .stmt LaserFragment.fn_951.body :: entry.todo } :=
    punct_call_prepared c dst arg0 arg1 left right destination type read0 read1 bounds currentRank callerRanks
  have entryReady : FrameReady LaserFragment.fn_951 entry :=
    punct_frame_ready c dst left right fresh currentRank callerRanks
  have entryInputs : Inputs entry [("c@5734",.bits .w8 left),("next@5741",.bits .w8 right)] := by
    intro nv hn
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hn
    rcases hn with rfl | rfl
    all_goals simp [entry,punctCallee,punctFrame,punctBindings,LaserFragment.fn_951,Frame.read,Frame.binding,
      punctState,State.setCell,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  let post : Assertion := fun t => t.frame = c.frame ∧ t.callers = c.callers ∧
    t.frame.read t.state dst = .ok value ∧ t.state.mem = c.state.mem ∧
    t.state.initialized = c.state.initialized ∧ c.state.nextCell+32 ≤ t.state.nextCell ∧
    (∀ cell, t.state.nextCell ≤ cell → t.state.cells cell = none) ∧
    (∀ cell, cell < c.state.nextCell → cell ≠ target.cell → t.state.cells cell = c.state.cells cell) ∧
    t.state.accesses = c.state.accesses ∧ code ≤ 41 ∧ (0 < code → code ≤ 22 → right ≠ 0)
  obtain ⟨resumed,checked,hpost⟩ := checked_call_summary shapeProgram a c entry LaserFragment.fn_951
    [dst] "punct" [.value (.local arg0),.value (.local arg1)] site
    (fun t => t.frame.function = "punct" ∧ Entry LaserFragment.fn_951 entry t ∧
      Inputs t [("c@5734",.bits .w8 left),("next@5741",.bits .w8 right)])
    (fun vs t => vs = [value] ∧ code ≤ 41 ∧ (0 < code → code ≤ 22 → right ≠ 0) ∧
      Effect LaserFragment.fn_951 entry t (fun _ => False) ∧ t.state.accesses = entry.state.accesses)
    post prepared (summary entry left right LaserFragment.fn_951 punct_lookup)
    ⟨rfl,⟨rfl,entryReady⟩,entryInputs⟩ (Or.inl rfl) (Hoare.immutable_refl shapeProgram a _) (by
      intro vs t es rest returned pending values
      rcases returned with ⟨rfl,codeBound,twoByte,effect,access⟩
      rcases effect with ⟨frame,callers,next,future,bytes,initialized,cells,params,trace⟩
      let resumed : Config := ⟨t.state.setCell target.cell value,c.frame,c.todo,c.callers⟩
      have write : c.frame.write t.state dst value = .ok (t.state.setCell target.cell value) := by
        simp [Frame.write,destination,type,value,u32,Ty.accepts,BEq.beq,instBEqWidth.beq,
          Bind.bind,Except.bind,Pure.pure,Except.pure]
      have mem : t.state.mem = c.state.mem := by funext addr; exact (bytes addr (by simp)).1
      have init : t.state.initialized = c.state.initialized := by funext addr; exact (bytes addr (by simp)).2
      have assigned : assignValues c.frame t.state [dst] [value] = .ok (t.state.setCell target.cell value) := by
        simp only [assignValues,write,Bind.bind,Except.bind,Pure.pure,Except.pure]
      have returnOk : returnValues { t with todo := rest } [value] = .ok (.next resumed) := by
        have arity : [value].length = t.frame.results.length := by rw [frame]; rfl
        have typed : (t.frame.results.zip [value]).all (fun (ty,v) => ty.accepts v) = true := by rw [frame]; rfl
        have h := return_frame t.frame (⟨c.frame,c.todo,[dst]⟩ : Caller) c.callers t.state
          (t.state.setCell target.cell value) rest [value] arity typed assigned
        simpa only [callers,entry,punctCallee] using h
      have returned := step_return shapeProgram { t with todo := rest } es [value] (.next resumed) values returnOk
      have stepReturn : step shapeProgram t = .next resumed := by simpa only [←pending] using returned
      refine ⟨resumed,stepReturn,Or.inl rfl,?_,rfl,rfl,rfl,rfl,?_,mem,init,next,?_,?_,access,codeBound,twoByte⟩
      · simpa only [resumed,State.setCell,mem] using Hoare.immutable_refl shapeProgram a c.state.mem
      · exact Hoare.read_setCell_same destination
      · intro cell lower
        change t.state.nextCell ≤ cell at lower
        have ne : cell ≠ target.cell := by have bound : c.state.nextCell+32 ≤ t.state.nextCell := next; omega
        simpa only [resumed,State.setCell,if_neg ne] using future cell lower
      · intro cell old notDestination
        have outside : ∀ binding ∈ entry.frame.bindings, binding.cell ≠ cell := by
          intro binding member
          change binding ∈ punctBindings c.state.nextCell at member
          obtain ⟨⟨decl,index⟩,hm,eq⟩ := List.mem_map.mp member
          cases eq
          dsimp
          omega
        have preserved := cells cell (by change cell < c.state.nextCell+32; omega) outside
        change (t.state.setCell target.cell value).cells cell = c.state.cells cell
        simp only [State.setCell,if_neg notDestination]
        exact preserved.trans (by
          change (if cell = c.state.nextCell+1 then some (.bits .w8 right) else
            if cell = c.state.nextCell then some (.bits .w8 left) else c.state.cells cell) = _
          rw [if_neg (by omega : cell ≠ c.state.nextCell+1),if_neg (by omega : cell ≠ c.state.nextCell)]))
  exact ⟨resumed,checked,hpost⟩

#print axioms punct_preparation
#print axioms punct_call_checked
end S4Shape.V2.ScanJoint.PunctCall
