import S4Shape.V2.ScanJoint.Trace

-- @ref LLP 0002.003#118-s4-the-route — retain the actual admission's empty traces between joint loop iterations.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

/-- No body is executed here. On the true branch both configurations stop at
their actual body task; on the false branch both stop at the natural return. -/
theorem admission_pair (o : ScanProgress.Origin) (h : Header o) :
    ∃ f v, PairedPath o h.frozen h.variant f v ∧
      Sync o f v h.current h.cursor ∧
      f.todo = (if h.cursor < o.finish then
        .stmt Scan.body :: ScanSplit.marker o.finish h.cursor (frozenTail o) else frozenTail o) ∧
      v.todo = (if h.cursor < o.finish then
        .stmt body :: marker o.finish h.cursor (variantTail o) else variantTail o) := by
  obtain ⟨f,read,inv,endRead,todo⟩ := Scan.loop_admission o.af
    {h.frozen with todo := frozenTail o} o.initial h.current o.start o.finish h.cursor o.available h.previous
    h.sync.frozenLive.shape h.sync.frozenLive.distinct h.sync.frozenInv h.sync.endRead h.decrease
  change ReadPath lexerS3 o.af Scan.scanReadonly
    {h.frozen with todo := ScanSplit.headTasks h.previous (frozenTail o)} f at read
  rw [Split.restore_todo h.frozenTodo] at read
  obtain ⟨n,steps,safe,immutable,frame,callers,readEffect⟩ := read
  have localEffect : ReadEffect (LaserFragment.fn_934.params.flatMap paramNames)
      h.frozen.frame h.frozen.state f.state := by
    simpa only [Scan.scan_readonly] using readEffect
  have effect : Effect LaserFragment.fn_934 h.frozen f (fun _ => False) :=
    effect_of_read h.sync.frozenLive frame callers localEffect
  have nextSync : Sync o f h.variant h.current h.cursor := by
    refine ⟨Split.live_after h.sync.frozenLive effect,h.sync.variantLive,
      inv,h.sync.flags,endRead,frame.trans h.sync.frozenFrame,h.sync.variantFrame,
      callers.trans h.sync.frozenCallers,h.sync.variantCallers,?_,h.sync.cursorRead,?_,
      h.sync.frozenEffect.trans ((effect.weaken (fun _ h => False.elim h)).allow_mutable (by simp)),
      h.sync.variantEffect,immutable_trans h.sync.frozenImmutable immutable,
      h.sync.variantImmutable,h.sync.contract,h.sync.pools⟩
    · intro name mem
      exact (effect.2.2.2.2.2.2.2.1 name mem (by simp)).trans (h.sync.formals name mem)
    · intro addr member
      obtain ⟨mem,init⟩ := h.sync.memory addr member
      exact ⟨(congrFun localEffect.1.2.1 addr).trans mem,
        (congrFun localEffect.1.2.2.1 addr).trans init⟩
  have target := target_admission code_rows h.sync h.previous (variantTail o) h.decrease
  rw [Split.restore_todo h.variantTodo] at target
  let todoV := if h.cursor < o.finish then .stmt body :: marker o.finish h.cursor (variantTail o)
    else variantTail o
  refine ⟨f,{h.variant with todo := todoV},⟨⟨n,steps,safe,immutable,frame,callers⟩,target,[],
      trace_nil_of_effect ⟨n,steps,safe,immutable,frame,callers⟩ effect,ScanMemory.Trace.refl _⟩,?_,todo,rfl⟩
  exact nextSync.with_todo f.todo todoV

#print axioms admission_pair
end S4Shape.V2.ScanJoint
