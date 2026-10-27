import SInline.ScanBody

-- @ref LLP 0002.003#118-s4-the-route — reuse the frozen admission prefix while executing the real substituted header.
namespace SInline.ScanAdmission
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.ScanProgress
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem frozen_admission (o : S4Shape.V2.ScanProgress.Origin) (h : S4Shape.V2.ScanProgress.Header o) :
    ∃ f, Path lexerS3 o.af h.frozen f ∧ Sync o f h.variant h.current h.cursor ∧
      f.todo = (if h.cursor < o.finish then
        .stmt Scan.body :: ScanSplit.marker o.finish h.cursor (frozenTail o) else frozenTail o) := by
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
  exact ⟨f,⟨n,steps,safe,immutable,frame,callers⟩,nextSync,todo⟩

 theorem body (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (h : ScanRelation.Header o entry)
    (inside : h.logical.cursor < o.finish) :
    ∃ b : ScanBody.Point o entry,
      ScanRelation.PairedPath o h.logical.frozen h.actual b.logical.frozen b.actual ∧
      b.logical.current = h.logical.current ∧ b.logical.cursor = h.logical.cursor := by
   obtain ⟨f,pathF,sync,todoF⟩ := frozen_admission o h.logical
   let oldTodo := .stmt S4Shape.V2.ScanProgress.body::S4Shape.V2.ScanProgress.marker o.finish h.logical.cursor (variantTail o)
   let newTodo := .stmt ScanCode.body::ScanCode.marker o.finish h.logical.cursor (ScanCode.tail entry)
   let v := {h.logical.variant with todo := oldTodo}
   let actual := {h.actual with todo := newTodo}
   let logical : S4Shape.V2.ScanProgress.BodyPoint o :=
     ⟨f,v,h.logical.current,h.logical.cursor,sync.with_todo f.todo oldTodo,inside,
       by simpa only [inside,ite_true] using todoF,rfl⟩
   have projected : v = ScanRelation.shadow entry actual oldTodo := by
     dsimp [v,actual,ScanRelation.shadow]
     rw [h.projected]
     rfl
   let b : ScanBody.Point o entry := ⟨logical,actual,projected,rfl,Split.live_todo h.live _,h.effect⟩
   refine ⟨b,⟨pathF,?_,Hoare.ByteEffect.refl _ _⟩,rfl,rfl⟩
   simpa only [inside,ite_true] using ScanHeader.target_admission o entry h

 theorem exit (o : S4Shape.V2.ScanProgress.Origin) (entry : Config) (h : ScanRelation.Header o entry)
    (outside : ¬h.logical.cursor < o.finish) :
    ∃ f v, ScanRelation.PairedPath o h.logical.frozen h.actual f v ∧ Returned f ∧ Returned v := by
   obtain ⟨f,pathF,sync,todoF⟩ := frozen_admission o h.logical
   let v := {h.actual with todo := ScanCode.tail entry}
   have pathV : Path inlineProgram o.av h.actual v := by
     simpa only [outside,ite_false] using ScanHeader.target_admission o entry h
   have todoF' : f.todo = frozenTail o := by simpa only [outside,ite_false] using todoF
   exact ⟨f,v,⟨pathF,pathV,Hoare.ByteEffect.refl _ _⟩,
     ⟨[.lit (u32 0)],o.frozen.todo,[u32 0],todoF',rfl⟩,
     ⟨[.lit (u32 0)],entry.todo,[u32 0],rfl,rfl⟩⟩

#print axioms body
#print axioms exit
end SInline.ScanAdmission
