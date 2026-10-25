import Validator.Showcase.LexerCore.RootPhysical.CursorLoop
import Validator.Showcase.LexerCore.Rules.ControlRead
import Validator.Showcase.LexerCore.Rules.Arithmetic
import Validator.Showcase.LexerCore.Rules.Certificates

/-!
[inferred] The newline search performs initialized source reads only while
its cursor is strictly inside n. Incrementing the cursor pays its rank decrease.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — prove the frozen physical-line loop.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def readExec (a : EntryInput) (m : Mem) (env : Env) (stmt : Stmt) : EvalM (Env × Flow) :=
  execControl (controlReadAtom LaserFragment.fn_935.locals keep (Scan.sourceLengths a)
    (byteFetch "b" a.source (a.n+64) m)) LaserFragment.fn_935.locals keep (Scan.sourceLengths a) env stmt

def physicalTest (a : EntryInput) (m : Mem) (cursor : Nat) : Bool :=
  decide (cursor < a.n) && !(m (a.source+BitVec.ofNat 64 cursor) == 10)

theorem size_add_one (i : Nat) :
    evalBinary .add .unsigned (.bits .w64 (BitVec.ofNat 64 i)) (.bits .w64 1#64) = .ok (u64 (i+1)) := by
  rw [unsigned_add]
  change Except.ok (Value.bits .w64 (BitVec.ofNat 64 i + BitVec.ofNat 64 1)) = _
  exact congrArg Except.ok (congrArg (Value.bits .w64) (BitVec.ofNat_add i 1).symm)

private theorem prepare_exec (a : EntryInput) (m : Mem) (i : Nat) (known : Env)
    (hn : a.n ≤ 16777214) (bound : i ≤ a.n)
    (ri : Symbolic.read known "physical_end@5453" = .ok (u64 i))
    (rn : Symbolic.read known "n@4773" = .ok (u64 a.n)) :
    ∃ after, readExec a m known physicalPrep = .ok (after,.normal) ∧
      Symbolic.read after "physical_end@5453" = .ok (u64 i) ∧
      Symbolic.read after "n@4773" = .ok (u64 a.n) ∧
      Symbolic.eval after (Scan.sourceLengths a) physicalCond = .ok (.bool (physicalTest a m i)) := by
  have loadBound : i < a.n+64 := by omega
  by_cases inside : i < a.n
  · simp (disch := omega) [readExec,physicalPrep,physicalCond,execControl,controlReadAtom,
      Symbolic.eval,Symbolic.read_cons,ri,rn,keep,LexState.names,
      decl5,decl6,decl7,decl8,decl9,decl10,decl11,decl12,
      byteFetch,Scan.sourceLengths,physicalTest,inside,loadBound,u64,unsigned_lt,unsigned_eq,
      bits_beq,Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]
  · simp (disch := omega) [readExec,physicalPrep,physicalCond,execControl,controlReadAtom,
      Symbolic.eval,Symbolic.read_cons,ri,rn,keep,LexState.names,
      decl5,decl6,decl7,decl8,decl9,decl10,decl11,decl12,
      byteFetch,Scan.sourceLengths,physicalTest,inside,loadBound,u64,unsigned_lt,unsigned_eq,
      bits_beq,Width.bits,Ty.accepts,Value.asBool,Value.asNat,Nat.mod_eq_of_lt,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

private theorem advance_exec (a : EntryInput) (m : Mem) (i : Nat) (known : Env)
    (hn : a.n ≤ 16777214) (bound : i < a.n)
    (ri : Symbolic.read known "physical_end@5453" = .ok (u64 i))
    (rn : Symbolic.read known "n@4773" = .ok (u64 a.n)) :
    ∃ after, readExec a m known physicalBody = .ok (after,.normal) ∧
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

def view (f : Frame) (s : State) : Config := ⟨s,f,[],[]⟩
def SearchInv (a : EntryInput) (m : Mem) (begin : Nat) (f : Frame) (s : State) (i : Nat) : Prop :=
  Source a (view f s) ∧ f.bindings.map (·.decl) = LaserFragment.fn_935.locals ∧
  CellDistinct f ∧ s.mem = m ∧ begin ≤ i ∧ i ≤ a.n ∧
  Inputs (view f s) [("physical_end@5453",u64 i),("n@4773",u64 a.n)]

private theorem invariant_checks {c : Config} (inv : SearchInv a m begin c.frame c.state i) :
    checkClauses c.frame c.state physicalAnn.invariants = .ok none := by
  rcases inv with ⟨src,shape,distinct,mem,lower,upper,reads⟩
  have ri := reads ("physical_end@5453",u64 i) (by simp)
  have rn := reads ("n@4773",u64 a.n) (by simp)
  dsimp only [view] at ri rn src
  have hn : a.n ≤ 16777214 := src.1.1.1
  simp (disch := omega) [physicalAnn,checkClauses,evalBool,eval,view,ri,rn,src.2,u64,
    unsigned_le,Value.asBool,Width.bits,Nat.mod_eq_of_lt,upper,
    show a.n ≤ a.n+64 from by omega,show a.n+64 < 2^64 from by omega,Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem rank_checks {c : Config} (inv : SearchInv a m begin c.frame c.state i) :
    checkClauses c.frame c.state physicalAnn.iterationInvariants = .ok none ∧
    checkClauses c.frame c.state physicalAnn.rankChecks = .ok none ∧
    physicalAnn.extraRanks = [] ∧ rankSign c.frame physicalAnn.rank = .ok .unsigned ∧
    eval c.frame c.state physicalAnn.rank = .ok (u64 (a.n-i)) := by
  rcases inv with ⟨src,shape,distinct,mem,lower,upper,reads⟩
  have ri := reads ("physical_end@5453",u64 i) (by simp)
  have rn := reads ("n@4773",u64 a.n) (by simp)
  dsimp only [view] at ri rn src
  have hn : a.n ≤ 16777214 := src.1.1.1
  simp [physicalAnn,checkClauses,evalBool,eval,view,ri,rn,u64,
    safe_size_sub a.n i upper (by omega),rankSign,unsigned_sub,ofNat64_sub a.n i (by omega) upper,
    Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem prepare_checked (a : EntryInput) (m : Mem) (begin : Nat) (c : Config) (i : Nat)
    (inv : SearchInv a m begin c.frame c.state i) :
    ∃ t, Checked lexerS3 a physicalPrep c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect keep c.frame c.state t.state ∧ SearchInv a m begin t.frame t.state i ∧
      evalBool t.frame t.state physicalCond = .ok (physicalTest a m i) := by
  rcases inv with ⟨src,shape,distinct,mem,lower,upper,reads⟩
  let known : Env := [("physical_end@5453",u64 i),("n@4773",u64 a.n)]
  obtain ⟨after,executed,ri,rn,test⟩ := prepare_exec a m i known src.1.1.1 upper (by rfl) (by rfl)
  rw [←mem] at executed
  obtain ⟨t,checked,frame,effect,agree,stack⟩ := execControlRead_sound lexerS3 a physicalPrep c
    shape distinct (agrees_of_inputs reads) (Scan.source_lengths src) (Scan.source_fetch src) executed
  have afterReads : Inputs (view t.frame t.state) [("physical_end@5453",u64 i),("n@4773",u64 a.n)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact agree _ _ ri
    · exact agree _ _ rn
  refine ⟨t,checked,frame,effect,⟨?_,by simpa only [frame] using shape,
    by simpa only [frame] using distinct,effect.1.2.1.trans mem,lower,upper,afterReads⟩,?_⟩
  · exact source_of_same_bytes src frame effect.1.2.1 effect.1.2.2.1
  · unfold evalBool
    rw [eval_sound agree (Scan.source_lengths (source_of_same_bytes src frame effect.1.2.1 effect.1.2.2.1)) _ _ test]
    rfl

private theorem advance_checked (a : EntryInput) (m : Mem) (begin : Nat) (c : Config) (i : Nat)
    (inv : SearchInv a m begin c.frame c.state i) (test : physicalTest a m i = true) :
    i < a.n ∧ ∃ t, Checked lexerS3 a physicalBody c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect keep c.frame c.state t.state ∧ SearchInv a m begin t.frame t.state (i+1) := by
  have inside : i < a.n := by
    have ht := test
    simp only [physicalTest,Bool.and_eq_true] at ht
    exact of_decide_eq_true ht.1
  rcases inv with ⟨src,shape,distinct,mem,lower,upper,reads⟩
  let known : Env := [("physical_end@5453",u64 i),("n@4773",u64 a.n)]
  obtain ⟨after,executed,ri,rn⟩ := advance_exec a m i known src.1.1.1 inside (by rfl) (by rfl)
  rw [←mem] at executed
  obtain ⟨t,checked,frame,effect,agree,stack⟩ := execControlRead_sound lexerS3 a physicalBody c
    shape distinct (agrees_of_inputs reads) (Scan.source_lengths src) (Scan.source_fetch src) executed
  refine ⟨inside,t,checked,frame,effect,source_of_same_bytes src frame effect.1.2.1 effect.1.2.2.1,
    by simpa only [frame] using shape,by simpa only [frame] using distinct,
    effect.1.2.1.trans mem,by omega,by omega,?_⟩
  intro nv member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl
  · exact agree _ _ ri
  · exact agree _ _ rn

theorem physical_search_checked (a : EntryInput) (c : Config) (begin : Nat)
    (src : Source a c) (live : LiveFrame LaserFragment.fn_935 c)
    (bound : begin < a.n)
    (reads : Inputs c [("physical_end@5453",u64 begin),("n@4773",u64 a.n)]) :
    ∃ t finish, Checked lexerS3 a physicalLoop c .normal [] t ∧ t.frame = c.frame ∧
      ReadEffect keep c.frame c.state t.state ∧ begin ≤ finish ∧ finish ≤ a.n ∧
      (finish = a.n ∨ byteAt a t.state.mem finish = 10) ∧
      begin < (if finish < a.n then finish+1 else a.n) ∧
      Inputs t [("physical_end@5453",u64 finish),("n@4773",u64 a.n)] := by
  have hn : a.n ≤ 16777214 := src.1.1.1
  let inv := SearchInv a c.state.mem begin
  have initial : inv c.frame c.state begin := ⟨src,live.shape,live.distinct,rfl,Nat.le_refl _,by omega,reads⟩
  obtain ⟨t,finish,path,finalInv,stopped,todo⟩ := cursor_while a physicalPrep physicalBody physicalCond physicalAnn
    a.n (by omega) (physicalTest a c.state.mem) inv
    (fun c i h => invariant_checks h) (prepare_checked a c.state.mem begin)
    (fun c i h => rank_checks h) (advance_checked a c.state.mem begin)
    c begin none (by omega) initial (Or.inl rfl)
  have checked : Checked lexerS3 a physicalLoop c .normal [] t :=
    checked_while_from_path lexerS3 a c physicalCond path todo
  obtain ⟨n,hp,hs,hm,frame,callers,effect⟩ := path
  rcases finalInv with ⟨src',shape,distinct,mem,lower,upper,reads⟩
  refine ⟨t,finish,checked,frame,effect,lower,upper,?_,?_,reads⟩
  · by_cases last : finish = a.n
    · exact Or.inl last
    · right
      have inside : finish < a.n := by omega
      have byte : c.state.mem (a.source+BitVec.ofNat 64 finish) = 10 := by
        simpa [physicalTest,inside] using stopped
      simp only [byteAt,mem,byte]
      rfl
  · split <;> omega

#print axioms physical_search_checked
end Validator.Showcase.FragmentV1.Lexer.RootPhysical
