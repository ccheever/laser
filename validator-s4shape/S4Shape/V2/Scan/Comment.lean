import S4Shape.V2.Scan.CommentFront

/-!
[inferred] The two comment paths execute their own break and post-break checks,
then stop at the scan's pending return, in the scan's own frame.
-- @ref LLP 0002.003#118-s4-the-route — close the literal comment route without a completed-run premise.
-/
namespace S4Shape.V2.ScanProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem comment_break_checks (o : Origin) (b : BodyPoint o) (v : Config)
    (frame : v.frame = b.variant.frame)
    (effect : AllocReadEffect commentReadonly b.variant.frame b.variant.state v.state) :
    checkClauses v.frame v.state annotation.invariants = .ok none := by
  have hi : v.frame.read v.state "i@1393" = .ok (u64 b.cursor) := by
    rw [frame,effect.params "i@1393" (by simp [commentReadonly])]
    exact b.sync.header_inputs ("i@1393",u64 b.cursor) (by simp)
  have he : v.frame.read v.state "end@1289" = .ok (u64 o.finish) := by
    rw [frame,effect.params "end@1289" (by simp [commentReadonly,Scan.scan_params])]
    exact b.sync.header_inputs ("end@1289",u64 o.finish) (by simp)
  have hn : o.af.n ≤ 16777214 := b.sync.frozenInv.1.1.1.1
  have cur64 : b.cursor < 2^64 := by have := b.sync.cursor_bound; have := b.sync.finish_bound; omega
  have end64 : o.finish < 2^64 := by have := b.sync.finish_bound; omega
  have len64 : o.av.n+64 < 2^64 := by have := o.same.2.2.2.2.1; omega
  have ordered := b.sync.cursor_bound
  have finishBound : o.finish ≤ o.av.n+64 := by have := b.sync.finish_bound; have := o.same.2.2.2.2.1; omega
  have hi' : b.variant.frame.read v.state "i@1393" = .ok (u64 b.cursor) := by simpa only [frame] using hi
  have he' : b.variant.frame.read v.state "end@1289" = .ok (u64 o.finish) := by simpa only [frame] using he
  rw [annotation_eq]
  simp [expectedAnnotation,checkClauses,evalBool,eval,hi',he',frame,b.sync.variant_source,
    len64,u64,unsigned_le .w64,Value.asBool,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt cur64,Nat.mod_eq_of_lt end64,Nat.mod_eq_of_lt len64,ordered,finishBound,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem target_comment (o : Origin) (b : BodyPoint o)
    (comment : Comment (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1))) :
    ∃ v, Path shapeProgram o.av b.variant v ∧ Returned v := by
  have inside : b.cursor < o.av.n := by have := b.inside; have := b.sync.finish_bound; have := o.same.2.2.2.2.1; omega
  have hn : o.av.n ≤ 16777214 := by have hnF : o.af.n ≤ 16777214 := b.sync.frozenInv.1.1.1.1; have := o.same.2.2.2.2.1; omega
  have slash : b.variant.state.mem (o.av.source+BitVec.ofNat 64 b.cursor) = 47 := by
    apply BitVec.eq_of_toNat_eq
    exact (b.sync.byte_eq b.cursor (by have := b.inside; have := b.sync.finish_bound; omega)).symm.trans comment.2.1
  have look : b.variant.state.mem (o.av.source+BitVec.ofNat 64 (b.cursor+1)) = 47 := by
    apply BitVec.eq_of_toNat_eq
    exact (b.sync.byte_eq (b.cursor+1) (by have := b.inside; have := b.sync.finish_bound; omega)).symm.trans comment.2.2
  let c := {b.variant with todo := marker o.finish b.cursor (variantTail o)}
  let entry := {c with todo := .stmt leftTail :: .stmt rightTail :: c.todo}
  have source : VSource o.av entry := ⟨b.sync.contract,b.sync.variant_source,b.sync.source_initialized⟩
  have names : distinct (entry.frame.buffers.map (·.name)) = true := by
    dsimp only [entry,c]
    rw [b.sync.variantFrame]
    exact o.entries.variantBufferDistinct
  have rank : 0 < callRank entry.frame.function := by
    dsimp only [entry,c]
    rw [b.sync.variantLive.function,name_eq]
    decide
  have ranks : ∀ caller ∈ entry.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have greater := b.sync.variantLive.callers caller member
    have positive : 0 < callRank shapeScan.name := by rw [name_eq]; decide
    omega
  obtain ⟨v,checked,frame,effect,agree,stack⟩ := range_read_exec_sound entry
    b.sync.variantLive.shape b.sync.variantLive.distinct source names _ (v_source_fetch source)
    (Simple.agrees_of_inputs b.sync.cursorRead)
    (fun binding member => (b.sync.variantLive.bounds binding member).1)
    b.sync.variantLive.fresh rank ranks (comment_front_exec o.av b.variant.state.mem b.cursor hn inside slash look)
  have full : Checked shapeProgram o.av body c .breakLoop [] v := by
    rw [body_front_shape]
    exact checked_seq_exit (checked_seq_exit checked (by decide)) (by decide)
  obtain ⟨remaining,pending⟩ : ∃ rest, v.todo = .stmt .breakLoop :: rest := by
    cases full.segment with | breakLoop _ pending _ => exact ⟨_,pending⟩
  have nearest : loopExit false remaining = .ok (.loopBreak annotation :: variantTail o) := by
    have same := stack false
    simpa only [pending,entry,c,marker,loopExit,Bool.false_eq_true,↓reduceIte,Pure.pure,Except.pure] using same
  have breakStep : step shapeProgram v = .next {v with todo := .loopBreak annotation :: variantTail o} := by
    have next := step_breakLoop shapeProgram {v with todo := []} nearest
    simpa only [←pending] using next
  have leaveStep : step shapeProgram {v with todo := .loopBreak annotation :: variantTail o} =
      .next {v with todo := variantTail o} :=
    step_loopBreak shapeProgram {v with todo := variantTail o} (comment_break_checks o b v frame effect)
  have callers : v.callers = b.variant.callers := by cases full.segment <;> assumption
  have frontPath : Path shapeProgram o.av b.variant v := by
    have steps := full.segment.path
    have safe := full.safe
    change Steps shapeProgram _ {b.variant with todo := .stmt body :: marker o.finish b.cursor (variantTail o)} v at steps
    change AccessSafe shapeProgram o.av _ {b.variant with todo := .stmt body :: marker o.finish b.cursor (variantTail o)} at safe
    rw [Split.restore_todo b.variantTodo] at steps safe
    exact ⟨full.count,steps,safe,full.immutable,frame,callers⟩
  have exitPath := frontPath.trans ((Path.todoStep shapeProgram o.av v breakStep).trans
    (Path.todoStep shapeProgram o.av _ leaveStep))
  exact ⟨_,exitPath,⟨[.lit (u32 0)],o.variant.todo,[u32 0],rfl,rfl⟩⟩

