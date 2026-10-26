import S4Shape.Callee.At
import S4Shape.V2.IdentAtCall

-- @ref LLP 0002.003#118-s4-the-route — lift the existing exact lookahead call under an arbitrary surrounding program.
namespace S4Shape.Callee.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open S4Shape.V2.IdentProof
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c : Config} {i : BitVec 64} {readonly : List Name}

private theorem at_summary_compatible (q : Program) (interface : SameInterface q)
    (lookup : q.function "at" = .ok LaserFragment.fn_944) (a : EntryInput) :
    ∀ (before : Config) (i : BitVec 64),
      FunctionSummary q a "at"
        (fun c => Entry LaserFragment.fn_944 before c ∧ VSource a c ∧
          Inputs c [("i@698",.bits .w64 i)])
        (returns fun vs t => vs = [u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0)] ∧
          Effect LaserFragment.fn_944 before t (fun _ => False)) := by
  intro before i fn found d admitted
  rcases admitted with ⟨name,entry,source,inputs⟩
  have sourceQ : SourceView q a d := by
    refine ⟨?_,source.2⟩
    rw [interface.contract,← V2.input_contract_eq]
    exact source.1
  exact at_summary interface lookup a before i fn found d ⟨name,entry,sourceQ,inputs⟩

private theorem at_prepare (q : Program) (lookup : q.function "at" = .ok LaserFragment.fn_944)
    (source : VSource a c) (names : distinct (c.frame.buffers.map (·.name)) = true)
    (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function)
    (arg dst : Name) (ba bd : Binding)
    (harg : c.frame.binding arg = .ok ba) (hread : c.frame.read c.state arg = .ok (.bits .w64 i))
    (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = .int .w8 .unsigned .machine) :
    prepareCall q c [dst] "at"
      [.buffer "b",.value (.binary .add .unsigned (.local arg) (.lit (.bits .w64 1)))] =
      .ok {atCallee a c dst (i+1) with todo := [.stmt LaserFragment.fn_944.body]} := by
  have calls : q.function "at" = V2.shapeProgram.function "at" := lookup.trans V2.IdentProof.at_lookup.symm
  have same : prepareCall q c [dst] "at"
      [.buffer "b",.value (.binary .add .unsigned (.local arg) (.lit (.bits .w64 1)))] =
      prepareCall V2.shapeProgram c [dst] "at"
      [.buffer "b",.value (.binary .add .unsigned (.local arg) (.lit (.bits .w64 1)))] := by
    simp only [prepareCall,calls]
  rw [same]
  exact V2.IdentProof.at_prepare_next source names rank ranks arg dst ba bd harg hread hdst htype

