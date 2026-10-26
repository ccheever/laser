import S4Shape.V2.RootJoint.Read

-- @ref LLP 0002.003#118-s4-the-route — preserve the frozen finite loop certificates while pairing the literal loop.
namespace S4Shape.V2.RootJoint.Physical.Frozen
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootPhysical
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem prepare_exec (a : EntryInput) (m : Mem) (i : Nat) (known : Symbolic.Env)
    (hn : a.n ≤ 16777214) (bound : i ≤ a.n)
    (ri : Symbolic.read known "physical_end@5453" = .ok (u64 i))
    (rn : Symbolic.read known "n@4773" = .ok (u64 a.n)) :
    ∃ after, RootPhysical.readExec a m known RootPhysical.physicalPrep = .ok (after,.normal) ∧
      Symbolic.read after "physical_end@5453" = .ok (u64 i) ∧
      Symbolic.read after "n@4773" = .ok (u64 a.n) ∧
      Symbolic.eval after (Scan.sourceLengths a) RootPhysical.physicalCond = .ok (.bool (physicalTest a m i)) := by
  have loadBound : i < a.n+64 := by omega
  by_cases inside : i < a.n
  · simp (disch := omega) [RootPhysical.readExec,RootPhysical.physicalPrep,RootPhysical.physicalCond,execControl,controlReadAtom,
      Symbolic.eval,Symbolic.read_cons,ri,rn,keep,LexState.names,
      decl5,decl6,decl7,decl8,decl9,decl10,decl11,decl12,
      byteFetch,Scan.sourceLengths,physicalTest,inside,loadBound,u64,unsigned_lt,unsigned_eq,
      bits_beq,Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp (disch := omega) [RootPhysical.readExec,RootPhysical.physicalPrep,RootPhysical.physicalCond,execControl,controlReadAtom,
      Symbolic.eval,Symbolic.read_cons,ri,rn,keep,LexState.names,
      decl5,decl6,decl7,decl8,decl9,decl10,decl11,decl12,
      byteFetch,Scan.sourceLengths,physicalTest,inside,loadBound,u64,unsigned_lt,unsigned_eq,
      bits_beq,Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem advance_exec (a : EntryInput) (m : Mem) (i : Nat) (known : Symbolic.Env)
    (hn : a.n ≤ 16777214) (bound : i < a.n)
    (ri : Symbolic.read known "physical_end@5453" = .ok (u64 i))
    (rn : Symbolic.read known "n@4773" = .ok (u64 a.n)) :
    ∃ after, RootPhysical.readExec a m known RootPhysical.physicalBody = .ok (after,.normal) ∧
      Symbolic.read after "physical_end@5453" = .ok (u64 (i+1)) ∧
      Symbolic.read after "n@4773" = .ok (u64 a.n) := by
  let atom := controlReadAtom LaserFragment.fn_935.locals keep (Scan.sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)
  let e1 := ("$compoundPlace59",u64 i)::known
  let e2 := ("$assignmentRhs60",u64 1)::e1
  let e3 := ("physical_end@5453",u64 (i+1))::e2
  have first : execControl atom LaserFragment.fn_935.locals keep (Scan.sourceLengths a) known
      (.assign "$compoundPlace59" (.local "physical_end@5453")) = .ok (e1,.normal) :=
    cert_assign ri decl13 (by decide) rfl
  have second : execControl atom LaserFragment.fn_935.locals keep (Scan.sourceLengths a) e1
      (.assign "$assignmentRhs60" (.lit (u64 1))) = .ok (e2,.normal) :=
    cert_assign rfl decl14 (by decide) rfl
  have read0 : Symbolic.read e2 "$compoundPlace59" = .ok (u64 i) := by
    simp [e2,e1,Symbolic.read_cons]
  have read1 : Symbolic.read e2 "$assignmentRhs60" = .ok (u64 1) := by
    simp [e2,Symbolic.read_cons]
  have safe : Symbolic.eval e2 (Scan.sourceLengths a)
      (.safe .add .unsigned (.local "$compoundPlace59") (.local "$assignmentRhs60")
        0 9007199254740991) = .ok (.bool true) := by
    simp only [Symbolic.eval,read0,read1,Bind.bind,Except.bind]
    rw [show safeResult .add .unsigned (u64 i) (u64 1) 0 9007199254740991 = .ok true
      from safe_size_add i 1 (by omega)]
    rfl
  have sum : Symbolic.eval e2 (Scan.sourceLengths a)
      (.binary .add .unsigned (.local "$compoundPlace59") (.local "$assignmentRhs60")) =
      .ok (u64 (i+1)) := by
    simp only [Symbolic.eval,read0,read1,Bind.bind,Except.bind]
    exact size_add_one i
  have guardRun := cert_guard (atom := atom) (locals := LaserFragment.fn_935.locals)
    (readonly := keep) (site := (⟨"lexer.lsr",208,7,[]⟩ : Site)) (code := "E_OVERFLOW") safe
  have last : execControl atom LaserFragment.fn_935.locals keep (Scan.sourceLengths a) e2
      (.assign "physical_end@5453" (.binary .add .unsigned
        (.local "$compoundPlace59") (.local "$assignmentRhs60"))) = .ok (e3,.normal) :=
    cert_assign sum decl4 (by decide) rfl
  refine ⟨e3,?_,?_,?_⟩
  · exact cert_seq (cert_seq first second) (cert_seq guardRun last)
  · simp [e3,Symbolic.read_cons]
  · simp [e3,e2,e1,Symbolic.read_cons,rn]


end S4Shape.V2.RootJoint.Physical.Frozen
