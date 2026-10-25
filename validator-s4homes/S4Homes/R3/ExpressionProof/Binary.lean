import S4Homes.R3.ExpressionProof.Configured
import S4Homes.R3.ExpressionProof.Reload
import S4Homes.R3.ExpressionProof.Induction

/-!
[observed] Adapted from `Simulation/Expressions/Binary.lean`; S3 remains unchanged.
[inferred] Binary evaluation splits the actual image into LHS, spill, RHS
and reload/operator suffix. The RHS preserves the already initialized LHS slot.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — generic binary simulation preserves recursive evaluation order.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
open Showcase.FragmentV1 FragmentV1Alloc Recipe
open Encode (Item Label)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem binary_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (op : BinOp) (sign : Signedness) (lhs rhs : Expr)
    (ihl : CorrectFor p image lhs) (ihr : CorrectFor p image rhs) :
    CorrectFor p image (.binary op sign lhs rhs) := by
  intro a ir s ctx depth start finish value hc hd hs hpc heval
  have hdepth := depth_bound image ctx depth (.binary op sign lhs rhs) start finish hs
  have hnot : ¬ (op == .div || op == .rem) = true := by
    intro hbad
    obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
    have hfail : ExpressionProof.expression ctx depth (.binary op sign lhs rhs) =
        throw (.unsupported "integer division/remainder") := by
      rw [ExpressionProof.expression.eq_def]
      simp only [show ¬ depth ≥ 64 by omega,ite_false,hbad,ite_true]
      rfl
    rw [hfail] at hb
    cases hb
  have hdiv : op ≠ .div := by intro he; subst op; exact hnot (by decide)
  have hrem : op ≠ .rem := by intro he; subst op; exact hnot (by decide)
  have hexpr : ExpressionProof.expression ctx depth (.binary op sign lhs rhs) = (do
      ExpressionProof.expression ctx (depth+1) lhs
      FragmentV1Alloc.slot false 0 ctx.frame ctx.frame.temporaries[depth]!
      ExpressionProof.expression ctx (depth+1) rhs
      FragmentV1Alloc.move 1 0
      FragmentV1Alloc.slot true 0 ctx.frame ctx.frame.temporaries[depth]!
      let ty ← Certificate.expressionType ctx lhs
      binaryAction ty op sign) := by
    rw [ExpressionProof.expression.eq_def]
    simp only [show ¬ depth ≥ 64 by omega,ite_false,hnot,ite_false]
    cases op <;> rfl
  let prefix_ : Build Unit := do
    ExpressionProof.expression ctx (depth+1) lhs
    FragmentV1Alloc.slot false 0 ctx.frame ctx.frame.temporaries[depth]!
    ExpressionProof.expression ctx (depth+1) rhs
    FragmentV1Alloc.move 1 0
    FragmentV1Alloc.slot true 0 ctx.frame ctx.frame.temporaries[depth]!
  obtain ⟨ty,hty⟩ : ∃ ty, Certificate.expressionType ctx lhs = .ok ty := by
    obtain ⟨fresh,output,_,_,_,hb,_⟩ := hs
    rw [hexpr] at hb
    have hgroup : ExpressionProof.expression ctx depth (.binary op sign lhs rhs) =
        (do prefix_; let ty ← Certificate.expressionType ctx lhs; binaryAction ty op sign) := by
      rw [hexpr]
      simp only [prefix_,bind_assoc]
    have hh : (do prefix_; let ty ← Certificate.expressionType ctx lhs; binaryAction ty op sign).run {fresh} = .ok ((),output) := by
      simpa only [prefix_,bind_assoc] using hb
    exact builder_type _ _ _ _ _ hh
  simp only [Showcase.FragmentV1.eval] at heval
  obtain ⟨left,hleftSource,hrest⟩ := bind_success (Showcase.FragmentV1.eval ir.frame ir.state lhs) _ value heval
  obtain ⟨right,hrightSource,hvalue⟩ := bind_success (Showcase.FragmentV1.eval ir.frame ir.state rhs) _ value hrest
  have hshape := type_correct p candidate image h a ir s ctx hc hd lhs ty left hty hleftSource
  obtain ⟨tail,haTail,hpTail,hvTail⟩ := binary_result ty op sign left right value hdiv hrem hshape hvalue
  let store : Build Unit := FragmentV1Alloc.slot false 0 ctx.frame ctx.frame.temporaries[depth]!
  let reload : Build Unit := do
    FragmentV1Alloc.move 1 0
    FragmentV1Alloc.slot true 0 ctx.frame ctx.frame.temporaries[depth]!
    binaryAction ty op sign
  have hreload : Framed reload := by
    apply (Framed.of_actionCode _ _ (action_move 1 0)).bind
    intro _
    exact (Framed.slot true 0 ctx.frame _).bind (fun _ => Framed.of_actionCode _ _ haTail)
  let afterStore : Build Unit := do ExpressionProof.expression ctx (depth+1) rhs; reload
  have hafterStore : Framed afterStore := (Framed.expression ctx (depth+1) rhs).bind (fun _ => hreload)
  let rest : Build Unit := do store; afterStore
  have hrest : Framed rest := (Framed.slot false 0 ctx.frame _).bind (fun _ => hafterStore)
  have hfull : ActionSlice image (do ExpressionProof.expression ctx (depth+1) lhs; rest) start finish := by
    have hh : ActionSlice image (ExpressionProof.expression ctx depth (.binary op sign lhs rhs)) start finish := hs
    rw [hexpr,hty] at hh
    exact hh
  obtain ⟨leftEnd,hsLeft,hsRest⟩ := ActionSlice.sequence image (ExpressionProof.expression ctx (depth+1) lhs) rest start finish hrest hfull
  obtain ⟨storeEnd,hsStore,hsAfter⟩ := ActionSlice.sequence image store afterStore leftEnd finish hafterStore hsRest
  obtain ⟨rightEnd,hsRight,hsReload⟩ := ActionSlice.sequence image (ExpressionProof.expression ctx (depth+1) rhs) reload storeEnd finish hreload hsAfter
  have htemps : ctx.frame.temporaries.length = 64 := (h.allocation.2.2.1 ctx.frame hc.2.2.2.2.1).2.2.2.2.1
  have htempDepth : depth < ctx.frame.temporaries.length := by omega
  obtain ⟨t,hpathT,hpcT,hvalueT,hdataT,hframeT,holdT⟩ := ihl a ir s ctx (depth+1) start leftEnd left hc hd hsLeft hpc hleftSource
  obtain ⟨u,hpostU,hinitU,hsavedU⟩ := spill_correct p candidate image h a ir t ctx depth leftEnd storeEnd left
    hc hdataT htempDepth hsStore hpcT hvalueT
  obtain ⟨hpathU,hpcU,hvalueU,hdataU,hframeU,holdU⟩ := hpostU
  obtain ⟨v,hpathV,hpcV,hvalueV,hdataV,hframeV,holdV⟩ := ihr a ir u ctx (depth+1) storeEnd rightEnd right
    hc hdataU hsRight hpcU hrightSource
  have hpreserved := holdV depth (by omega) htempDepth
  have hinitV : SlotInitialized v (a.frames+BitVec.ofNat 64 (ctx.frame.offset+ctx.frame.temporaries[depth]!)) := by
    intro j hj
    exact (hpreserved.2 j hj).trans (hinitU j hj)
  have hsavedV := hpreserved.1.trans hsavedU
  have htailResult := reload_correct p candidate image h a ir v ctx depth rightEnd finish
    ctx.frame.temporaries[depth]! left right value (binaryAction ty op sign) tail hdataV hsReload hpcV
    (temporary_bound p image.allocation h.allocation ctx.frame hc.2.2.2.2.1 depth htempDepth)
    hinitV hsavedV hvalueV haTail hpTail hvTail
  have hframeV' : EvaluationFrame a ctx depth u v := by
    intro addr ho
    exact hframeV addr (fun k hk hkl j hj => ho k (by omega) hkl j hj)
  have hframeT' : EvaluationFrame a ctx depth s t := by
    intro addr ho
    exact hframeT addr (fun k hk hkl j hj => ho k (by omega) hkl j hj)
  have hresultV := Result.prepend p image a ir u v ctx depth finish value hpathV hframeV'
    (fun k hk hkl => holdV k (by omega) hkl) htailResult
  have hresultU := Result.prepend p image a ir t u ctx depth finish value hpathU hframeU holdU hresultV
  exact Result.prepend p image a ir s t ctx depth finish value hpathT hframeT'
    (fun k hk hkl => holdT k (by omega) hkl) hresultU

#print axioms binary_correct
end Validator.Lower.FragmentV1.S4Homes.R3.ExpressionProof