theorem call_at_next (q : Program) (interface : SameInterface q)
    (lookup : q.function "at" = .ok LaserFragment.fn_944) (source : VSource a c) (names : distinct (c.frame.buffers.map (·.name)) = true) (distinct : CellDistinct c.frame)
    (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (arg dst : Name) (ba bd : Binding) (site : Site)
    (harg : c.frame.binding arg = .ok ba) (hread : c.frame.read c.state arg = .ok (.bits .w64 i))
    (hdst : c.frame.binding dst = .ok bd) (htype : bd.decl.ty = .int .w8 .unsigned .machine)
    (unprotected : dst ∉ readonly) :
    ∃ t, Checked q a (.call [dst] "at" [.buffer "b",.value (.binary .add .unsigned (.local arg) (.lit (.bits .w64 1)))] site) c .normal [] t ∧
      t.frame = c.frame ∧ AllocReadEffect readonly c.frame c.state t.state ∧
      c.frame.read t.state dst = .ok (u8 (if (i+(1 : BitVec 64)).toNat < a.n+64 then byteAt a c.state.mem (i+(1 : BitVec 64)).toNat else 0)) ∧
      (∀ name, name ≠ dst → c.frame.read t.state name = c.frame.read c.state name) := by
  let callee := atCallee a c dst (i+(1 : BitVec 64))
  let value := u8 (if (i+(1 : BitVec 64)).toNat < a.n+64 then byteAt a c.state.mem (i+(1 : BitVec 64)).toNat else 0)
  let post : Assertion := fun resumed => ∃ last,
    Effect LaserFragment.fn_944 callee last (fun _ => False) ∧
    resumed = {state := last.state.setCell bd.cell value,frame := c.frame,todo := c.todo,callers := c.callers}
  have summary := with_pending_return
    (at_summary_compatible q interface lookup a callee (i+(1 : BitVec 64)) LaserFragment.fn_944 lookup)
  have admitted : callee.frame.function = "at" ∧ Entry LaserFragment.fn_944 callee callee ∧
      VSource a callee ∧ Inputs callee [("i@698",.bits .w64 (i+(1 : BitVec 64)))] :=
    ⟨rfl,⟨rfl,at_ready fresh rank ranks⟩,v_at_source source,at_inputs a c dst (i+(1 : BitVec 64))⟩
  obtain ⟨n,resumed,path,safe,immutable,hpost⟩ := call_summary_rule q a c callee
    LaserFragment.fn_944 [dst] "at" [.buffer "b",.value (.binary .add .unsigned (.local arg) (.lit (.bits .w64 1)))] site _ _ post
    (at_prepare q lookup source names rank ranks arg dst ba bd harg hread hdst htype)
    summary admitted (Or.inl rfl) (immutable_refl _ _ _) (by
      intro vs last hlast
      rcases hlast with ⟨⟨rfl,effect⟩,pending⟩
      let resumed : Config :=
        {state := last.state.setCell bd.cell value,frame := c.frame,todo := c.todo,callers := c.callers}
      have ret : returnValues last [value] = .ok (.next resumed) := by
        simp [returnValues,effect.1,effect.2.1,callee,atCallee,atFrame,value,u8,
          assignValues,Frame.write,hdst,htype,Ty.accepts,
          show (Width.w8 == Width.w8) = true from rfl,
          Bind.bind,Except.bind,Pure.pure,Except.pure,resumed]
      exact ⟨resumed,step_pending_return pending ret,Or.inl rfl,
        immutable_refl _ _ _,last,effect,rfl⟩)
  obtain ⟨last,effect,rfl⟩ := hpost
  have cells : ∀ cell, cell < c.state.nextCell → last.state.cells cell = c.state.cells cell := by
    intro cell hc
    have outside : ∀ b ∈ callee.frame.bindings, b.cell ≠ cell := by
      intro b hb
      simp only [callee,atCallee,atFrame,List.mem_cons,List.mem_nil_iff,or_false] at hb
      rcases hb with rfl | rfl | rfl | rfl | rfl | rfl <;> dsimp <;> omega
    rw [effect.2.2.2.2.2.2.1 cell (by change cell < c.state.nextCell+6; omega) outside]
    simp [callee,atCallee,State.setCell,show cell ≠ c.state.nextCell from by omega]
  have reads : ∀ name, c.frame.read last.state name = c.frame.read c.state name :=
    read_old_cells bounds cells
  have allOther : ∀ name, name ≠ dst →
      c.frame.read (last.state.setCell bd.cell value) name = c.frame.read c.state name := by
    intro name hn
    exact (read_setCell_other distinct hdst hn).trans (reads name)
  have mem : last.state.mem = c.state.mem := by
    funext addr
    exact (effect.2.2.2.2.1 addr (by simp)).1
  have init : last.state.initialized = c.state.initialized := by
    funext addr
    exact (effect.2.2.2.2.1 addr (by simp)).2
  have grows : c.state.nextCell ≤ last.state.nextCell :=
    Nat.le_trans (by change c.state.nextCell ≤ c.state.nextCell+6; omega) effect.2.2.1
  refine ⟨_,⟨n,.normal path rfl rfl,safe,immutable⟩,rfl,?_,read_setCell_same hdst,allOther⟩
  refine ⟨grows,mem,init,?_,?_,?_,?_⟩
  · intro cell hc ho
    have ne := (ho bd (binding_member hdst)).symm
    simp only [State.setCell,ne,↓reduceIte]
    exact cells cell hc
  · intro name hn
    exact allOther name (by intro he; subst name; exact unprotected hn)
  · intro _ _ cell hc
    change last.state.nextCell ≤ cell at hc
    have hb : bd.cell < last.state.nextCell := Nat.lt_of_lt_of_le (bounds bd (binding_member hdst)) grows
    simp only [State.setCell]
    rw [ite_eq_right (by omega)]
    exact effect.2.2.2.1 cell hc
  · obtain ⟨delta,hd,hr⟩ := effect.2.2.2.2.2.2.2.2
    refine ⟨delta,hd,?_⟩
    intro e he hw
    by_cases hn : e.bytes = 0
    · exact hn
    · exact False.elim (hr e he hw 0 (by omega))



#print axioms call_at_next
end S4Shape.Callee.IdentProof
