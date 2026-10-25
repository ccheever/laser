import Validator.Showcase.LexerCore.ScanIdentPunct.CommentPath
import Validator.Showcase.LexerCore.ScanRead
import Validator.Showcase.LexerCore.ScanIdentPunct.Column

/-!
[inferred] Execute the common front, rejecting the two outer early-exit cases
already excluded by BodyReady, and arrive at the frozen vendor setup.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — the exact token-routing entry boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def initEnv (cursor : Nat) : Env := [("$initializer25",u64 cursor),("i@1393",u64 cursor)]
def captureInput (cursor base : Nat) : Env := [("$initializer25",u64 cursor),("s@1319.base",u64 base)]
def captureEnv (cursor base : Nat) : Env :=
  [("$rhs27",u64 base),("$lhs26",u64 cursor),("begin@1610",u64 cursor)] ++ captureInput cursor base

theorem initialize_exec (cursor : Nat) :
    Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths [("i@1393",u64 cursor)]
      initializeBegin = .ok (initEnv cursor,none) := by
  rw [initialize_shape]
  exact Symbolic.pure_assign rfl decl_28 (by simp [scanKeep,scanReadonly]) rfl

theorem capture_exec (cursor base : Nat) :
    Symbolic.exec LaserFragment.fn_934.locals scanKeep Symbolic.noLengths (captureInput cursor base)
      captureBegin = .ok (captureEnv cursor base,none) := by
  rw [capture_shape]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read_cons,captureInput,captureEnv,scanKeep,scanReadonly,u64,
    Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem front_path (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat) (rest : List Task)
    (ready : BodyReady a initial current start finish cursor available rest c) :
    ∃ t, Path a initial start finish { c with todo := .stmt body::c.todo } t ∧
      LiveFrame LaserFragment.fn_934 t ∧ ScanInvariant a t initial current start finish cursor available ∧
      Inputs t [("c@1484",.bits .w8 (c.state.mem (a.source+BitVec.ofNat 64 cursor))),
        ("begin@1610",u64 cursor),("end@1289",u64 finish),("bad_col@1360",u32 (cursor-initial.base+1))] ∧
      t.todo = .stmt bodyRightTail::c.todo := by
  rcases ready with ⟨live,inv,flags,initialBounds,endRead,inside,nonspace,noncomment,todo⟩
  let c0 := { c with todo := .stmt body::c.todo }
  have c0Live := Split.live_todo live (.stmt body::c.todo)
  have p0 := seq_path a c0 initial start finish (.seq front bodyLeftTail) bodyRightTail c.todo c0Live
    (by rw [←body_front_code])
  let c1 := { c with todo := .stmt (.seq front bodyLeftTail)::.stmt bodyRightTail::c.todo }
  have p1 := seq_path a c1 initial start finish front bodyLeftTail (.stmt bodyRightTail::c.todo)
    (Split.live_todo live _) rfl
  let c2 := { c with todo := .stmt front::.stmt bodyLeftTail::.stmt bodyRightTail::c.todo }
  have p2 := seq_path a c2 initial start finish readPrefixCode frontRight (.stmt bodyLeftTail::.stmt bodyRightTail::c.todo)
    (Split.live_todo live _) (by rw [←front_right_shape])
  let readRest := .stmt frontRight::.stmt bodyLeftTail::.stmt bodyRightTail::c.todo
  let readStart := { c with todo := .stmt readPrefixCode::readRest }
  obtain ⟨r,readPath,readFrame,rLive,rInv,rEffect,rInput⟩ := read_checked a { c with todo := readRest } initial current
    start finish cursor available (Split.live_todo live _) inv endRead inside
  have readSteps := checked_path a readStart r initial start finish readPrefixCode readRest rfl readPath rEffect
  have rTodo : r.todo = readRest := by cases readPath.segment <;> assumption
  let whitePair := Stmt.seq whitespaceBranchCode afterWhite
  let commonRest := .stmt bodyLeftTail::.stmt bodyRightTail::c.todo
  have p3 := seq_path a r initial start finish whitePair captureBegin commonRest rLive rTodo
  let r0 := { r with todo := .stmt whitePair::.stmt captureBegin::commonRest }
  have p4 := seq_path a r0 initial start finish whitespaceBranchCode afterWhite (.stmt captureBegin::commonRest)
    (Split.live_todo rLive _) rfl
  let r1 := { r with todo := .stmt whitespaceBranchCode::.stmt afterWhite::.stmt captureBegin::commonRest }
  let byte := c.state.mem (a.source+BitVec.ofNat 64 cursor)
  obtain ⟨w,pWhite,wLive,wFrame,wEff,wAgree,wTodo⟩ := pure_path a scanKeep protects_scan r1 initial start finish
    whitespaceBranchCode (.stmt afterWhite::.stmt captureBegin::commonRest) _ _ (Split.live_todo rLive _)
    (agrees_of_inputs rInput) rfl (white_exec byte nonspace)
  have wInv := invariant_of_local rInv wFrame wEff
  have wInput : Inputs w [("c@1484",.bits .w8 byte)] := by
    apply inputs_of_agrees wAgree
    simp [whiteEnv,Symbolic.read_cons]
  have rMem : r.state.mem = c.state.mem := by
    funext addr; exact (rEffect.2.2.2.2.1 addr (by simp)).1
  have wMem : w.state.mem = c.state.mem := wEff.2.1.trans rMem
  have p5 := seq_path a w initial start finish Comment.branch initializeBegin (.stmt captureBegin::commonRest)
    wLive (by simpa only [after_white_shape] using wTodo)
  let w0 := { w with todo := .stmt Comment.branch::.stmt initializeBegin::.stmt captureBegin::commonRest }
  have notComment : byte = 47 → w0.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) ≠ 47 := by
    intro eq nextEq
    apply noncomment
    constructor
    · change byte.toNat = 47
      rw [eq]; rfl
    · change (c.state.mem (a.source+BitVec.ofNat 64 (cursor+1))).toNat = 47
      rw [show c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = 47 from by simpa only [w0,wMem] using nextEq]
      rfl
  obtain ⟨k,pComment,kLive,kInv,kInput,kTodo⟩ := comment_path a helpers w0 initial current start finish cursor available
    byte (.stmt initializeBegin::.stmt captureBegin::commonRest) (Split.live_todo wLive _) wInv inside wInput notComment rfl
  let ro := scanKeep++["c@1484"]
  have kCursor : Inputs k [("i@1393",u64 cursor)] := by
    intro nv hm; simp only [List.mem_singleton] at hm; subst nv
    exact kInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp)
  have initExec := (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals Symbolic.noLengths initializeBegin
    (by simp [Avoids,initialize_shape]) [("i@1393",u64 cursor)]).trans (initialize_exec cursor)
  obtain ⟨l,pInit,lLive,lFrame,lEff,lAgree,lTodo⟩ := pure_path a ro (protects_extra _) k initial start finish initializeBegin
    (.stmt captureBegin::commonRest) _ _ kLive (agrees_of_inputs kCursor) kTodo initExec
  have lInv := invariant_local kInv lFrame lEff
  have lInput := inputs_local kInput lFrame lEff (by simp [ro])
  have captureInputs : Inputs l (captureInput cursor current.base) := by
    intro nv hm
    simp only [captureInput,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact lAgree "$initializer25" (u64 cursor) rfl
    · exact lInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 _ (by simp [LexState.values])
  have captureRun := (exec_protect ["c@1484"] scanKeep LaserFragment.fn_934.locals Symbolic.noLengths captureBegin
    (by simp [Avoids,capture_shape]) (captureInput cursor current.base)).trans (capture_exec cursor current.base)
  obtain ⟨m,pCapture,mLive,mFrame,mEff,mAgree,mTodo⟩ := pure_path a ro (protects_extra _) l initial start finish captureBegin
    commonRest _ _ lLive (agrees_of_inputs captureInputs) lTodo captureRun
  have mInv := invariant_local lInv mFrame mEff
  have mInput := inputs_local lInput mFrame mEff (by simp [ro])
  have mArgs : Inputs m [("$lhs26",u64 cursor),("$rhs27",u64 current.base)] := by
    apply inputs_of_agrees mAgree
    simp [captureEnv,Symbolic.read_cons]
  have prefixPath := p0.trans p1
  have prefixPath := prefixPath.trans p2
  have prefixPath := prefixPath.trans readSteps
  have prefixPath := prefixPath.trans p3
  have prefixPath := prefixPath.trans p4
  have prefixPath := prefixPath.trans pWhite
  have prefixPath := prefixPath.trans p5
  have prefixPath := prefixPath.trans pComment
  have prefixPath := prefixPath.trans pInit
  have prefixPath := prefixPath.trans pCapture
  have mCarry : Inputs m [("c@1484",.bits .w8 byte),("begin@1610",u64 cursor),("end@1289",u64 finish)] := by
    intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl | rfl
    · exact mInput ("c@1484",.bits .w8 byte) (by simp)
    · exact mAgree "begin@1610" (u64 cursor) (by simp [captureEnv,Symbolic.read_cons])
    · have allPath := prefixPath
      have h := allPath.effect.2.2.2.2.2.2.2.1 "end@1289" (by rw [scan_readonly]; simp [scanReadonly]) (by simp [scanMutable])
      exact h.trans (endRead ("end@1289",u64 finish) (by simp))
  obtain ⟨t,pColumn,tLive,tInv,tInputs,tTodo⟩ := column_path a m initial current start finish cursor available byte
    (.stmt bodyRightTail::c.todo) mLive mInv initialBounds.2 mArgs mCarry mTodo
  exact ⟨t,prefixPath.trans pColumn,tLive,tInv,tInputs,tTodo⟩

#print axioms front_path
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.IdentPunct
