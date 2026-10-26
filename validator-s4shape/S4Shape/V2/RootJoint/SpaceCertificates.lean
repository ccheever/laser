import S4Shape.V2.RootJoint.SpaceCode

-- @ref LLP 0002.003#118-s4-the-route — paired finite whitespace-loop certificates retain the same tab flag.
namespace S4Shape.V2.RootJoint.Physical.Space
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

namespace Frozen
open RootPhysical
theorem prepare_exec (a : EntryInput) (m : Mem) (i finish : Nat) (tab : Bool) (known : Symbolic.Env)
    (hn : a.n ≤ 16777214) (bound : i ≤ finish) (finishBound : finish ≤ a.n)
    (ri : Symbolic.read known "pos@5780" = .ok (u64 i))
    (rf : Symbolic.read known "end@5725" = .ok (u64 finish))
    (rt : Symbolic.read known "tab@5805" = .ok (.bool tab)) :
    ∃ after, RootPhysical.readExec a m known RootPhysical.spacePrep = .ok (after,.normal) ∧
      Symbolic.read after "pos@5780" = .ok (u64 i) ∧
      Symbolic.read after "end@5725" = .ok (u64 finish) ∧
      Symbolic.read after "tab@5805" = .ok (.bool tab) ∧
      Symbolic.eval after (Scan.sourceLengths a) RootPhysical.spaceCond = .ok (.bool (RootPhysical.Space.test a m finish i)) := by
  have loadBound : i < a.n+64 := by omega
  by_cases inside : i < finish
  · by_cases is32 : m (a.source+BitVec.ofNat 64 i) = 32#8
    · simp (disch := omega) [RootPhysical.readExec,RootPhysical.spacePrep,RootPhysical.spaceCond,execControl,controlReadAtom,
        Symbolic.eval,Symbolic.read_cons,ri,rf,rt,keep,LexState.names,
        decl31,decl32,decl33,decl34,decl35,decl36,decl37,decl38,decl39,decl40,decl41,decl42,decl43,decl44,decl45,
        byteFetch,Scan.sourceLengths,RootPhysical.Space.test,inside,loadBound,is32,u64,unsigned_lt,unsigned_eq,
        Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
    · simp (disch := omega) [RootPhysical.readExec,RootPhysical.spacePrep,RootPhysical.spaceCond,execControl,controlReadAtom,
        Symbolic.eval,Symbolic.read_cons,ri,rf,rt,keep,LexState.names,
        decl31,decl32,decl33,decl34,decl35,decl36,decl37,decl38,decl39,decl40,decl41,decl42,decl43,decl44,decl45,
        byteFetch,Scan.sourceLengths,RootPhysical.Space.test,inside,loadBound,is32,u64,unsigned_lt,unsigned_eq,
        Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp (disch := omega) [RootPhysical.readExec,RootPhysical.spacePrep,RootPhysical.spaceCond,execControl,controlReadAtom,
      Symbolic.eval,Symbolic.read_cons,ri,rf,rt,keep,LexState.names,
      decl31,decl32,decl33,decl34,decl35,decl36,decl37,decl38,decl39,decl40,decl41,decl42,decl43,decl44,decl45,
      byteFetch,Scan.sourceLengths,RootPhysical.Space.test,inside,loadBound,u64,unsigned_lt,unsigned_eq,
      Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

end Frozen

theorem prepare_execV (a : EntryInput) (m : Mem) (i finish : Nat) (tab : Bool) (known : Symbolic.Env)
    (hn : a.n ≤ 16777214) (bound : i ≤ finish) (finishBound : finish ≤ a.n)
    (ri : Symbolic.read known "pos@5780" = .ok (u64 i))
    (rf : Symbolic.read known "end@5725" = .ok (u64 finish))
    (rt : Symbolic.read known "tab@5805" = .ok (.bool tab)) :
    ∃ after, Physical.readExec a m known prep = .ok (after,.normal) ∧
      Symbolic.read after "pos@5780" = .ok (u64 i) ∧
      Symbolic.read after "end@5725" = .ok (u64 finish) ∧
      Symbolic.read after "tab@5805" = .ok (.bool tab) ∧
      Symbolic.eval after (Scan.sourceLengths a) cond = .ok (.bool (RootPhysical.Space.test a m finish i)) := by
  have loadBound : i < a.n+64 := by omega
  by_cases inside : i < finish
  · by_cases is32 : m (a.source+BitVec.ofNat 64 i) = 32#8
    · simp (disch := omega) [Physical.readExec,prepCode_shape,prepCode,condition_shape,execControl,controlReadAtom,
        Symbolic.eval,Symbolic.read_cons,ri,rf,rt,RootPhysical.keep,LexState.names,
        declFlag76,declFlag83,declByte78,
        byteFetch,Scan.sourceLengths,RootPhysical.Space.test,inside,loadBound,is32,u64,unsigned_lt,unsigned_eq,
        Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
    · simp (disch := omega) [Physical.readExec,prepCode_shape,prepCode,condition_shape,execControl,controlReadAtom,
        Symbolic.eval,Symbolic.read_cons,ri,rf,rt,RootPhysical.keep,LexState.names,
        declFlag76,declFlag83,declByte78,
        byteFetch,Scan.sourceLengths,RootPhysical.Space.test,inside,loadBound,is32,u64,unsigned_lt,unsigned_eq,
        Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp (disch := omega) [Physical.readExec,prepCode_shape,prepCode,condition_shape,execControl,controlReadAtom,
      Symbolic.eval,Symbolic.read_cons,ri,rf,rt,RootPhysical.keep,LexState.names,
      declFlag76,declFlag83,declByte78,
      byteFetch,Scan.sourceLengths,RootPhysical.Space.test,inside,loadBound,u64,unsigned_lt,unsigned_eq,
      Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

def tabAfter (a : EntryInput) (m : Mem) (i : Nat) (tab : Bool) : Bool :=
  if m (a.source+BitVec.ofNat 64 i) = 9#8 then true else tab

namespace Frozen
open RootPhysical
def tabBranch : Stmt := match RootPhysical.spaceBody with
  | .seq (.seq t _) _ => t
  | _ => .skip

theorem tab_exec (a : EntryInput) (m : Mem) (i finish : Nat) (tab : Bool) (known : Symbolic.Env)
    (hn : a.n ≤ 16777214) (bound : i < finish) (finishBound : finish ≤ a.n)
    (ri : Symbolic.read known "pos@5780" = .ok (u64 i))
    (rf : Symbolic.read known "end@5725" = .ok (u64 finish))
    (rt : Symbolic.read known "tab@5805" = .ok (.bool tab)) :
    ∃ after, RootPhysical.readExec a m known tabBranch = .ok (after,.normal) ∧
      Symbolic.read after "pos@5780" = .ok (u64 i) ∧
      Symbolic.read after "end@5725" = .ok (u64 finish) ∧
      Symbolic.read after "tab@5805" = .ok (.bool (tabAfter a m i tab)) := by
  have loadBound : i < a.n+64 := by omega
  by_cases isTab : m (a.source+BitVec.ofNat 64 i) = 9#8
  · simp (disch := omega) [RootPhysical.readExec,tabBranch,RootPhysical.spaceBody,execControl,controlReadAtom,
      Symbolic.eval,Symbolic.read_cons,ri,rf,rt,keep,LexState.names,
      decl44,decl45,decl46,decl47,decl48,decl30,
      byteFetch,Scan.sourceLengths,tabAfter,loadBound,isTab,u64,unsigned_lt,unsigned_eq,
      Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp (disch := omega) [RootPhysical.readExec,tabBranch,RootPhysical.spaceBody,execControl,controlReadAtom,
      Symbolic.eval,Symbolic.read_cons,ri,rf,rt,keep,LexState.names,
      decl44,decl45,decl46,decl47,decl48,decl30,
      byteFetch,Scan.sourceLengths,tabAfter,loadBound,isTab,u64,unsigned_lt,unsigned_eq,
      Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem body_execF (a : EntryInput) (m : Mem) (i finish : Nat) (tab : Bool) (known : Symbolic.Env)
    (hn : a.n ≤ 16777214) (bound : i < finish) (finishBound : finish ≤ a.n)
    (ri : Symbolic.read known "pos@5780" = .ok (u64 i))
    (rf : Symbolic.read known "end@5725" = .ok (u64 finish))
    (rt : Symbolic.read known "tab@5805" = .ok (.bool tab)) :
    ∃ after, RootPhysical.readExec a m known RootPhysical.spaceBody = .ok (after,.normal) ∧
      Symbolic.read after "pos@5780" = .ok (u64 (i+1)) ∧
      Symbolic.read after "end@5725" = .ok (u64 finish) ∧
      Symbolic.read after "tab@5805" = .ok (.bool (tabAfter a m i tab)) := by
  obtain ⟨middle,tabRun,readI,readF,readT⟩ := tab_exec a m i finish tab known hn bound finishBound ri rf rt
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
  refine ⟨e3,?_,?_,?_,?_⟩
  · exact cert_seq (cert_seq tabRun capture) (cert_seq one (cert_seq guardRun last))
  · simp [e3,Symbolic.read_cons]
  · simp [e3,e2,e1,Symbolic.read_cons,readF]
  · simp [e3,e2,e1,Symbolic.read_cons,readT]

end Frozen

theorem body_execV (a : EntryInput) (m : Mem) (i finish : Nat) (tab : Bool) (known : Symbolic.Env)
    (hn : a.n ≤ 16777214) (bound : i < finish) (finishBound : finish ≤ a.n)
    (ri : Symbolic.read known "pos@5780" = .ok (u64 i))
    (rf : Symbolic.read known "end@5725" = .ok (u64 finish))
    (rt : Symbolic.read known "tab@5805" = .ok (.bool tab)) :
    ∃ after, Physical.readExec a m known body = .ok (after,.normal) ∧
      Symbolic.read after "pos@5780" = .ok (u64 (i+1)) ∧
      Symbolic.read after "end@5725" = .ok (u64 finish) ∧
      Symbolic.read after "tab@5805" = .ok (.bool (tabAfter a m i tab)) := by
  have loadBound : i < a.n+64 := by omega
  have safe := safe_size_add i 1 (show i+1 ≤ 9007199254740991 by omega)
  have sum := RootPhysical.size_add_one i
  simp only [u64] at safe sum
  by_cases isTab : m (a.source+BitVec.ofNat 64 i) = 9#8
  all_goals simp (disch := omega) [Physical.readExec,bodyCode_shape,bodyCode,execControl,controlReadAtom,
    Symbolic.eval,Symbolic.read_cons,ri,rf,rt,RootPhysical.keep,LexState.names,
    declByte87,declPos,declTab,safe,sum,byteFetch,Scan.sourceLengths,tabAfter,
    loadBound,isTab,u64,unsigned_lt,unsigned_eq,Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

end S4Shape.V2.RootJoint.Physical.Space
