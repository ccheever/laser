import S6.SurfaceControl

/-!
[inferred] A finite identifier scan from checked headers, preparation and increments.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — total loop with real rank checks.
-/
namespace S6.Pilot.IR
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Validator.Showcase.FragmentV1.Lexer.Scanners
open S6.Surface
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {start limit cursor : Nat} {c : Config}

private theorem todo_eta {c : Config} {todo : List Task} (h : c.todo = todo) :
    {c with todo := todo} = c := by cases c; simp_all

def identCurrent (c : Config) : Nat :=
  match c.frame.read c.state "i@857" with
  | .ok (.bits .w64 v) => v.toNat
  | _ => 0

 theorem ident_current (h : IdentFrame a start limit c cursor) (hc : cursor ≤ limit) (hl : limit ≤ a.n) :
    identCurrent c = cursor := by
  have hn : a.n ≤ 16777214 := h.source.1.1.1
  simp only [identCurrent,ident_input_cursor h.inputs,u64]
  exact Nat.mod_eq_of_lt (by omega)

def PilotHeader (a : EntryInput) (m : Mem) (start limit : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor previous, IdentFrame a start limit c cursor ∧ start ≤ cursor ∧ cursor ≤ limit ∧
    c.todo = .loopHead identPrepCode identCondCode identAnnCode identBodyCode previous :: tail ∧
    (previous = none ∨ ∃ old, previous = some [old] ∧ limit-cursor < old) ∧
    c.state.mem = m ∧ Prefix (fun i => identAdmit a m i limit) start cursor

def PilotDone (a : EntryInput) (m : Mem) (start limit : Nat) (tail : List Task) (c : Config) : Prop :=
  ∃ cursor, c.todo = tail ∧ IdentFrame a start limit c cursor ∧ start ≤ cursor ∧ cursor ≤ limit ∧
    identAdmit a c.state.mem cursor limit = false ∧ c.state.mem = m ∧
    Prefix (fun i => identAdmit a m i limit) start cursor

 theorem pilot_header_progress (a : EntryInput) (m : Mem) (start limit : Nat) (tail : List Task)
    (hlimit : limit ≤ a.n) (c : Config) (header : PilotHeader a m start limit tail c) :
    (∃ t, AllocReadPath lexerS3 a ["start@811","limit@824"] c t ∧ PilotDone a m start limit tail t) ∨
    ∃ t, AllocReadPath lexerS3 a ["start@811","limit@824"] c t ∧
      PilotHeader a m start limit tail t ∧ limit-identCurrent t < limit-identCurrent c := by
  obtain ⟨cursor,previous,facts,hstart,hcursor,htodo,hprevious,hmem,hprefix⟩ := header
  have hn : a.n ≤ 16777214 := facts.source.1.1.1
  let prepBase := {c with todo := .loopTest identPrepCode identCondCode identAnnCode identBodyCode previous :: tail}
  have hhead := step_loopHead (prep := identPrepCode) (cond := identCondCode)
    (body := identBodyCode) (previous := previous) lexerS3 {c with todo := tail}
    (ident_invariants facts hcursor hlimit)
  change step lexerS3 {c with todo := .loopHead identPrepCode identCondCode identAnnCode identBodyCode previous :: tail} =
    .next {prepBase with todo := .stmt identPrepCode :: prepBase.todo} at hhead
  rw [todo_eta htodo] at hhead
  have headPath := AllocReadPath.todoStep lexerS3 a ["start@811","limit@824"] c hhead
  obtain ⟨env,hprepExec,hcondRead,hcursorRead⟩ := ident_prep a c.state.mem start limit cursor hn hcursor hlimit
  obtain ⟨middle,hprep,hframe,heffect,hagree,_⟩ := ident_exec_sound prepBase facts.shape facts.distinct facts.source facts.live
    (agrees_of_inputs facts.inputs) hprepExec
  have prefix_ := headPath.trans (hprep.allocReadPath hframe heffect)
  have middleFacts := ident_frame_of_alloc facts hframe (checked_callers (c := prepBase) hprep) heffect (hagree _ _ hcursorRead)
  have hm : middle.state.mem = c.state.mem := heffect.memory
  have hmiddle : middle.todo = .loopTest identPrepCode identCondCode identAnnCode identBodyCode previous :: tail := by
    cases hprep.segment with
    | normal path rest scope => exact rest
  have test : evalBool middle.frame middle.state identCondCode = .ok (identAdmit a middle.state.mem cursor limit) := by
    change (middle.frame.read middle.state "$shortCircuitResult4" >>= Value.asBool) = _
    rw [hagree _ _ hcondRead]
    simp only [Bind.bind,Except.bind,Value.asBool,hm]
    rfl
  by_cases positive : identAdmit a middle.state.mem cursor limit = true
  · have gap : cursor < limit := by
      have pos := positive
      simp only [identAdmit,Bool.and_eq_true,decide_eq_true_eq] at pos
      exact pos.1
    have htest : evalBool middle.frame middle.state identCondCode = .ok true := by simpa [positive] using test
    let measure := limit-cursor
    let bodyBase := {middle with todo := .loopNext identPrepCode identCondCode identAnnCode identBodyCode [measure] :: tail}
    have htestStep := step_loopTest_true (prep := identPrepCode) (cond := identCondCode)
      (body := identBodyCode) (previous := previous) lexerS3 {middle with todo := tail} measure htest
      (by rfl) (ident_rankchecks middleFacts hcursor hlimit) (by rfl)
      (ident_rank_sign middle.frame) (ident_rank_value middleFacts hcursor hlimit)
      (by dsimp [measure]; omega) hprevious
    change step lexerS3 {middle with todo := .loopTest identPrepCode identCondCode identAnnCode identBodyCode previous :: tail} =
      .next {bodyBase with todo := .stmt identBodyCode :: bodyBase.todo} at htestStep
    rw [todo_eta hmiddle] at htestStep
    have testPath := AllocReadPath.todoStep lexerS3 a ["start@811","limit@824"] middle htestStep
    obtain ⟨last,hbody,hlastFrame,hlastEffect,hlastAgree,_⟩ := ident_exec_sound bodyBase
      middleFacts.shape middleFacts.distinct middleFacts.source middleFacts.live (agrees_of_inputs middleFacts.inputs)
      (ident_body_exec a middle.state.mem start limit cursor hn gap hlimit)
    have bodyPath := hbody.allocReadPath hlastFrame hlastEffect
    have lastFacts := ident_frame_of_alloc middleFacts hlastFrame (checked_callers (c := bodyBase) hbody) hlastEffect
      (hlastAgree _ _ (ident_body_cursor start limit cursor))
    have hlast : last.todo = .loopNext identPrepCode identCondCode identAnnCode identBodyCode [measure] :: tail := by
      cases hbody.segment with
      | normal path rest scope => exact rest
    have hnext := step_loopNext (prep := identPrepCode) (cond := identCondCode) (ann := identAnnCode)
      (body := identBodyCode) (rank := [measure]) lexerS3 {last with todo := tail}
    change step lexerS3 {last with todo := .loopNext identPrepCode identCondCode identAnnCode identBodyCode [measure] :: tail} =
      .next {last with todo := .loopHead identPrepCode identCondCode identAnnCode identBodyCode (some [measure]) :: tail} at hnext
    rw [todo_eta hlast] at hnext
    have nextPath := AllocReadPath.todoStep lexerS3 a ["start@811","limit@824"] last hnext
    let nextConfig := {last with todo := .loopHead identPrepCode identCondCode identAnnCode identBodyCode (some [measure]) :: tail}
    refine Or.inr ⟨nextConfig,prefix_.trans (testPath.trans (bodyPath.trans nextPath)),?_,?_⟩
    · exact ⟨cursor+1,some [measure],lastFacts,by omega,by omega,rfl,Or.inr ⟨measure,rfl,by dsimp [measure]; omega⟩,
        hlastEffect.memory.trans (hm.trans hmem),
        .snoc hprefix (by simpa only [hm,hmem] using positive)⟩
    · change limit-identCurrent last < limit-identCurrent c
      rw [ident_current lastFacts (by omega) hlimit,ident_current facts hcursor hlimit]
      omega
  · have stop : identAdmit a middle.state.mem cursor limit = false := by
      cases h : identAdmit a middle.state.mem cursor limit <;> simp_all
    have htest : evalBool middle.frame middle.state identCondCode = .ok false := by simpa [stop] using test
    have hfalse := step_loopTest_false (prep := identPrepCode) (ann := identAnnCode)
      (body := identBodyCode) (previous := previous) lexerS3 {middle with todo := tail} htest
    change step lexerS3 {middle with todo := .loopTest identPrepCode identCondCode identAnnCode identBodyCode previous :: tail} =
      .next {middle with todo := tail} at hfalse
    rw [todo_eta hmiddle] at hfalse
    have falsePath := AllocReadPath.todoStep lexerS3 a ["start@811","limit@824"] middle hfalse
    exact Or.inl ⟨{middle with todo := tail},prefix_.trans falsePath,cursor,rfl,middleFacts,hstart,hcursor,stop,hm.trans hmem,hprefix⟩

 theorem pilot_loop (c : Config) (facts : IdentFrame a start limit c start) (hs : start ≤ limit) (hl : limit ≤ a.n) :
    ∃ t result, Checked lexerS3 a identLoopCode c .normal [] t ∧ t.frame = c.frame ∧
      AllocReadEffect ["start@811","limit@824"] c.frame c.state t.state ∧
      IdentFrame a start limit t result ∧ start ≤ result ∧ result ≤ limit ∧
      identAdmit a c.state.mem result limit = false ∧
      Prefix (fun i => identAdmit a c.state.mem i limit) start result := by
  let m := c.state.mem
  let initial := {c with todo := .loopHead identPrepCode identCondCode identAnnCode identBodyCode none :: c.todo}
  have hinv : PilotHeader a m start limit c.todo initial := ⟨start,none,facts,Nat.le_refl _,hs,rfl,Or.inl rfl,rfl,.refl⟩
  obtain ⟨t,path,result,rest,facts',hlo,hhi,stop,_,history⟩ := AllocReadPath.by_rank lexerS3 a ["start@811","limit@824"]
    (PilotHeader a m start limit c.todo) (fun t => limit-identCurrent t)
    (PilotDone a m start limit c.todo) (pilot_header_progress a m start limit c.todo hl) initial hinv
  obtain ⟨n,hp,hsafe,hm,hf,hc,he⟩ := path
  exact ⟨t,result,checked_while_from_alloc_path lexerS3 a c identCondCode ⟨n,hp,hsafe,hm,hf,hc,he⟩ rest,
    hf,he,facts',hlo,hhi,⟨by simpa only [he.memory] using stop,history⟩⟩

#print axioms pilot_loop
end S6.Pilot.IR
