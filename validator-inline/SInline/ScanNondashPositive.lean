import SInline.ScanIdentCall
import SInline.ScanIdentAssign
import SInline.ScanCommit
import SInline.ScanNondash
import S4Shape.V2.ScanJoint.IdentDirect

-- @ref LLP 0002.003#118-s4-the-route — complete the ordinary non-dash identifier arm through its actual cloned call, original result assignment and common emit/backedge.
namespace SInline.ScanNondashPositive
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false

private theorem word_at (o : S4Shape.V2.ScanProgress.Origin) (b : ScanBody.Point o entry)
    (sync : Sync o f v b.logical.current b.logical.cursor)
    (selected : ScanSplit.IdentPunct.identifierFlag
      (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) b.logical.cursor b.logical.cursor = true) :
    wordByte (byteAt o.af f.state.mem b.logical.cursor) = true := by
  have inside : b.logical.cursor < o.af.n+64 := by have := b.logical.inside; have := sync.finish_bound; omega
  have regionInside := region_offset_contains (Scan.sourceRegion o.af) (Scan.source_nowrap o.ready.1) b.logical.cursor inside
  have cByte := sync.frozenImmutable (Scan.sourceRegion o.af) (Scan.sourceRegion_member o.af) rfl _ regionInside
  have bByte := b.logical.sync.frozenImmutable (Scan.sourceRegion o.af) (Scan.sourceRegion_member o.af) rfl _ regionInside
  have sameByte := cByte.trans bByte.symm
  have letterOrUnderscore : letterByte (byteAt o.af b.logical.frozen.state.mem b.logical.cursor) = true ∨
      byteAt o.af b.logical.frozen.state.mem b.logical.cursor = 95 := by
    simpa [ScanSplit.IdentPunct.identifierFlag,byteAt,Bool.or_eq_true_iff] using selected
  have wordBefore : wordByte (byteAt o.af b.logical.frozen.state.mem b.logical.cursor) = true := by
    rcases letterOrUnderscore with letter | underscore
    · simp [wordByte,letter]
    · simp [wordByte,underscore]
  exact (congrArg (fun byte => wordByte byte.toNat) sameByte) ▸ wordBefore

 theorem candidate (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (p : ScanNondash.Point o entry b)
    (selected : ScanSplit.IdentPunct.identifierFlag
      (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) b.logical.cursor b.logical.cursor = true) :
    ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o p.frozen p.actual c.logical.frozen c.actual := by
  have protects : ∀ name ∈ Scan.scanKeep, name ∈ routeKeep := fun _ h => List.mem_append_left _ h
  let f1 := {p.frozen with todo := .stmt (identPair false) :: .stmt (identAssign false) :: commitRest false o b.logical}
  let v1 := {p.actual with todo := .stmt (ScanCode.rewrite (identPair true)) :: .stmt (ScanCode.rewrite (identAssign true)) :: ScanNondash.commitRest o entry b}
  have p1 : ScanRelation.PairedPath o p.frozen p.actual f1 v1 := ScanTasks.seq_pair o p.frozen p.actual
    (by change p.frozen.todo = .stmt (identifierArm false) :: _; simpa only [selected,ite_true] using p.frozenTodo)
    (by change p.actual.todo = .stmt (ScanCode.rewrite (identifierArm true)) :: _; simpa only [selected,ite_true] using p.actualTodo)
  let restF := .stmt (identCopy false) :: .stmt (identAssign false) :: commitRest false o b.logical
  let restV := .stmt (ScanCode.rewrite (identCopy true)) :: .stmt (ScanCode.rewrite (identAssign true)) :: ScanNondash.commitRest o entry b
  let f2 := {p.frozen with todo := .stmt (identChoice false) :: restF}
  let v2 := {p.actual with todo := .stmt (ScanCode.rewrite (identChoice true)) :: restV}
  have p2 : ScanRelation.PairedPath o f1 v1 f2 v2 := ScanTasks.seq_pair o f1 v1 rfl rfl
  have inputF : Inputs f2 [("vendor@1684",u64 b.logical.cursor),("i@1393",u64 b.logical.cursor)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact p.frozenVendor _ (by simp)
    · exact frozen_state_inputs p.sync nv (List.mem_append_right _ member)
  have inputV : Inputs v2 [("vendor@1684",u64 b.logical.cursor),("i@1393",u64 b.logical.cursor)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact p.actualVendor _ (by simp)
    · exact ProjectionObservations.reads _ _ _ _ p.live.distinct nv.1 nv.2 (p.sync.cursorRead nv member)
  have boundV : b.logical.cursor < 2^64 := by
    have := p.sync.finish_bound
    have : o.af.n ≤ 16777214 := p.sync.frozenInv.1.1.1.1
    have := p.sync.cursor_bound
    omega
  have boundC : b.logical.cursor < 2^64 := by
    have := p.sync.cursor_bound
    have := p.sync.finish_bound
    have : o.af.n ≤ 16777214 := p.sync.frozenInv.1.1.1.1
    omega
  obtain ⟨prepF,execF,testF⟩ := ident_choice_certificate false b.logical.cursor b.logical.cursor boundV boundC (Nat.le_refl _)
  obtain ⟨prepV,execV,testV⟩ := ident_choice_certificate true b.logical.cursor b.logical.cursor boundV boundC (Nat.le_refl _)
  obtain ⟨m,n,p3,s3,live3,effect3,_,_,todoM,todoN,keepsM,keepsN⟩ := ScanSelect.pair o entry f2 v2
    originFrame entryLive (Split.live_todo p.live _) (p.sync.with_todo f2.todo v2.todo) p.effect protects
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV) rfl rfl (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV) testF testV
  have carryM := carry_preserved p.frozenReads keepsM
  have carryN := carry_preserved p.actualReads keepsN
  let f4 := {m with todo := .stmt (identArgs false) :: .stmt (identCallTail false) :: restF}
  let v4 := {n with todo := .stmt (ScanCode.rewrite (identArgs true)) :: .stmt (ScanCode.rewrite (identCallTail true)) :: restV}
  have p4 : ScanRelation.PairedPath o m n f4 v4 := ScanTasks.seq_pair o m n
    (by change m.todo = .stmt (identNo false) :: _ at todoM; exact todoM)
    (by change n.todo = .stmt (ScanCode.rewrite (identNo true)) :: _ at todoN; exact todoN)
  have argsF : Inputs f4 [("i@1393",u64 b.logical.cursor),("end@1289",u64 o.finish)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact frozen_state_inputs s3 _ (by simp)
    · exact s3.endRead _ member
  have argsV : Inputs v4 [("i@1393",u64 b.logical.cursor),("end@1289",u64 o.finish)] :=
    fun nv member => ProjectionObservations.reads _ _ _ _ live3.distinct nv.1 nv.2 (s3.header_inputs nv member)
  obtain ⟨argsOutF,execF,readsF⟩ := ident_args_certificate false b.logical.cursor o.finish
  obtain ⟨argsOutV,execV,_⟩ := ident_args_certificate true b.logical.cursor o.finish
  obtain ⟨q,s,p5,s5,live5,effect5,agreeF,_,todoQ,todoS,keepsQ,keepsS⟩ := ScanControl.pair o entry f4 v4
    originFrame entryLive (Split.live_todo live3 _) (s3.with_todo f4.todo v4.todo) effect3 protects
    (Simple.agrees_of_inputs argsF) (Simple.agrees_of_inputs argsV) rfl rfl (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV)
  let callRestF := .stmt (identResult false) :: restF
  let callRestV := .stmt (ScanCode.rewrite (identResult true)) :: restV
  let cf := {q with todo := .stmt (identCall false) :: callRestF}
  let cv := {s with todo := .stmt (ScanCode.rewrite (identCall true)) :: callRestV}
  have p6 : ScanRelation.PairedPath o q s cf cv := ScanTasks.seq_pair o q s
    (by change q.todo = .stmt (identCallTail false) :: _ at todoQ; exact todoQ)
    (by change s.todo = .stmt (ScanCode.rewrite (identCallTail true)) :: _ at todoS; exact todoS)
  obtain ⟨x,y,next,p7,s7,live7,effect7,resultX,resultY,advance,upper,todoX,todoY,keepCallF,keepCallV⟩ :=
    ScanIdentCall.call o entry cf cv b.logical.current b.logical.cursor originFrame entryLive (Split.live_todo live5 _)
      (s5.with_todo cf.todo cv.todo) effect5 (inputs_of_agrees agreeF readsF) b.logical.inside
      (word_at o b (s5.with_todo cf.todo cv.todo) selected) rfl rfl
  have sourceKeep : ∀ name ∈ routeKeep, x.frame.read x.state name = cf.frame.read cf.state name := by
    intro name member
    apply keepCallF name
    intro same
    subst name
    have absent : "$callResult71" ∉ routeKeep := by decide +kernel
    exact absent member
  have targetKeep : ∀ name ∈ routeKeep, y.frame.read y.state name = cv.frame.read cv.state name := by
    intro name member
    exact keepCallV name ((by decide +kernel : ∀ name ∈ routeKeep, name ∈ Ident.callerReadonly) name member)
  have carryX := carry_preserved (carry_preserved carryM keepsQ) sourceKeep
  have carryY := carry_preserved (carry_preserved carryN keepsS) targetKeep
  obtain ⟨resultOutF,execF,readF⟩ := ident_result_certificate false next
  obtain ⟨resultOutV,execV,readV⟩ := ident_result_certificate true next
  obtain ⟨a,z,p8,s8,live8,effect8,agreeA,agreeZ,todoA,todoZ,keepsA,keepsZ⟩ := ScanControl.pair o entry x y
    originFrame entryLive live7 s7 effect7 protects
    (Simple.agrees_of_inputs resultX) (Simple.agrees_of_inputs resultY) todoX todoY (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV)
  have resultA : Inputs a [("$ifResult66",u64 next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeA _ _ readF
  have resultZ : Inputs z [("$ifResult66",u64 next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeZ _ _ readV
  obtain ⟨copyOutF,execF,readF⟩ := ident_copy_certificate false next
  obtain ⟨copyOutV,execV,readV⟩ := ident_copy_certificate true next
  obtain ⟨t,u,p9,s9,live9,effect9,agreeT,agreeU,todoT,todoU,keepsT,keepsU⟩ := ScanControl.pair o entry a z
    originFrame entryLive live8 s8 effect8 protects
    (Simple.agrees_of_inputs resultA) (Simple.agrees_of_inputs resultZ) todoA todoZ (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV)
  have assignmentF : Inputs t [("$assignmentRhs72",u64 next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeT _ _ readF
  have assignmentV : Inputs u [("$ifResult66",u64 next)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeU _ _ readV
  obtain ⟨candidate,p10⟩ := ScanIdentAssign.assign o entry b r t u s9 live9 effect9
    (carry_preserved (carry_preserved carryX keepsA) keepsT)
    (carry_preserved (carry_preserved carryY keepsZ) keepsU)
    assignmentF assignmentV advance upper todoT todoU
  exact ⟨candidate,p1.trans (p2.trans (p3.trans (p4.trans (p5.trans (p6.trans
    (p7.trans (p8.trans (p9.trans p10))))))))⟩

 theorem replay (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (p : ScanNondash.Point o entry b)
    (selected : ScanSplit.IdentPunct.identifierFlag
      (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) b.logical.cursor b.logical.cursor = true) :
    ∃ h : ScanRelation.Header o entry,
      ScanRelation.PairedPath o p.frozen p.actual h.logical.frozen h.actual ∧ b.logical.cursor < h.logical.cursor := by
  obtain ⟨c,prefix_⟩ := candidate o entry originFrame entryLive b r p selected
  obtain ⟨h,path,_,larger⟩ := ScanCommit.replay o entry originFrame entryLive b r c
  exact ⟨h,prefix_.trans path,larger⟩

#print axioms candidate
#print axioms replay
end SInline.ScanNondashPositive
