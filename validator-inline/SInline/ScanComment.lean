import SInline.ScanWhite
import SInline.Ident.ExtendRead
import S4Shape.V2.ScanValues.Comment

-- @ref LLP 0002.003#118-s4-the-route — execute the actual read-only comment path, including its direct at call and local break.
namespace SInline.ScanComment
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem body_checked (b : ScanBody.Point o entry)
    (comment : S4Shape.V2.ScanProgress.Comment
      (byteAt o.af b.logical.frozen.state.mem b.logical.cursor)
      (byteAt o.af b.logical.frozen.state.mem (b.logical.cursor+1))) :
    ∃ t, Checked inlineProgram o.av ScanCode.body
      {b.actual with todo := ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)}
      .breakLoop [] t ∧ t.frame = b.actual.frame ∧
      Hoare.AllocReadEffect Scan.scanReadonly b.actual.frame b.actual.state t.state ∧
      Inputs t [("i@1393",u64 b.logical.cursor)] ∧
      (∀ mode, loopExit mode t.todo =
        loopExit mode (ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry))) := by
  let base := {b.actual with todo := ScanCode.marker o.finish b.logical.cursor (ScanCode.tail entry)}
  let start := {base with todo := .stmt ScanWhite.left:: .stmt ScanWhite.right::base.todo}
  obtain ⟨bad,inputs⟩ := S4Shape.V2.ScanValues.White.target_inputs b.logical
  have actualInputs : Inputs b.actual (Scan.scanEnv b.logical.current b.logical.cursor o.finish bad) :=
    fun nv member => ScanBody.reads b nv.1 _ (inputs nv member)
  have cursorBound : b.logical.cursor < o.af.n+64 := by have := b.logical.sync.finish_bound; have := b.logical.inside; omega
  have nextBound : b.logical.cursor+1 < o.af.n+64 := by have := b.logical.sync.finish_bound; have := b.logical.inside; omega
  have frozenSlash : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor) = 47 :=
    BitVec.eq_of_toNat_eq comment.2.1
  have frozenNext : b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 (b.logical.cursor+1)) = 47 :=
    BitVec.eq_of_toNat_eq comment.2.2
  have slash : b.actual.state.mem (o.av.source+BitVec.ofNat 64 b.logical.cursor) = 47 := by
    have prior := (b.logical.sync.source_bytes b.logical.cursor cursorBound).1.symm.trans
      frozenSlash
    rw [b.projected] at prior
    exact prior
  have nextSlash : b.actual.state.mem (o.av.source+BitVec.ofNat 64 (b.logical.cursor+1)) = 47 := by
    have prior := (b.logical.sync.source_bytes (b.logical.cursor+1) nextBound).1.symm.trans
      frozenNext
    rw [b.projected] at prior
    exact prior
  have source : Ident.Primitive.VSource o.av start := ScanResources.source_view b
  have rank : 0 < callRank start.frame.function := by
    change 0 < callRank b.actual.frame.function
    rw [b.live.function]
    decide
  have ranks : ∀ caller ∈ start.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have upper := b.live.callers caller member
    have scanRank : callRank inlineScan.name = 3 := rfl
    omega
  have executed := S4Shape.V2.ScanValues.Comment.front_exec o.av b.actual.state.mem b.logical.current
    b.logical.cursor o.finish bad
    (by have : o.af.n ≤ 16777214 := b.logical.sync.frozenInv.1.1.1.1; have := o.same.2.2.2.2.1; omega)
    b.logical.inside (by have := b.logical.sync.finish_bound; have := o.same.2.2.2.2.1; omega) slash nextSlash
  have executed' := Ident.ExtendRead.control S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan
    Scan.scanReadonly o.av b.actual.state.mem "i@1393" "$callResult22" ⟨"lexer.lsr",68,19,[]⟩
    (Hoare.Symbolic.byteFetch "b" o.av.source (o.av.n+64) b.actual.state.mem) _ _ _ _ executed
  obtain ⟨t,checked,frame,effect,agree,stack⟩ := Ident.Primitive.range_read_exec_sound start
    b.live.shape b.live.distinct source (ScanResources.names b)
    (Hoare.Symbolic.byteFetch "b" o.av.source (o.av.n+64) b.actual.state.mem)
    (S4Shape.Callee.sourceView_fetch Ident.Primitive.interface source) (Simple.agrees_of_inputs actualInputs)
    (fun binding member => (b.live.bounds binding member).1) b.live.fresh rank ranks executed'
  have inner : Checked inlineProgram o.av (.seq S4Shape.V2.ScanValues.White.front ScanWhite.left)
      {base with todo := .stmt ScanWhite.right::base.todo} .breakLoop [] t :=
    checked_seq_exit checked (by decide)
  have outer : Checked inlineProgram o.av ScanCode.body base .breakLoop [] t := by
    rw [ScanWhite.body_shape]
    exact checked_seq_exit inner (by decide)
  refine ⟨t,outer,frame,effect,?_,?_⟩
  · intro nv member
    rcases List.mem_singleton.mp member with rfl
    apply agree
    simp [S4Shape.V2.ScanValues.Comment.outputEnv,Scan.scanEnv,LexState.values,Hoare.Symbolic.read,Option.toExcept]
  · intro mode
    simpa only [start,base,loopExit] using stack mode

#print axioms body_checked
end SInline.ScanComment
