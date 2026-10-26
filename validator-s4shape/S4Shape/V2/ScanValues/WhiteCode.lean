import S4Shape.V2.ScanValues.ReturnSites
import S4Shape.V2.ScanValues.LockstepControl
import Validator.Showcase.LexerCore.ScanWhitespace

-- @ref LLP 0002.003#118-s4-the-route — certify only the literal whitespace load, test, increment and continue.
namespace S4Shape.V2.ScanValues.White
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def front : Stmt := subtree shapeScan.body "RLBLL".toList
def readPrefix : Stmt := subtree shapeScan.body "RLBLLL".toList
def branch : Stmt := subtree shapeScan.body "RLBLLRLL".toList
def prep : Stmt := subtree shapeScan.body "RLBLLRLLP".toList
def advance : Stmt := subtree shapeScan.body "RLBLLRLLT".toList
def afterWhite : Stmt := subtree shapeScan.body "RLBLLRLR".toList
def captureBegin : Stmt := subtree shapeScan.body "RLBLLRR".toList

def condition : Expr := .orElse
  (.binary .eq .unsigned (.local "c@1484") (.lit (u8 32)))
  (.binary .eq .unsigned (.local "c@1484") (.lit (u8 9)))

theorem front_shape : front = .seq readPrefix (.seq (.seq branch afterWhite) captureBegin) := rfl
theorem branch_shape : branch = .ite prep condition advance .skip := rfl

theorem read_prefix_shape : readPrefix =
    .seq (.seq .skip (.guard (.binary .lt .unsigned (.local "i@1393") (.len "b"))
        ⟨"lexer.lsr",63,13,[]⟩ "E_INDEX_OUT_OF_RANGE"))
      (.seq (.load "$loadField4" "b" (.local "i@1393") "value"
        (.guard ⟨"lexer.lsr",63,13,[]⟩ "E_INDEX_OUT_OF_RANGE"))
        (.seq .skip (.assign "c@1484" (.local "$loadField4")))) := rfl

theorem advance_shape : advance = .seq (.seq .skip .skip)
    (.seq (.guard (.safe .add .unsigned (.local "i@1393") (.lit (u64 1))
      0 9007199254740991) ⟨"lexer.lsr",65,7,[]⟩ "E_OVERFLOW")
      (.seq (.assign "i@1393" (.binary .add .unsigned (.local "i@1393") (.lit (u64 1))))
        .continueLoop)) := rfl

@[simp] theorem load_decl : shapeScan.locals.find? (fun d => decide (d.name = "$loadField4")) =
    some ⟨"$loadField4",.int .w8 .unsigned .machine,"$loadField4"⟩ := rfl
@[simp] theorem char_decl : shapeScan.locals.find? (fun d => decide (d.name = "c@1484")) =
    some ⟨"c@1484",.int .w8 .unsigned .machine,"c@1484"⟩ := rfl
@[simp] theorem cursor_decl : shapeScan.locals.find? (fun d => decide (d.name = "i@1393")) =
    some ⟨"i@1393",.int .w64 .unsigned .size,"i@1393"⟩ := rfl

def readEnv (s : LexState) (cursor finish bad : Nat) (byte : BitVec 8) : Symbolic.Env :=
  [("c@1484",.bits .w8 byte),("$loadField4",.bits .w8 byte)] ++ Scan.scanEnv s cursor finish bad

theorem read_prefix_exec (a : EntryInput) (m : Mem) (s : LexState)
    (cursor finish bad : Nat) (hn : a.n ≤ 16777214) (inside : cursor < finish) (bound : finish ≤ a.n) :
    Scan.scanExec shapeScan.locals a m (Scan.scanEnv s cursor finish bad) readPrefix =
      .ok (readEnv s cursor finish bad (m (a.source+BitVec.ofNat 64 cursor)),.normal) := by
  have loadBound : cursor < a.n+64 := by omega
  rw [read_prefix_shape]
  simp (disch := omega) [loadBound,Scan.scanExec,readEnv,Scan.scanEnv,LexState.values,
    Scan.scanReadonly,execControl,controlReadAtom,Symbolic.eval,Symbolic.read,List.find?,
    Scan.sourceLengths,byteFetch,u64,Ty.accepts,Value.asNat,Value.asBool,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq,unsigned_lt,
    Width.bits,Nat.mod_eq_of_lt]

