import S4Shape.V2.Prep.ScanCheckedCoverage
import S4Shape.V2.Prep.ScanSourceRows
import Validator.Showcase.LexerCore.ScanIdentPunct.Comment

-- @ref LLP 0002.003#118-s4-the-route — close the source comment exit by reusing S3's at-only front and preserving its exact pending break.
namespace S4Shape.Callee.ScanCoverage.Comment
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Scan ScanSplit Scan.Comment
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {start : Nat}

 theorem branch_checkpoint (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available) (inside : cursor < finish)
    (input : Inputs c [("c@1484",u8 47)])
    (nextSlash : c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = 47) :
    ∃ t, CoreRules.Checked lexerS3 a branch c .breakLoop [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      t.todo = .stmt .breakLoop :: c.todo := by
  let prepEntry := { c with todo := .branch (.local "$shortCircuitResult18") .breakLoop .skip :: c.todo }
  obtain ⟨p,prepared,pLive,pInv,pEffect,pFlag⟩ := preparation_checked a helpers prepEntry initial current
    start finish cursor available (Split.live_todo live _) inv inside input
  have trueFlag : Inputs p [("$shortCircuitResult18",.bool true)] := by
    simpa only [prepEntry,nextSlash,decide_true] using pFlag
  let breakEntry := { p with todo := c.todo }
  let t := { p with todo := .stmt .breakLoop :: c.todo }
  have breakPath : CoreRules.Checked lexerS3 a .breakLoop breakEntry .breakLoop [] t :=
    ⟨0,.breakLoop (.refl _) rfl rfl,trivial,CoreRules.immutable_refl lexerS3 a _⟩
  have checked : CoreRules.Checked lexerS3 a branch c .breakLoop [] t := by
    rw [branch_shape]
    exact CoreRules.checked_ite (.local "$shortCircuitResult18") prepared (ScanSplit.IdentPunct.local_bool trueFlag) breakPath
  refine ⟨t,checked,Split.live_todo pLive _,pInv,pEffect,?_⟩
  rfl

 theorem front_checkpoint (a : EntryInput) (helpers : HelperSummaries a) (c : Config)
    (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame LaserFragment.fn_934 c)
    (inv : ScanInvariant a c initial current start finish cursor available)
    (endRead : Inputs c [("end@1289",u64 finish)]) (inside : cursor < finish)
    (slash : c.state.mem (a.source+BitVec.ofNat 64 cursor) = 47)
    (nextSlash : c.state.mem (a.source+BitVec.ofNat 64 (cursor+1)) = 47) :
    ∃ t, CoreRules.Checked lexerS3 a front c .breakLoop [] t ∧ LiveFrame LaserFragment.fn_934 t ∧
      ScanInvariant a t initial current start finish cursor available ∧
      Effect LaserFragment.fn_934 c t (fun _ => False) ∧
      t.todo = .stmt .breakLoop :: .stmt afterComment :: .stmt captureBegin :: c.todo := by
  let frontEntry := c
  let frontRight : Stmt := .seq (.seq whitespaceBranchCode afterWhite) captureBegin
  let readEntry := { c with todo := .stmt frontRight :: frontEntry.todo }
  obtain ⟨r,readPath,readFrame,rLive,rInv,rEffect,readInputs⟩ := read_checked a readEntry initial current
    start finish cursor available (Split.live_todo live _) inv endRead inside
  have byteEq : (Value.bits .w8 (readEntry.state.mem (a.source+BitVec.ofNat 64 cursor))) = u8 47 := by
    rw [show readEntry.state.mem (a.source+BitVec.ofNat 64 cursor) = (47 : BitVec 8) from slash]
    rfl
  have slashInput : Inputs r [("c@1484",u8 47)] := by
    rw [byteEq] at readInputs
    exact readInputs
  let whiteEntry := { r with todo := .stmt afterWhite :: .stmt captureBegin :: frontEntry.todo }
  obtain ⟨w,whitePath,wLive,wInv,wEffect,wInput⟩ := whitespace_checked a whiteEntry initial current
    start finish cursor available (Split.live_todo rLive _) rInv slashInput
  have prefixEffect : Effect LaserFragment.fn_934 c w (fun _ => False) := rEffect.trans wEffect
  have mem : w.state.mem = c.state.mem := by
    funext addr
    exact (prefixEffect.2.2.2.2.1 addr (by simp)).1
  let branchEntry := { w with todo := .stmt afterComment :: .stmt captureBegin :: frontEntry.todo }
  obtain ⟨t,branchPath,afterLive,afterInv,branchEffect,stack⟩ := branch_checkpoint a helpers branchEntry initial current
    start finish cursor available (Split.live_todo wLive _) wInv inside wInput (by simpa only [branchEntry,mem] using nextSlash)
  have afterWhiteShape : afterWhite = .seq branch afterComment := rfl
  have afterWhitePath : CoreRules.Checked lexerS3 a afterWhite
      { w with todo := .stmt captureBegin :: frontEntry.todo } .breakLoop [] t := by
    rw [afterWhiteShape]
    exact CoreRules.checked_seq_exit branchPath (by decide)
  have whitePairPath : CoreRules.Checked lexerS3 a (.seq whitespaceBranchCode afterWhite)
      { r with todo := .stmt captureBegin :: frontEntry.todo } .breakLoop [] t :=
    CoreRules.checked_seq whitePath afterWhitePath
  have rightPath : CoreRules.Checked lexerS3 a frontRight { r with todo := frontEntry.todo } .breakLoop [] t :=
    CoreRules.checked_seq_exit whitePairPath (by decide)
  have frontPath : CoreRules.Checked lexerS3 a front frontEntry .breakLoop [] t := by
    rw [front_code]
    exact CoreRules.checked_seq readPath rightPath
  have effect : Effect LaserFragment.fn_934 c t (fun _ => False) := prefixEffect.trans branchEffect
  exact ⟨t,frontPath,afterLive,afterInv,effect,stack⟩

 theorem covered (ordinary : ∀ point, ¬ Relevant point → accept point) :
    CommentCovered accept a initial start finish available := by
  intro c current cursor rest live inv endRead inside slash nextSlash continuation
  let base := {c with todo := []}
  obtain ⟨raw,frontChecked,rawLive,rawInv,rawEffect,rawTodo⟩ := front_checkpoint a (helper_summaries a)
    base initial current start finish cursor available (Split.live_todo live _) inv endRead inside slash nextSlash
  let frontBase := {c with todo := .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo}
  have fullEffect : Effect LaserFragment.fn_934 frontBase raw (scanWrites a initial start finish) scanMutable :=
    (rawEffect.weaken (fun _ impossible => False.elim impossible)).allow_mutable (by simp)
  have frontPath := checked_no_relevant_path (Split.live_todo live frontBase.todo) ordinary
    (show flowCalls notRelevant front = true from by decide +kernel)
    (show prepStmtScoped 1 front = true from by decide +kernel) frontChecked fullEffect
  let target := {raw with todo := raw.todo ++ frontBase.todo}
  have path0 : ScanSplit.Path a initial start finish {c with todo := .stmt body :: c.todo}
      {c with todo := .stmt (.seq front bodyLeftTail) :: .stmt bodyRightTail :: c.todo} := by
    apply Split.Path.todoStep a (Split.live_todo live _)
    simpa only [body_front_code] using step_seq lexerS3 c (.seq front bodyLeftTail) bodyRightTail
  have path1 : ScanSplit.Path a initial start finish
      {c with todo := .stmt (.seq front bodyLeftTail) :: .stmt bodyRightTail :: c.todo}
      {frontBase with todo := .stmt front :: frontBase.todo} :=
    Split.Path.todoStep a (Split.live_todo live _) (step_seq lexerS3 {c with todo := .stmt bodyRightTail :: c.todo} front bodyLeftTail)
  have prefix_ := (Path.of_noAllocation ordinary path0 rfl).trans
    ((Path.of_noAllocation ordinary path1 rfl).trans frontPath)
  have pending : target.todo = .stmt .breakLoop ::
      (.stmt afterComment :: .stmt captureBegin :: .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo) := by
    simp only [target,rawTodo,base,frontBase,List.cons_append,List.nil_append]
  let stopped := {target with todo := .loopBreak annotation :: rest}
  have breakStep : step lexerS3 target = .next stopped := by
    have nearest : loopExit false (.stmt afterComment :: .stmt captureBegin :: .stmt bodyLeftTail :: .stmt bodyRightTail :: c.todo) =
        .ok (.loopBreak annotation :: rest) := by simp only [loopExit,continuation,marker,Bool.false_eq_true,ite_false]; rfl
    have law := CoreRules.step_breakLoop lexerS3 {target with todo := []} nearest
    simpa only [←pending] using law
  have breakPath : Path accept a initial start finish target stopped :=
    Path.of_noAllocation ordinary (Split.Path.todoStep a (Split.live_todo rawLive _) breakStep) rfl
  have afterEnd : Inputs target [("end@1289",u64 finish)] := by
    intro nv member
    have eq := List.mem_singleton.mp member
    subst nv
    have same := rawEffect.2.2.2.2.2.2.2.1 "end@1289" (by simp [LaserFragment.fn_934,paramNames]) (by simp)
    exact same.trans (endRead ("end@1289",u64 finish) (by simp))
  have reads : Inputs target [("i@1393",u64 cursor),("end@1289",u64 finish)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact rawInv.2.2.2.2.2.2.2.2.2.2.2.2.2.1 ("i@1393",u64 cursor) (by simp)
    · exact afterEnd _ (by simp)
  let output := {target with todo := rest}
  have leaveStep : step lexerS3 stopped = .next output :=
    CoreRules.step_loopBreak (ann := annotation) lexerS3 {target with todo := rest}
      (invariant_checks rawInv.1 cursor finish (by omega) rawInv.2.2.2.2.2.2.1 reads)
  have leavePath : Path accept a initial start finish stopped output :=
    Path.of_noAllocation ordinary (Split.Path.todoStep a (Split.live_todo rawLive _) leaveStep) rfl
  have allPath := prefix_.trans (breakPath.trans leavePath)
  exact ⟨output,allPath.count,allPath.steps,allPath.safe,allPath.immutable,Split.live_todo rawLive _,rawInv,
    rawEffect,afterEnd,rfl,allPath.covers⟩

 theorem source_comments (a : EntryInput) (entry : Config) (initial : LexState)
    (start finish available : Nat)
    (_entryReady : Entry LaserFragment.fn_934 entry entry)
    (_ready : ScanReady a entry initial start finish available)
    (_inputs : Inputs entry (initial.values "s@1319" ++
      [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)])) :
    CommentCovered (Accept a entry) a initial start finish available :=
  covered (accept_ordinary (a := a) (entry := entry))

#print axioms covered
#print axioms source_comments
end S4Shape.Callee.ScanCoverage.Comment