theorem comment_route : Route Comment := by
  intro o b comment
  obtain ⟨v,pathV,returnedV⟩ := target_comment o b comment
  let c := {b.frozen with todo := ScanSplit.marker o.finish b.cursor (frozenTail o)}
  have slash : c.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) = 47 := BitVec.eq_of_toNat_eq comment.2.1
  have look : c.state.mem (o.af.source+BitVec.ofNat 64 (b.cursor+1)) = 47 := BitVec.eq_of_toNat_eq comment.2.2
  obtain ⟨f,n,steps,safe,immutable,_,_,effect,_,todo⟩ := Scan.Comment.body_exit o.af (helper_summaries o.af)
    c o.initial b.current o.start o.finish b.cursor o.available (frozenTail o)
    (Split.live_todo b.sync.frozenLive _) b.sync.frozenInv b.sync.endRead b.inside slash look rfl
  change Steps lexerS3 n {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (frozenTail o)} f at steps
  change AccessSafe lexerS3 o.af n {b.frozen with todo := .stmt Scan.body :: ScanSplit.marker o.finish b.cursor (frozenTail o)} at safe
  rw [Split.restore_todo b.frozenTodo] at steps safe
  exact Or.inl ⟨f,v,⟨n,steps,safe,immutable,effect.1,effect.2.1⟩,pathV,
    ⟨[.lit (u32 0)],o.frozen.todo,[u32 0],todo,rfl⟩,returnedV⟩

#print axioms target_comment
#print axioms comment_route
end S4Shape.V2.ScanProgress
