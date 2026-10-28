import S6.ScanLine.TemplateCallee
import S6.ScanLine.TemplateScope
import S6.ScanLine.ReturnPair

/-!
[inferred] The real template call composes its supplied joint and checked
return. Scratch writes retain whole-byte/init agreement and every scan inout;
source argument reservations are those of the actual five-argument call.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual template call/return composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem shared_heap_effect (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (effect : Effect scanLineFn c t writes)
    (memory : t.state.mem = heap.mem) (initialized : t.state.initialized = heap.initialized) :
    SharedStateAgree scanLineFn c.frame t.state (withHeap s heap).context := by
  refine ⟨memory,initialized,?_⟩
  intro param member names inout_ name named
  obtain ⟨value,read,old⟩ := shared.2.2 param member names inout_ name named
  refine ⟨value,read,?_⟩
  have parameter : name ∈ scanLineFn.params.flatMap paramNames :=
    List.mem_flatMap.mpr ⟨param,member,by simpa only [inout_,paramNames] using named⟩
  have same := effect.2.2.2.2.2.2.2.1 name parameter (by simp)
  simpa only [effect.1] using same.trans old

theorem template_call_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope)
    (begin finish committed scratch slots : Nat) (live : LiveFrame scanLineFn c)
    (src : Source a c) (tokens : Tokens a c) (inside : begin < finish) (bound : finish ≤ a.n)
    (tail : TemplateTail a committed scratch slots) (room : finish-begin ≤ slots) (prefix_ : TokenPrefix a c committed)
    (inputs : Inputs c [(Scan.templateSite.startArgument,u64 begin),(Scan.templateSite.limitArgument,u64 finish),
      (Scan.templateSite.scratchArgument,u64 scratch)]) (header : CursorScope a s begin finish)
    (scratchRead : machineRead s.context s.loans "scratch_start" = .ok (Val.nat .size scratch))
    (tokensRead : machineRead s.context s.loans "toks" = .ok (.buffer (Simple.tokenBuffer a)))
    (free : s.context.reservations.any (fun r => r.1 == "toks") = false)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context) :
    ∃ (tag : Bool) (payload : Nat) (t : Config) (heap : State),
      Checked lexerS3 a Scan.templateStatement c .normal [] t ∧
      Effect scanLineFn c t (TokenRange a scratch (finish-begin)) ∧
      t.frame.read t.state Scan.templateSite.firstDestination = .ok (.bool tag) ∧
      t.frame.read t.state Scan.templateSite.lastDestination = .ok (u64 payload) ∧
      TemplateAnswer begin finish tag payload ∧ TokenPrefix a t committed ∧
      ExprPath fullLayouts fullProgram (.call "template_end" [.var "b",.var "i",.var "end",.var "scratch_start",.var "toks"])
        s (.optionSize (if tag then some (BitVec.ofNat 64 payload) else none)) (withHeap s heap) ∧
      SharedStateAgree scanLineFn c.frame t.state (withHeap s heap).context ∧ LiveFrame scanLineFn t ∧ Source a t ∧ Tokens a t ∧
      (∀ name, name ≠ Scan.templateSite.firstDestination → name ≠ Scan.templateSite.lastDestination →
        t.frame.read t.state name = c.frame.read c.state name) := by
  have declared0 : scanLineFn.locals.find? (·.name == Scan.templateSite.firstDestination) =
      some ⟨Scan.templateSite.firstDestination,.bool,Scan.templateSite.firstDestination⟩ := rfl
  have declared1 : scanLineFn.locals.find? (·.name == Scan.templateSite.lastDestination) =
      some ⟨Scan.templateSite.lastDestination,.int .w64 .unsigned .size,Scan.templateSite.lastDestination⟩ := rfl
  obtain ⟨target0,binding0,type0⟩ := CoreRules.binding_of_decl live.shape declared0
  obtain ⟨target1,binding1,type1⟩ := CoreRules.binding_of_decl live.shape declared1
  have different := binding_cell_ne_of_name_ne live.distinct binding0 binding1 (by decide : Scan.templateSite.firstDestination ≠ Scan.templateSite.lastDestination)
  have currentRank : 1 < callRank c.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function := by
    intro caller member
    have rank := live.callers caller member
    change 3 < callRank caller.frame.function at rank
    omega
  let callee := {templateCallee a c Scan.templateSite.firstDestination Scan.templateSite.lastDestination begin finish scratch with todo := []}
  let entry := templateEntry s a begin finish scratch
  have ready : FrameReady LaserFragment.fn_947 callee := template_ready a c _ _ begin finish scratch live.fresh currentRank ranks
  have source : Source a callee := template_source (dst0 := Scan.templateSite.firstDestination) (dst1 := Scan.templateSite.lastDestination) src tokens
  have token : Tokens a callee := template_tokens (dst0 := Scan.templateSite.firstDestination) (dst1 := Scan.templateSite.lastDestination) src tokens
  have padding : finish+1 ≤ a.n+64 := by omega
  have calleeInputs := template_inputs a c Scan.templateSite.firstDestination Scan.templateSite.lastDestination begin finish scratch
  have sourceReadable := buffer_readable (context_read_of_machine_read header.view.read)
  have tokensReadable := buffer_readable (context_read_of_machine_read tokensRead)
  have entrySource : Joint.Entry.source a entry := by
    simp [Joint.Entry.source,entry,templateEntry,calleeScope,callEntry,machineRead,Surface.Context.read,
      sourceReadable,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have entryTokens : Joint.Entry.tokens a entry := by
    simp [Joint.Entry.tokens,entry,templateEntry,calleeScope,callEntry,machineRead,Surface.Context.read,
      tokensReadable,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have contract : Joint.Entry.template_end a {callee with callers := stoppedCallers callee.callers} entry :=
    ⟨begin,finish,committed,scratch,slots,source,token,inside,bound,padding,tail,room,
      template_prefix (dst0 := Scan.templateSite.firstDestination) (dst1 := Scan.templateSite.lastDestination) prefix_,calleeInputs,
      entrySource,entryTokens,rfl,rfl,rfl,free,(by intro name member; rfl),shared.1,shared.2.1⟩
  obtain ⟨tag,payload,stopped,final,body,calleeFrame,calleeEffect,answer,afterPrefix,sourceBody,calleeShared,sourceHeap⟩ :=
    template_callee_spec callees a callee entry begin finish committed scratch slots ready source token inside bound padding tail room
      (template_prefix (dst0 := Scan.templateSite.firstDestination) (dst1 := Scan.templateSite.lastDestination) prefix_) calleeInputs contract
  let last := {stopped with callers := callee.callers}
  let resumed := pairReturned c last target0 target1 tag payload
  have results : last.frame.results = [.bool,.int .w64 .unsigned .size] := by rw [calleeFrame]; rfl
  have returnStep : step lexerS3 last = .next resumed :=
    pair_return_step body results rfl binding0 binding1 (by rw [type0]) (by rw [type1])
  have prepared : prepareCall lexerS3 c [Scan.templateSite.firstDestination,Scan.templateSite.lastDestination] "template_end"
      [.buffer "b",.value (.local Scan.templateSite.startArgument),.value (.local Scan.templateSite.limitArgument),
        .value (.local Scan.templateSite.scratchArgument),.buffer "toks"] = .ok {callee with todo := [.stmt LaserFragment.fn_947.body]} :=
    template_call_prepared a c _ _ _ _ _ begin finish scratch binding0 binding1 (by decide) (by rw [type0]) (by rw [type1])
      (inputs (Scan.templateSite.startArgument,u64 begin) (by simp))
      (inputs (Scan.templateSite.limitArgument,u64 finish) (by simp))
      (inputs (Scan.templateSite.scratchArgument,u64 scratch) (by simp)) src tokens (fun b hb => (live.bounds b hb).1) currentRank ranks
  have checked : Checked lexerS3 a Scan.templateStatement c .normal [] resumed :=
    call_body_checked prepared rfl rfl body returnStep rfl rfl rfl rfl
  have oldCells : ∀ cell, cell < c.state.nextCell → last.state.cells cell = c.state.cells cell := by
    intro cell old
    have outside : ∀ b ∈ callee.frame.bindings, b.cell ≠ cell := by
      intro b member
      have lower := (CoreRules.shifted_bounds LaserFragment.fn_947.locals c.state.nextCell b member).2.2
      omega
    have same := calleeEffect.2.2.2.2.2.2.1 cell (by change cell < c.state.nextCell+112; omega) outside
    exact same.trans (by
      change (if cell = c.state.nextCell+2 then some (u64 scratch) else if cell = c.state.nextCell+1 then some (u64 finish) else
        if cell = c.state.nextCell then some (u64 begin) else c.state.cells cell) = _
      rw [if_neg (by omega : cell ≠ c.state.nextCell+2),if_neg (by omega : cell ≠ c.state.nextCell+1),if_neg (by omega : cell ≠ c.state.nextCell)])
  have reads : ∀ name, name ≠ Scan.templateSite.firstDestination → name ≠ Scan.templateSite.lastDestination →
      resumed.frame.read resumed.state name = c.frame.read c.state name := by
    intro name ne0 ne1
    apply read_preserved_except_two (t := resumed) (name := name) live.distinct (fun b hb => (live.bounds b hb).1) binding0 binding1 rfl
    · intro cell old not0 not1
      change (if cell = target1.cell then _ else if cell = target0.cell then _ else _) = _
      rw [if_neg not1,if_neg not0]
      exact oldCells cell old
    · exact ne0
    · exact ne1
  have grows : c.state.nextCell ≤ resumed.state.nextCell := by have := calleeEffect.2.2.1; change c.state.nextCell+112 ≤ last.state.nextCell at this; change c.state.nextCell ≤ last.state.nextCell; omega
  have fresh : ∀ cell, resumed.state.nextCell ≤ cell → resumed.state.cells cell = none := by
    intro cell lower
    have b0 := (live.bounds target0 (CoreRules.binding_member binding0)).1
    have b1 := (live.bounds target1 (CoreRules.binding_member binding1)).1
    change last.state.nextCell ≤ cell at lower
    have oldNext : c.state.nextCell ≤ last.state.nextCell := grows
    change (if cell = target1.cell then _ else if cell = target0.cell then _ else _) = none
    rw [if_neg (by omega : cell ≠ target1.cell),if_neg (by omega : cell ≠ target0.cell)]
    exact calleeEffect.2.2.2.1 cell lower
  have effect : Effect scanLineFn c resumed (TokenRange a scratch (finish-begin)) := by
    refine ⟨rfl,rfl,grows,fresh,calleeEffect.2.2.2.2.1,calleeEffect.2.2.2.2.2.1,?_,?_,calleeEffect.2.2.2.2.2.2.2.2⟩
    · intro cell old outside
      change (if cell = target1.cell then _ else if cell = target0.cell then _ else _) = _
      rw [if_neg (outside target1 (CoreRules.binding_member binding1)).symm,if_neg (outside target0 (CoreRules.binding_member binding0)).symm]
      exact oldCells cell old
    · intro name member _
      apply reads name
      all_goals
        rw [Scan.scan_readonly] at member
        simp only [Scan.scanReadonly,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  have arguments := template_arguments header.view.read header.cursor header.limit scratchRead tokensRead free
  have copy : copyOut s.context final.context [] = .ok (withHeap s final.context.heap).context := rfl
  have sourceCall := ExprPath.call (fn := templateEnd) rfl arguments sourceBody copy
  have finalShared : SharedStateAgree scanLineFn c.frame resumed.state (withHeap s final.context.heap).context :=
    shared_heap_effect shared effect calleeShared.1 calleeShared.2.1
  have initialized : ∀ addr, c.state.initialized addr = true → resumed.state.initialized addr = true := effect.2.2.2.2.2.1
  exact ⟨tag,payload,resumed,final.context.heap,checked,effect,pair_read_first binding0 different,pair_read_last binding1,answer,afterPrefix,
    sourceCall,finalShared,live.after rfl rfl grows fresh,source_of_immutable src rfl initialized checked.immutable,
    tokens_of_immutable tokens rfl initialized checked.immutable,reads⟩

#print axioms template_call_joint
end S6.ScanLine