/-- The collapsed preparation still executes its fact at its original site. -/
theorem prep_exec (a : EntryInput) (m : Mem) (env : Symbolic.Env) :
    Scan.scanExec shapeScan.locals a m env prep = .ok (env,.normal) := rfl

theorem condition_eval (env : Symbolic.Env) (byte : BitVec 8)
    (readByte : Symbolic.read env "c@1484" = .ok (.bits .w8 byte))
    (space : byte = 32 ∨ byte = 9) :
    Symbolic.eval env (Scan.sourceLengths a) condition = .ok (.bool true) := by
  rcases space with rfl | rfl <;>
    simp [condition,Symbolic.eval,readByte,u8,unsigned_eq,Value.asBool,
      Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem advance_exec (a : EntryInput) (m : Mem) (env : Symbolic.Env) (cursor : Nat)
    (readCursor : Symbolic.read env "i@1393" = .ok (u64 cursor))
    (bound : cursor+1 ≤ 9007199254740991) :
    Scan.scanExec shapeScan.locals a m env advance =
      .ok (("i@1393",u64 (cursor+1))::env,.continueLoop) := by
  rw [advance_shape]
  have safe := safe_size_add cursor 1 bound
  have sum := Scan.size_increment_value cursor
  simp [Scan.scanExec,execControl,Symbolic.eval,readCursor,u64,safe,sum,Scan.scanReadonly,
    unsigned_add,Width.bits,←BitVec.ofNat_add,Ty.accepts,Value.asBool,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem branch_exec (a : EntryInput) (m : Mem) (s : LexState) (cursor finish bad : Nat)
    (byte : BitVec 8) (bound : cursor+1 ≤ 9007199254740991) (space : byte = 32 ∨ byte = 9) :
    Scan.scanExec shapeScan.locals a m (readEnv s cursor finish bad byte) branch =
      .ok (("i@1393",u64 (cursor+1))::readEnv s cursor finish bad byte,.continueLoop) := by
  have prepare := prep_exec a m (readEnv s cursor finish bad byte)
  have test := condition_eval (a := a) (readEnv s cursor finish bad byte) byte (by rfl) space
  have advanceRun := advance_exec a m (readEnv s cursor finish bad byte) cursor
    (by simp [readEnv,Scan.scanEnv,LexState.values,Symbolic.read,Option.toExcept]) bound
  rw [branch_shape]
  exact Lockstep.control_ite_true prepare test advanceRun

theorem front_exec (a : EntryInput) (m : Mem) (s : LexState) (cursor finish bad : Nat)
    (hn : a.n ≤ 16777214) (inside : cursor < finish) (bound : finish ≤ a.n)
    (white : spaceByte (byteAt a m cursor) = true) :
    ∃ env', Scan.scanExec shapeScan.locals a m (Scan.scanEnv s cursor finish bad) front =
      .ok (env',.continueLoop) ∧
      (∀ nv ∈ s.values "s@1319" ++ [("i@1393",u64 (cursor+1)),
        ("end@1289",u64 finish),("bad_col@1360",u32 bad)],
        Symbolic.read env' nv.1 = .ok nv.2) := by
  have space : m (a.source+BitVec.ofNat 64 cursor) = 32 ∨ m (a.source+BitVec.ofNat 64 cursor) = 9 := by
    have : byteAt a m cursor = 32 ∨ byteAt a m cursor = 9 := by
      simpa only [spaceByte,Bool.or_eq_true,beq_iff_eq] using white
    exact this.elim (fun h => Or.inl (BitVec.eq_of_toNat_eq h)) (fun h => Or.inr (BitVec.eq_of_toNat_eq h))
  let byte := m (a.source+BitVec.ofNat 64 cursor)
  refine ⟨("i@1393",u64 (cursor+1))::readEnv s cursor finish bad byte,?_,?_⟩
  · have loadRun := read_prefix_exec a m s cursor finish bad hn inside bound
    have branchRun := branch_exec a m s cursor finish bad byte (by omega) space
    rw [front_shape]
    exact cert_seq loadRun (Lockstep.seq_continue (Lockstep.seq_continue branchRun))
  · intro nv member
    simp [LexState.values] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;>
      simp [readEnv,Scan.scanEnv,LexState.values,Symbolic.read,Option.toExcept]

#print axioms read_prefix_exec
#print axioms prep_exec
#print axioms front_exec
end S4Shape.V2.ScanValues.White
