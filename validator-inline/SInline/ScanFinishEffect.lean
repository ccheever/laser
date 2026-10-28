import SInline.ScanFinished

-- @ref LLP 0002.003#118-s4-the-route — matching token refusals preserve the public result through read-only effects at internal cursors.
namespace SInline.ScanFinishEffect
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.V2
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem finish (sync : ScanProgress.Sync o f (PrivateProjection.config shapeScan.locals.length entry.state v) current cursor)
    (live : LiveFrame inlineScan v)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (effectF : Effect LaserFragment.fn_934 f t (fun _ => False))
    (effectV : Effect inlineScan v u (fun _ => False))
    (returns : ∃ code restF restV, t.todo = .stmt (.ret [.lit (u32 code)]) :: restF ∧
      u.todo = .stmt (.ret [.lit (u32 code)]) :: restV) : ScanFinished.Finished o entry t u := by
   refine ⟨returns,?_,?_,
     sync.frozenEffect.trans ((effectF.weaken (fun _ h => h.elim)).allow_mutable (by simp)),
     cumulative.trans ((effectV.weaken (fun _ h => h.elim)).allow_mutable (by simp))⟩
   · intro addr member
     obtain ⟨memory,initialized⟩ := sync.memory addr member
     obtain ⟨memF,initF⟩ := effectF.2.2.2.2.1 addr (by simp)
     obtain ⟨memV,initV⟩ := effectV.2.2.2.2.1 addr (by simp)
     exact ⟨memF.trans (memory.trans memV.symm),initF.trans (initialized.trans initV.symm)⟩
   · intro name member
     exact (effectF.2.2.2.2.2.2.2.1 name member (by simp)).trans
       ((sync.formals name member).trans
         ((PrivateProjection.named_read shapeScan inlineScan v entry.state scan_original_locals
           live.shape live.distinct name (ScanProjection.parameter_declarations name member)).trans
             (effectV.2.2.2.2.2.2.2.1 name (by rw [scan_params,ScanProgress.params_eq]; exact member) (by simp)).symm))

#print axioms finish
end SInline.ScanFinishEffect
