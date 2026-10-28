import S6.Helpers.VendorPaths
import S6.Helpers.VendorBefore0
import S6.Helpers.VendorBefore7
import S6.Helpers.VendorBefore8
import S6.Helpers.VendorIdentCall
import S6.Helpers.VendorLoop

-- @ref LLP 0002.003.001#8-the-s6-pilot — all vendor calls and source scopes meet at a single arbitrary-caller joint.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1 Surface
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {c : Config} {f : Frame} {s : State} {name : Name} {value : Value} {first limit : Nat}

theorem vendor_entry_clear (contract : Joint.Entry.vendor_end a c entry) : VendorScope.ClearLoans entry.loans := by
  obtain ⟨start,limit,_,_,_,_,buf,first,last,available,_⟩ := contract
  constructor
  intro name member
  simp only [VendorScope.names,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl
  · exact ScopeTemplate.machine_read_no_loan buf
  · exact ScopeTemplate.machine_read_no_loan first
  · exact ScopeTemplate.machine_read_no_loan last
  all_goals exact available _ (by decide)

theorem vendor_before_joint (a : EntryInput) (m : Mem) (start limit : Nat)
    (hn : a.n ≤ 16777214) (hs : start ≤ limit) (hl : limit ≤ a.n) :
    ∃ env flow, vendorBeforeExec a m [("start@3890",u64 start),("limit@3903",u64 limit)] vendorBeforeCode =
      .ok (env,flow) ∧ VendorBeforeResult a m start limit env flow ∧ VendorBeforeMeaning a m start limit env flow := by
  by_cases h8 : start+8 < limit
  · exact vendor_before8_joint a m start limit hn hs hl h8 (by omega)
  · by_cases h7 : start+7 < limit
    · exact vendor_before7_joint a m start limit hn hs hl h8 h7
    · exact vendor_before0_joint a m start limit hn hs hl h8 h7

private theorem vendor_initial_base (ready : FrameReady LaserFragment.fn_949 c) (source : Source a c)
    (inputs : Inputs c [("start@3890",u64 first),("limit@3903",u64 limit)]) : VendorBase a first limit c := by
  have rank : 1 < callRank c.frame.function := by rw [ready.1]; decide
  have ranks : ∀ caller ∈ c.callers, 1 < callRank caller.frame.function := by
    intro caller hc
    exact Nat.lt_trans (by decide) (ready.2.2.2.2.2.2.2.2.2 caller hc)
  exact ⟨source,ready.2.2.1,ready.2.2.2.1,
    ⟨(fun b hb => (ready.2.2.2.2.1 b hb).1),ready.2.2.2.2.2.2.2.2.1,
      Nat.lt_trans (by decide) rank,(fun caller hc => Nat.lt_trans (by decide) (ranks caller hc))⟩,
    rank,ranks,inputs⟩

private theorem has_env_inputs (agree : Agrees c.frame c.state env) (known : HasEnv env xs) : Inputs c xs := by
  intro pair hp
  exact agree _ _ (known pair hp)

private theorem binding_of_read (h : f.read s name = .ok value) : ∃ b, f.binding name = .ok b := by
  unfold Frame.read at h
  cases he : f.binding name with
  | error msg => simp [he,Bind.bind,Except.bind] at h
  | ok b => exact ⟨b,rfl⟩

theorem vendor_end_normal : Joint.Normal LaserFragment.fn_949 vendorEnd Joint.Entry.vendor_end := by
  intro a c entry ready contract
  letI : VendorScope.ClearLoans entry.loans := vendor_entry_clear contract
  obtain ⟨start,limit,source,hs,hl,inputs,bufRead,startRead,limitRead,available,mem,init⟩ := contract
  let data : VendorScope.Data a c entry.context start limit :=
    ⟨source,context_read_of_machine_read startRead,context_read_of_machine_read limitRead,
      context_read_of_machine_read bufRead,mem.symm,init.symm,hs,hl⟩
  have base := vendor_initial_base ready source inputs
  let suffix := Stmt.seq vendorCallCode (.seq vendorJInitCode (.seq vendorLoopCode vendorAfterCode))
  let beforeBase := {c with todo := .stmt suffix :: c.todo}
  obtain ⟨env,flow,hbeforeExec,choice,meaning⟩ := vendor_before_joint a c.state.mem start limit source.1.1.1 hs hl
  obtain ⟨middle,hbefore,hf0,he0,ha0,_⟩ := vendor_exec_sound beforeBase base.shape base.distinct base.source base.live
    (agrees_of_inputs base.inputs) hbeforeExec
  have base0 : VendorBase a start limit middle := base.of_alloc hf0 (checked_callers (c := beforeBase) hbefore) he0
  rcases choice with rfl | ⟨prefixLen,hprefix,hgap,hletter,rfl,known⟩
  · have body : Checked lexerS3 a LaserFragment.fn_949.body c .returned [u64 start] middle := by
      rw [vendor_code]
      exact checked_seq_exit hbefore (by intro he; cases he)
    have rejected : vendorRejected a c.state.mem start limit = true := by
      have equal := meaning.1
      cases test : vendorRejected a c.state.mem start limit with
      | false =>
        simp only [test,Bool.false_eq_true,ite_false] at equal
        cases equal
      | true => rfl
    obtain ⟨final,path,heap⟩ := VendorScope.rejected_path data rejected
    refine ⟨[u64 start],middle,Val.nat .size start,final,body,hf0,checked_callers body,path,?_,rfl,?_,?_,?_⟩
    · simp [vendorEnd]
    · exact he0.memory.trans (mem.trans (congrArg (fun h => h.mem) heap.symm))
    · exact he0.initialized.trans (init.trans (congrArg (fun h => h.initialized) heap.symm))
    · simp [InoutsAgree,LaserFragment.fn_949]
  · have rejected : vendorRejected a c.state.mem start limit = false := by
      have equal := meaning.1
      cases test : vendorRejected a c.state.mem start limit with
      | false => rfl
      | true =>
        simp only [test,ite_true] at equal
        cases equal
    have canonical : prefixLen = vendorPrefix a c.state.mem start limit := by
      have left := known ("prefix@3936",u64 prefixLen) (by simp [vendorReadyEnv])
      have right := meaning.2 rfl ("prefix@3936",u64 (vendorPrefix a c.state.mem start limit)) (by simp [vendorReadyEnv])
      rw [left] at right
      have sizes := congrArg Value.asNat (Except.ok.inj right)
      simp only [u64,Value.asNat,BitVec.toNat_ofNat] at sizes
      have natural := Except.ok.inj sizes
      change prefixLen % 2^64 = vendorPrefix a c.state.mem start limit % 2^64 at natural
      simpa only [Nat.mod_eq_of_lt (show prefixLen<2^64 by rcases hprefix with rfl | rfl <;> decide),
        Nat.mod_eq_of_lt (show vendorPrefix a c.state.mem start limit<2^64 by have h:=VendorScope.prefix_small (a := a) (mem := c.state.mem) (start := start) (limit := limit);omega)] using natural
    let afterCall := Stmt.seq vendorJInitCode (.seq vendorLoopCode vendorAfterCode)
    let prepBase := {middle with todo := .stmt (.seq vendorIdentCallCode vendorCallAfterCode) :: .stmt afterCall :: c.todo}
    obtain ⟨prepared,hprep,hf1,he1,ha1,_⟩ := vendor_exec_sound prepBase base0.shape base0.distinct base0.source base0.live
      (agrees_of_inputs (has_env_inputs ha0 known)) (vendor_call_prep a middle.state.mem start limit prefixLen)
    have base1 : VendorBase a start limit prepared := base0.of_alloc hf1 (checked_callers (c := prepBase) hprep) he1
    let callBase := {prepared with todo := .stmt vendorCallAfterCode :: .stmt afterCall :: c.todo}
    have arg1 : callBase.frame.read callBase.state "$callArgument217" = .ok (u64 (start+prefixLen)) := ha1 _ _ rfl
    have arg2 : callBase.frame.read callBase.state "$callArgument218" = .ok (u64 limit) := ha1 _ _ rfl
    obtain ⟨ba1,hba1⟩ := binding_of_read arg1
    obtain ⟨ba2,hba2⟩ := binding_of_read arg2
    obtain ⟨bd,hbd,hbdDecl⟩ := binding_of_decl base1.shape
      (show LaserFragment.fn_949.locals.find? (·.name == "$callResult219") =
        some ⟨"$callResult219",.int .w64 .unsigned .size,"$callResult219"⟩ from rfl)
    obtain ⟨finish,called,hcall,hfinish,hf2,he2,readFinish,_⟩ := call_ident_history (c := callBase) (readonly := ["start@3890","limit@3903"]) base1.source base1.distinct base1.live
      base1.rank base1.ranks (Nat.le_of_lt hgap) hl "$callArgument217" "$callArgument218" "$callResult219"
      ba1 ba2 bd ⟨"scan.lsr",141,13,[]⟩ hba1 arg1 hba2 arg2 hbd (congrArg Local.ty hbdDecl) (by simp)
    have base2 : VendorBase a start limit called := base1.of_alloc hf2 (checked_callers (c := callBase) hcall) he2
    have finishBounds : start ≤ finish ∧ finish ≤ limit := ⟨by have lo:=hfinish.1;omega,hfinish.2.1⟩
    let callAfterBase := {called with todo := .stmt afterCall :: c.todo}
    have callInputs : Inputs callAfterBase (vendorCallInput start limit finish) := by
      intro pair hp
      simp only [vendorCallInput,List.mem_cons,List.mem_nil_iff,or_false] at hp
      rcases hp with rfl | rfl | rfl
      · simpa only [callAfterBase,hf2] using readFinish
      · exact base2.inputs _ (by simp)
      · exact base2.inputs _ (by simp)
    obtain ⟨doneCall,hcopy,hf3,he3,ha3,_⟩ := vendor_exec_sound callAfterBase base2.shape base2.distinct base2.source base2.live
      (agrees_of_inputs callInputs) (vendor_call_after a called.state.mem start limit finish)
    have base3 : VendorBase a start limit doneCall := base2.of_alloc hf3 (checked_callers (c := callAfterBase) hcopy) he3
    have callChecked : Checked lexerS3 a vendorCallCode {middle with todo := .stmt afterCall :: c.todo} .normal [] doneCall := by
      change Checked lexerS3 a (.seq vendorCallPrepCode (.seq vendorIdentCallCode vendorCallAfterCode)) _ _ _ _
      exact checked_seq hprep (checked_seq hcall hcopy)
    let jBase := {doneCall with todo := .stmt (.seq vendorLoopCode vendorAfterCode) :: c.todo}
    have jInputs : Inputs jBase (vendorJInput start limit finish) := by
      intro pair hp
      simp only [vendorJInput,List.mem_cons,List.mem_nil_iff,or_false] at hp
      rcases hp with rfl | rfl | rfl
      · exact ha3 _ _ rfl
      · exact base3.inputs _ (by simp)
      · exact base3.inputs _ (by simp)
    obtain ⟨initialized,hj,hf4,he4,ha4,_⟩ := vendor_exec_sound jBase base3.shape base3.distinct base3.source base3.live
      (agrees_of_inputs jInputs) (vendor_j_init a doneCall.state.mem start limit finish)
    have base4 : VendorBase a start limit initialized := base3.of_alloc hf4 (checked_callers (c := jBase) hj) he4
    have loopFacts : VendorFrame a start limit finish initialized finish := by
      refine ⟨base4.source,base4.shape,base4.distinct,base4.live,?_⟩
      intro pair hp
      simp only [vendorEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
      rcases hp with rfl | rfl | rfl | rfl
      · exact base4.inputs _ (by simp)
      · exact base4.inputs _ (by simp)
      · exact ha4 _ _ rfl
      · exact ha4 _ _ rfl
    let loopBase := {initialized with todo := .stmt vendorAfterCode :: c.todo}
    obtain ⟨last,cursor,hloop,hf5,he5,lastFacts,_,hcursor,spaceStop,spaceHistory⟩ := vendor_loop_history loopBase loopFacts finishBounds.2 hl
    obtain ⟨lastEnv,result,hafterExec,hresult⟩ := vendor_after_exact a last.state.mem start limit finish cursor source.1.1.1 hcursor hl
    obtain ⟨final,hafter,hf6,he6,_,_⟩ := vendor_exec_sound {last with todo := c.todo}
      lastFacts.shape lastFacts.distinct lastFacts.source lastFacts.live (agrees_of_inputs lastFacts.inputs) hafterExec
    have body : Checked lexerS3 a LaserFragment.fn_949.body c .returned [u64 result] final := by
      rw [vendor_code]
      exact checked_seq hbefore (checked_seq callChecked (checked_seq hj (checked_seq hloop hafter)))
    have e1 := he0.trans (by simpa only [prepBase,beforeBase,hf0] using he1)
    have f1 : prepared.frame = c.frame := hf1.trans hf0
    have e2 := e1.trans (by simpa only [callBase,f1] using he2)
    have f2 : called.frame = c.frame := hf2.trans f1
    have e3 := e2.trans (by simpa only [callAfterBase,f2] using he3)
    have f3 : doneCall.frame = c.frame := hf3.trans f2
    have e4 := e3.trans (by simpa only [jBase,f3] using he4)
    have f4 : initialized.frame = c.frame := hf4.trans f3
    have e5 := e4.trans (by simpa only [loopBase,f4] using he5)
    have f5 : last.frame = c.frame := hf5.trans f4
    have e6 := e5.trans (by simpa only [f5] using he6)
    have f6 : final.frame = c.frame := hf6.trans f5
    have identHistory : Surface.Prefix (fun i => identAdmit a c.state.mem i limit)
        (start+vendorPrefix a c.state.mem start limit) finish := by
      simpa only [callBase,prepBase,e1.memory,← canonical] using hfinish.2.2.1
    have identStop : identAdmit a c.state.mem finish limit = false := by
      simpa only [callBase,prepBase,e1.memory] using hfinish.2.2.2
    have whitespaceHistory : Surface.Prefix (fun i => vendorAdmit a c.state.mem i limit) finish cursor := by
      simpa only [loopBase,e4.memory] using spaceHistory
    have whitespaceStop : vendorAdmit a c.state.mem cursor limit = false := by
      simpa only [loopBase,e4.memory] using spaceStop
    rw [e5.memory] at hresult
    obtain ⟨finalSource,path,heap⟩ := VendorScope.accepted_path data rejected
      (by rw [← canonical];omega) finishBounds.2 hcursor identHistory identStop whitespaceHistory whitespaceStop
    refine ⟨[u64 result],final,Val.nat .size result,finalSource,body,f6,checked_callers body,?_,?_,rfl,?_,?_,?_⟩
    · change BodyPath fullLayouts fullProgram vendorEnd.body entry (.returned (Val.nat .size result)) finalSource
      rw [hresult]
      exact path
    · simp [vendorEnd]
    · exact e6.memory.trans (mem.trans (congrArg (fun h => h.mem) heap.symm))
    · exact e6.initialized.trans (init.trans (congrArg (fun h => h.initialized) heap.symm))
    · simp [InoutsAgree,LaserFragment.fn_949]

theorem vendor_end_trap : Joint.Trap LaserFragment.fn_949 vendorEnd Joint.Entry.vendor_end := Joint.trap_of_normal vendor_end_normal

#print axioms vendor_entry_clear
#print axioms vendor_before_joint
#print axioms vendor_end_normal
#print axioms vendor_end_trap
end S6.Pilot

#print axioms S6.Pilot.vendor_initial_base

#print axioms S6.Pilot.has_env_inputs

#print axioms S6.Pilot.binding_of_read
