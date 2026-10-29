import S6.LexSpans.Entry
import Validator.Showcase.LexerCore.RootPhysical.SpaceSearch

/-!
[inferred] Finite preparation/body certificates expose the whitespace loop for
source pairing, retaining the exact tab update at its real byte-read branch.
-- @ref LLP 0002.003.001#8-the-s6-pilot — compose the actual whitespace cursor loop.
-/
namespace S6.LexSpans.SpaceIR
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic RootPhysical
open RootPhysical.Space
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem prepare_exec (a : EntryInput) (m : Mem) (i finish : Nat) (tab : Bool) (known : Env)
    (hn : a.n ≤ 16777214) (bound : i ≤ finish) (finishBound : finish ≤ a.n)
    (ri : Symbolic.read known "pos@5780" = .ok (u64 i))
    (rf : Symbolic.read known "end@5725" = .ok (u64 finish))
    (rt : Symbolic.read known "tab@5805" = .ok (.bool tab)) :
    ∃ after, readExec a m known spacePrep = .ok (after,.normal) ∧
      Symbolic.read after "pos@5780" = .ok (u64 i) ∧
      Symbolic.read after "end@5725" = .ok (u64 finish) ∧
      Symbolic.read after "tab@5805" = .ok (.bool tab) ∧
      Symbolic.eval after (Scan.sourceLengths a) spaceCond = .ok (.bool (test a m finish i)) := by
  have loadBound : i < a.n+64 := by omega
  by_cases inside : i < finish
  · by_cases is32 : m (a.source+BitVec.ofNat 64 i) = 32#8
    · simp (disch := omega) [readExec,spacePrep,spaceCond,execControl,controlReadAtom,
        Symbolic.eval,Symbolic.read_cons,ri,rf,rt,keep,LexState.names,
        decl31,decl32,decl33,decl34,decl35,decl36,decl37,decl38,decl39,decl40,decl41,decl42,decl43,decl44,decl45,
        byteFetch,Scan.sourceLengths,test,inside,loadBound,is32,u64,unsigned_lt,unsigned_eq,
        Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
    · simp (disch := omega) [readExec,spacePrep,spaceCond,execControl,controlReadAtom,
        Symbolic.eval,Symbolic.read_cons,ri,rf,rt,keep,LexState.names,
        decl31,decl32,decl33,decl34,decl35,decl36,decl37,decl38,decl39,decl40,decl41,decl42,decl43,decl44,decl45,
        byteFetch,Scan.sourceLengths,test,inside,loadBound,is32,u64,unsigned_lt,unsigned_eq,
        Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp (disch := omega) [readExec,spacePrep,spaceCond,execControl,controlReadAtom,
      Symbolic.eval,Symbolic.read_cons,ri,rf,rt,keep,LexState.names,
      decl31,decl32,decl33,decl34,decl35,decl36,decl37,decl38,decl39,decl40,decl41,decl42,decl43,decl44,decl45,
      byteFetch,Scan.sourceLengths,test,inside,loadBound,u64,unsigned_lt,unsigned_eq,
      Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

abbrev tabBranch := RootPhysical.Space.tabBranch

theorem tab_exec (a : EntryInput) (m : Mem) (i finish : Nat) (tab : Bool) (known : Env)
    (hn : a.n ≤ 16777214) (bound : i < finish) (finishBound : finish ≤ a.n)
    (ri : Symbolic.read known "pos@5780" = .ok (u64 i))
    (rf : Symbolic.read known "end@5725" = .ok (u64 finish))
    (rt : Symbolic.read known "tab@5805" = .ok (.bool tab)) :
    ∃ after newTab, readExec a m known tabBranch = .ok (after,.normal) ∧
      Symbolic.read after "pos@5780" = .ok (u64 i) ∧
      Symbolic.read after "end@5725" = .ok (u64 finish) ∧
      Symbolic.read after "tab@5805" = .ok (.bool newTab) ∧
      newTab = (tab || m (a.source+BitVec.ofNat 64 i) == 9#8) := by
  have loadBound : i < a.n+64 := by omega
  by_cases isTab : m (a.source+BitVec.ofNat 64 i) = 9#8
  · simp (disch := omega) [readExec,tabBranch,RootPhysical.Space.tabBranch,spaceBody,execControl,controlReadAtom,
      Symbolic.eval,Symbolic.read_cons,ri,rf,rt,keep,LexState.names,
      decl44,decl45,decl46,decl47,decl48,decl30,
      byteFetch,Scan.sourceLengths,loadBound,isTab,u64,unsigned_lt,unsigned_eq,
      Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp (disch := omega) [readExec,tabBranch,RootPhysical.Space.tabBranch,spaceBody,execControl,controlReadAtom,
      Symbolic.eval,Symbolic.read_cons,ri,rf,rt,keep,LexState.names,
      decl44,decl45,decl46,decl47,decl48,decl30,
      byteFetch,Scan.sourceLengths,loadBound,isTab,u64,unsigned_lt,unsigned_eq,
      Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem advance_exec (a : EntryInput) (m : Mem) (i finish : Nat) (tab : Bool) (known : Env)
    (hn : a.n ≤ 16777214) (bound : i < finish) (finishBound : finish ≤ a.n)
    (ri : Symbolic.read known "pos@5780" = .ok (u64 i))
    (rf : Symbolic.read known "end@5725" = .ok (u64 finish))
    (rt : Symbolic.read known "tab@5805" = .ok (.bool tab)) :
    ∃ after newTab, readExec a m known spaceBody = .ok (after,.normal) ∧
      Symbolic.read after "pos@5780" = .ok (u64 (i+1)) ∧
      Symbolic.read after "end@5725" = .ok (u64 finish) ∧
      Symbolic.read after "tab@5805" = .ok (.bool newTab) ∧
      newTab = (tab || m (a.source+BitVec.ofNat 64 i) == 9#8) := by
  obtain ⟨middle,newTab,tabRun,readI,readF,readT,newTabEq⟩ := tab_exec a m i finish tab known hn bound finishBound ri rf rt
  let atom := controlReadAtom LaserFragment.fn_935.locals keep (Scan.sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)
  let e1 := ("$compoundPlace91",u64 i)::middle
  let e2 := ("$assignmentRhs92",u64 1)::e1
  let e3 := ("pos@5780",u64 (i+1))::e2
  have capture : execControl atom LaserFragment.fn_935.locals keep (Scan.sourceLengths a) middle
      (.assign "$compoundPlace91" (.local "pos@5780")) = .ok (e1,.normal) :=
    cert_assign readI decl49 (by decide) rfl
  have one : execControl atom LaserFragment.fn_935.locals keep (Scan.sourceLengths a) e1
      (.assign "$assignmentRhs92" (.lit (u64 1))) = .ok (e2,.normal) :=
    cert_assign rfl decl50 (by decide) rfl
  have read0 : Symbolic.read e2 "$compoundPlace91" = .ok (u64 i) := by
    simp [e2,e1,Symbolic.read_cons]
  have read1 : Symbolic.read e2 "$assignmentRhs92" = .ok (u64 1) := by
    simp [e2,Symbolic.read_cons]
  have safe : Symbolic.eval e2 (Scan.sourceLengths a)
      (.safe .add .unsigned (.local "$compoundPlace91") (.local "$assignmentRhs92")
        0 9007199254740991) = .ok (.bool true) := by
    simp only [Symbolic.eval,read0,read1,Bind.bind,Except.bind]
    rw [show safeResult .add .unsigned (u64 i) (u64 1) 0 9007199254740991 = .ok true
      from safe_size_add i 1 (by omega)]
    rfl
  have sum : Symbolic.eval e2 (Scan.sourceLengths a)
      (.binary .add .unsigned (.local "$compoundPlace91") (.local "$assignmentRhs92")) =
      .ok (u64 (i+1)) := by
    simp only [Symbolic.eval,read0,read1,Bind.bind,Except.bind]
    exact size_add_one i
  have guardRun := cert_guard (atom := atom) (locals := LaserFragment.fn_935.locals)
    (readonly := keep) (site := (⟨"lexer.lsr",222,7,[]⟩ : Site)) (code := "E_OVERFLOW") safe
  have last : execControl atom LaserFragment.fn_935.locals keep (Scan.sourceLengths a) e2
      (.assign "pos@5780" (.binary .add .unsigned
        (.local "$compoundPlace91") (.local "$assignmentRhs92"))) = .ok (e3,.normal) :=
    cert_assign sum decl28 (by decide) rfl
  refine ⟨e3,newTab,?_,?_,?_,?_,newTabEq⟩
  · exact cert_seq (cert_seq tabRun capture) (cert_seq one (cert_seq guardRun last))
  · simp [e3,Symbolic.read_cons]
  · simp [e3,e2,e1,Symbolic.read_cons,readF]
  · simp [e3,e2,e1,Symbolic.read_cons,readT]

abbrev Inv := RootPhysical.Space.Inv

theorem invariant_checks {c : Config} (inv : Inv a m begin finish c.frame c.state i) :
    checkClauses c.frame c.state spaceAnn.invariants = .ok none := by
  rcases inv with ⟨src,shape,distinct,mem,lower,upper,finishBound,tab,reads⟩
  have ri := reads ("pos@5780",u64 i) (by simp)
  have rf := reads ("end@5725",u64 finish) (by simp)
  dsimp only [view] at ri rf src
  have hn : a.n ≤ 16777214 := src.1.1.1
  simp (disch := omega) [spaceAnn,checkClauses,evalBool,Validator.Showcase.FragmentV1.eval,ri,rf,src.2,u64,
    unsigned_le,Value.asBool,Width.bits,Nat.mod_eq_of_lt,upper,
    show finish ≤ a.n+64 from by omega,show a.n+64 < 2^64 from by omega,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem rank_checks {c : Config} (inv : Inv a m begin finish c.frame c.state i) :
    checkClauses c.frame c.state spaceAnn.iterationInvariants = .ok none ∧
    checkClauses c.frame c.state spaceAnn.rankChecks = .ok none ∧
    spaceAnn.extraRanks = [] ∧ rankSign c.frame spaceAnn.rank = .ok .unsigned ∧
    eval c.frame c.state spaceAnn.rank = .ok (u64 (finish-i)) := by
  rcases inv with ⟨src,shape,distinct,mem,lower,upper,finishBound,tab,reads⟩
  have ri := reads ("pos@5780",u64 i) (by simp)
  have rf := reads ("end@5725",u64 finish) (by simp)
  dsimp only [view] at ri rf src
  have hn : a.n ≤ 16777214 := src.1.1.1
  simp [spaceAnn,checkClauses,evalBool,Validator.Showcase.FragmentV1.eval,ri,rf,u64,
    safe_size_sub finish i upper (by omega),rankSign,unsigned_sub,ofNat64_sub finish i (by omega) upper,
    Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem prepare_checked (a : EntryInput) (m : Mem) (begin finish : Nat) (c : Config) (i : Nat)
    (inv : Inv a m begin finish c.frame c.state i) :
    ∃ t, Checked lexerS3 a spacePrep c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect keep c.frame c.state t.state ∧ Inv a m begin finish t.frame t.state i ∧
      evalBool t.frame t.state spaceCond = .ok (test a m finish i) := by
  rcases inv with ⟨src,shape,distinct,mem,lower,upper,finishBound,tab,reads⟩
  let known : Env := [("pos@5780",u64 i),("end@5725",u64 finish),("tab@5805",.bool tab)]
  obtain ⟨after,executed,ri,rf,rt,truth⟩ := prepare_exec a m i finish tab known src.1.1.1 upper finishBound
    (by rfl) (by rfl) (by rfl)
  rw [←mem] at executed
  obtain ⟨t,checked,frame,effect,agree,stack⟩ := execControlRead_sound lexerS3 a spacePrep c
    shape distinct (agrees_of_inputs reads) (Scan.source_lengths src) (Scan.source_fetch src) executed
  have afterReads : Inputs (view t.frame t.state)
      [("pos@5780",u64 i),("end@5725",u64 finish),("tab@5805",.bool tab)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact agree _ _ ri
    · exact agree _ _ rf
    · exact agree _ _ rt
  refine ⟨t,checked,frame,effect,⟨source_of_same_bytes src frame effect.1.2.1 effect.1.2.2.1,
    by simpa only [frame] using shape,by simpa only [frame] using distinct,
    effect.1.2.1.trans mem,lower,upper,finishBound,tab,afterReads⟩,?_⟩
  unfold evalBool
  rw [eval_sound agree (Scan.source_lengths (source_of_same_bytes src frame effect.1.2.1 effect.1.2.2.1)) _ _ truth]
  rfl

theorem advance_checked (a : EntryInput) (m : Mem) (begin finish : Nat) (c : Config) (i : Nat)
    (inv : Inv a m begin finish c.frame c.state i) (truth : test a m finish i = true) :
    i < finish ∧ ∃ t, Checked lexerS3 a spaceBody c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect keep c.frame c.state t.state ∧ Inv a m begin finish t.frame t.state (i+1) := by
  have inside : i < finish := by
    have ht := truth
    simp only [test,Bool.and_eq_true] at ht
    exact of_decide_eq_true ht.1
  rcases inv with ⟨src,shape,distinct,mem,lower,upper,finishBound,tab,reads⟩
  let known : Env := [("pos@5780",u64 i),("end@5725",u64 finish),("tab@5805",.bool tab)]
  obtain ⟨after,newTab,executed,ri,rf,rt,_⟩ := advance_exec a m i finish tab known src.1.1.1 inside finishBound
    (by rfl) (by rfl) (by rfl)
  rw [←mem] at executed
  obtain ⟨t,checked,frame,effect,agree,stack⟩ := execControlRead_sound lexerS3 a spaceBody c
    shape distinct (agrees_of_inputs reads) (Scan.source_lengths src) (Scan.source_fetch src) executed
  refine ⟨inside,t,checked,frame,effect,source_of_same_bytes src frame effect.1.2.1 effect.1.2.2.1,
    by simpa only [frame] using shape,by simpa only [frame] using distinct,
    effect.1.2.1.trans mem,by omega,by omega,finishBound,newTab,?_⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl
  · exact agree _ _ ri
  · exact agree _ _ rf
  · exact agree _ _ rt


theorem prepare_exact (a : EntryInput) (m : Mem) (begin finish : Nat) (c : Config) (i : Nat)
    (inv : Inv a m begin finish c.frame c.state i) (oldTab : Bool)
    (tabInput : c.frame.read c.state "tab@5805" = .ok (.bool oldTab)) :
    ∃ t, Checked lexerS3 a spacePrep c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect keep c.frame c.state t.state ∧ Inv a m begin finish t.frame t.state i ∧
      evalBool t.frame t.state spaceCond = .ok (test a m finish i) ∧
      t.frame.read t.state "tab@5805" = .ok (.bool oldTab) := by
  rcases inv with ⟨src,shape,distinct,mem,lower,upper,finishBound,tab,reads⟩
  have tabSame : tab = oldTab := by
    have same := Except.ok.inj ((reads ("tab@5805",.bool tab) (by simp)).symm.trans tabInput)
    exact Value.bool.inj same
  subst oldTab
  let known : Env := [("pos@5780",u64 i),("end@5725",u64 finish),("tab@5805",.bool tab)]
  obtain ⟨after,executed,ri,rf,rt,truth⟩ := prepare_exec a m i finish tab known src.1.1.1 upper finishBound
    (by rfl) (by rfl) (by rfl)
  rw [←mem] at executed
  obtain ⟨t,checked,frame,effect,agree,stack⟩ := execControlRead_sound lexerS3 a spacePrep c
    shape distinct (agrees_of_inputs reads) (Scan.source_lengths src) (Scan.source_fetch src) executed
  have afterReads : Inputs (view t.frame t.state)
      [("pos@5780",u64 i),("end@5725",u64 finish),("tab@5805",.bool tab)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact agree _ _ ri
    · exact agree _ _ rf
    · exact agree _ _ rt
  refine ⟨t,checked,frame,effect,⟨source_of_same_bytes src frame effect.1.2.1 effect.1.2.2.1,
    by simpa only [frame] using shape,by simpa only [frame] using distinct,
    effect.1.2.1.trans mem,lower,upper,finishBound,tab,afterReads⟩,?_,agree _ _ rt⟩
  unfold evalBool
  rw [eval_sound agree (Scan.source_lengths (source_of_same_bytes src frame effect.1.2.1 effect.1.2.2.1)) _ _ truth]
  rfl

theorem advance_exact (a : EntryInput) (m : Mem) (begin finish : Nat) (c : Config) (i : Nat)
    (inv : Inv a m begin finish c.frame c.state i) (oldTab : Bool)
    (tabInput : c.frame.read c.state "tab@5805" = .ok (.bool oldTab)) (truth : test a m finish i = true) :
    i < finish ∧ ∃ t, Checked lexerS3 a spaceBody c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect keep c.frame c.state t.state ∧ Inv a m begin finish t.frame t.state (i+1) ∧
      t.frame.read t.state "tab@5805" = .ok (.bool (oldTab || m (a.source+BitVec.ofNat 64 i) == 9#8)) := by
  have inside : i < finish := by
    have ht := truth
    simp only [test,Bool.and_eq_true] at ht
    exact of_decide_eq_true ht.1
  rcases inv with ⟨src,shape,distinct,mem,lower,upper,finishBound,tab,reads⟩
  have tabSame : tab = oldTab := by
    have same := Except.ok.inj ((reads ("tab@5805",.bool tab) (by simp)).symm.trans tabInput)
    exact Value.bool.inj same
  subst oldTab
  let known : Env := [("pos@5780",u64 i),("end@5725",u64 finish),("tab@5805",.bool tab)]
  obtain ⟨after,newTab,executed,ri,rf,rt,tabEq⟩ := advance_exec a m i finish tab known src.1.1.1 inside finishBound
    (by rfl) (by rfl) (by rfl)
  rw [←mem] at executed
  obtain ⟨t,checked,frame,effect,agree,stack⟩ := execControlRead_sound lexerS3 a spaceBody c
    shape distinct (agrees_of_inputs reads) (Scan.source_lengths src) (Scan.source_fetch src) executed
  refine ⟨inside,t,checked,frame,effect,⟨source_of_same_bytes src frame effect.1.2.1 effect.1.2.2.1,
    by simpa only [frame] using shape,by simpa only [frame] using distinct,
    effect.1.2.1.trans mem,by omega,by omega,finishBound,newTab,?_⟩,?_⟩
  · intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact agree _ _ ri
    · exact agree _ _ rf
    · exact agree _ _ rt

  · simpa only [tabEq] using agree _ _ rt

end S6.LexSpans.SpaceIR
