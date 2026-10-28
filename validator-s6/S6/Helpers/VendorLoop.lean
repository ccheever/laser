import S6.Helpers.VendorModel

/-!
[inferred] A finite vendor whitespace scan from checked headers, preparation and increments.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — total loop with real rank checks.
-/
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {start limit finish cursor : Nat} {c : Config}

private theorem todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) :
    {c with todo := todo} = c := by cases c; simp_all

def VendorHistoryHeader (a : EntryInput) (snapshot : Mem) (start limit finish : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor previous, VendorFrame a start limit finish c cursor ∧ finish ≤ cursor ∧ cursor ≤ limit ∧
    c.todo = .loopHead vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode previous :: tail ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ limit-cursor < old) ∧
    c.state.mem = snapshot ∧ Surface.Prefix (fun i => vendorAdmit a snapshot i limit) finish cursor

def VendorHistoryDone (a : EntryInput) (snapshot : Mem) (start limit finish : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor, c.todo = tail ∧ VendorFrame a start limit finish c cursor ∧ finish ≤ cursor ∧ cursor ≤ limit ∧
    vendorAdmit a c.state.mem cursor limit = false ∧
    c.state.mem = snapshot ∧ Surface.Prefix (fun i => vendorAdmit a snapshot i limit) finish cursor

 theorem vendor_history_progress (a : EntryInput) (snapshot : Mem) (start limit finish : Nat) (tail : List Task)
    (hlimit : limit ≤ a.n) (c : Config) (header : VendorHistoryHeader a snapshot start limit finish tail c) :
    (∃ t, AllocReadPath lexerS3 a ["start@3890","limit@3903"] c t ∧ VendorHistoryDone a snapshot start limit finish tail t) ∨
    ∃ t, AllocReadPath lexerS3 a ["start@3890","limit@3903"] c t ∧
      VendorHistoryHeader a snapshot start limit finish tail t ∧ limit-vendorCurrent t < limit-vendorCurrent c := by
  obtain ⟨cursor,previous,facts,hfinish,hcursor,htodo,hprevious,hmem,history⟩ := header
  have hn : a.n ≤ 16777214 := facts.source.1.1.1
  let prepBase := {c with todo := .loopTest vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode previous :: tail}
  have hhead := step_loopHead (prep := vendorPrepCode) (cond := vendorCondCode)
    (body := vendorBodyCode) (previous := previous) lexerS3 {c with todo := tail}
    (vendor_invariants facts hcursor hlimit)
  change step lexerS3 {c with todo := .loopHead vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode previous :: tail} =
    .next {prepBase with todo := .stmt vendorPrepCode :: prepBase.todo} at hhead
  rw [todo_eta htodo] at hhead
  have headPath := AllocReadPath.todoStep lexerS3 a ["start@3890","limit@3903"] c hhead
  obtain ⟨env,hprepExec,hcondRead,hcursorRead,hfinishRead⟩ := vendor_prep a c.state.mem start limit finish cursor hn hcursor hlimit
  obtain ⟨middle,hprep,hframe,heffect,hagree,_⟩ := vendor_exec_sound (arg := "$callArgument198") (dst := "$callResult199") (site := ⟨"scan.lsr",138,29,[]⟩) prepBase facts.shape facts.distinct facts.source facts.live
    (agrees_of_inputs facts.inputs) hprepExec
  have prefix_ := headPath.trans (hprep.allocReadPath hframe heffect)
  have middleFacts := vendor_frame_of_alloc facts hframe (checked_callers (c := prepBase) hprep) heffect (hagree _ _ hcursorRead) (hagree _ _ hfinishRead)
  have hm : middle.state.mem = c.state.mem := heffect.memory
  have hmiddle : middle.todo = .loopTest vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode previous :: tail := by
    cases hprep.segment with
    | normal path rest scope => exact rest
  have test : evalBool middle.frame middle.state vendorCondCode = .ok (vendorAdmit a middle.state.mem cursor limit) := by
    change (middle.frame.read middle.state "$shortCircuitResult225" >>= Value.asBool) = _
    rw [hagree _ _ hcondRead]
    simp only [Bind.bind,Except.bind,Value.asBool,hm]
    rfl
  by_cases positive : vendorAdmit a middle.state.mem cursor limit = true
  · have gap : cursor < limit := by
      have pos := positive
      simp only [vendorAdmit,Bool.and_eq_true,decide_eq_true_eq] at pos
      exact pos.1
    have htest : evalBool middle.frame middle.state vendorCondCode = .ok true := by simpa [positive] using test
    let measure := limit-cursor
    let bodyBase := {middle with todo := .loopNext vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode [measure] :: tail}
    have htestStep := step_loopTest_true (prep := vendorPrepCode) (cond := vendorCondCode)
      (body := vendorBodyCode) (previous := previous) lexerS3 {middle with todo := tail} measure htest
      (by rfl) (vendor_rankchecks middleFacts hcursor hlimit) (by rfl)
      (vendor_rank_sign middle.frame) (vendor_rank_value middleFacts hcursor hlimit)
      (by dsimp [measure]; omega) hprevious
    change step lexerS3 {middle with todo := .loopTest vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode previous :: tail} =
      .next {bodyBase with todo := .stmt vendorBodyCode :: bodyBase.todo} at htestStep
    rw [todo_eta hmiddle] at htestStep
    have testPath := AllocReadPath.todoStep lexerS3 a ["start@3890","limit@3903"] middle htestStep
    obtain ⟨last,hbody,hlastFrame,hlastEffect,hlastAgree,_⟩ := vendor_exec_sound (arg := "$callArgument198") (dst := "$callResult199") (site := ⟨"scan.lsr",138,29,[]⟩) bodyBase
      middleFacts.shape middleFacts.distinct middleFacts.source middleFacts.live (agrees_of_inputs middleFacts.inputs)
      (vendor_body_exec a middle.state.mem start limit finish cursor hn gap hlimit)
    have bodyPath := hbody.allocReadPath hlastFrame hlastEffect
    have lastFacts := vendor_frame_of_alloc middleFacts hlastFrame (checked_callers (c := bodyBase) hbody) hlastEffect
      (hlastAgree _ _ (vendor_body_cursor start limit finish cursor))
      (hlastAgree _ _ (vendor_body_finish start limit finish cursor))
    have hlast : last.todo = .loopNext vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode [measure] :: tail := by
      cases hbody.segment with
      | normal path rest scope => exact rest
    have hnext := step_loopNext (prep := vendorPrepCode) (cond := vendorCondCode) (ann := vendorAnnCode)
      (body := vendorBodyCode) (rank := [measure]) lexerS3 {last with todo := tail}
    change step lexerS3 {last with todo := .loopNext vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode [measure] :: tail} =
      .next {last with todo := .loopHead vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode (some [measure]) :: tail} at hnext
    rw [todo_eta hlast] at hnext
    have nextPath := AllocReadPath.todoStep lexerS3 a ["start@3890","limit@3903"] last hnext
    let nextConfig := {last with todo := .loopHead vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode (some [measure]) :: tail}
    refine Or.inr ⟨nextConfig,prefix_.trans (testPath.trans (bodyPath.trans nextPath)),?_,?_⟩
    · exact ⟨cursor+1,some [measure],lastFacts,by omega,by omega,rfl,Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩,hlastEffect.memory.trans (hm.trans hmem),
        .snoc history (by simpa only [hm,hmem] using positive)⟩
    · change limit-vendorCurrent last < limit-vendorCurrent c
      rw [vendor_current lastFacts (by omega) hlimit,vendor_current facts hcursor hlimit]
      omega
  · have stop : vendorAdmit a middle.state.mem cursor limit = false := by
      cases h : vendorAdmit a middle.state.mem cursor limit <;> simp_all
    have htest : evalBool middle.frame middle.state vendorCondCode = .ok false := by simpa [stop] using test
    have hfalse := step_loopTest_false (prep := vendorPrepCode) (ann := vendorAnnCode)
      (body := vendorBodyCode) (previous := previous) lexerS3 {middle with todo := tail} htest
    change step lexerS3 {middle with todo := .loopTest vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode previous :: tail} =
      .next {middle with todo := tail} at hfalse
    rw [todo_eta hmiddle] at hfalse
    have falsePath := AllocReadPath.todoStep lexerS3 a ["start@3890","limit@3903"] middle hfalse
    exact Or.inl ⟨{middle with todo := tail},prefix_.trans falsePath,cursor,rfl,middleFacts,hfinish,hcursor,stop,hm.trans hmem,history⟩

 theorem vendor_loop_history (c : Config) (facts : VendorFrame a start limit finish c finish) (hs : finish ≤ limit) (hl : limit ≤ a.n) :
    ∃ t result, Checked lexerS3 a vendorLoopCode c .normal [] t ∧ t.frame = c.frame ∧
      AllocReadEffect ["start@3890","limit@3903"] c.frame c.state t.state ∧
      VendorFrame a start limit finish t result ∧ finish ≤ result ∧ result ≤ limit ∧
      vendorAdmit a c.state.mem result limit = false ∧
      Surface.Prefix (fun i => vendorAdmit a c.state.mem i limit) finish result := by
  let snapshot := c.state.mem
  let initial := {c with todo := .loopHead vendorPrepCode vendorCondCode vendorAnnCode vendorBodyCode none :: c.todo}
  have hinv : VendorHistoryHeader a snapshot start limit finish c.todo initial := ⟨finish,none,facts,Nat.le_refl _,hs,rfl,Or.inl rfl,rfl,.refl⟩
  obtain ⟨t,path,result,rest,facts',hlo,hhi,stop,_,history⟩ := AllocReadPath.by_rank lexerS3 a ["start@3890","limit@3903"]
    (VendorHistoryHeader a snapshot start limit finish c.todo) (fun t => limit-vendorCurrent t)
    (VendorHistoryDone a snapshot start limit finish c.todo) (vendor_history_progress a snapshot start limit finish c.todo hl) initial hinv
  obtain ⟨n,hp,hsafe,hm,hf,hc,he⟩ := path
  exact ⟨t,result,checked_while_from_alloc_path lexerS3 a c vendorCondCode ⟨n,hp,hsafe,hm,hf,hc,he⟩ rest,
    hf,he,facts',hlo,hhi,by simpa only [he.memory] using stop,history⟩

#print axioms vendor_loop_history
end S6.Pilot

#print axioms S6.Pilot.todo_eta
