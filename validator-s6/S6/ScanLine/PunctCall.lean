import S6.ScanLine.PunctCallee
import S6.ScanLine.ScalarIR

/-!
[inferred] The supplied punctuation joint supplies its source body at the real
prepared frame. The existing S3 call theorem supplies the identical fixed code
and caller footprint. Actual source argument order and permissions are retained.
-- @ref LLP 0002.003.001#8-the-s6-pilot — punctuation call composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem punct_call_joint (callees : Callees) (a : EntryInput) (c : Config) (s : Scope) (left right : BitVec 8)
    (live : LiveFrame scanLineFn c)
    (inputs : Inputs c [(Scan.punctuationSite.leftArgument,.bits .w8 left),(Scan.punctuationSite.rightArgument,.bits .w8 right)])
    (leftValue : ExprPath fullLayouts fullProgram leftExpr s (Val.nat .u8 left.toNat) s)
    (rightValue : ExprPath fullLayouts fullProgram rightExpr s (Val.nat .u8 right.toNat) s)
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context) :
    ∃ t, Checked lexerS3 a Scan.punctuationStatement c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      AllocReadEffect Scan.scanReadonly c.frame c.state t.state ∧
      t.frame.read t.state Scan.punctuationSite.destination = .ok (u32 (punctCode left.toNat right.toNat)) ∧
      ExprPath fullLayouts fullProgram (.call "punct" [leftExpr,rightExpr]) s (Val.nat .u32 (punctCode left.toNat right.toNat)) s ∧
      SharedStateAgree scanLineFn c.frame t.state s.context ∧ LiveFrame scanLineFn t ∧
      punctCode left.toNat right.toNat ≤ 41 ∧
      (0 < punctCode left.toNat right.toNat → punctCode left.toNat right.toNat ≤ 22 → right ≠ 0) ∧
      (∀ name, name ≠ Scan.punctuationSite.destination → t.frame.read t.state name = c.frame.read c.state name) := by
  have declared : scanLineFn.locals.find? (·.name == Scan.punctuationSite.destination) =
      some ⟨Scan.punctuationSite.destination,.int .w32 .unsigned .machine,Scan.punctuationSite.destination⟩ := rfl
  obtain ⟨target,binding,type⟩ := CoreRules.binding_of_decl live.shape declared
  have currentRank : 0 < callRank c.frame.function := by rw [live.function]; decide
  have ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function := by
    intro caller member
    have bound := live.callers caller member
    change 3 < callRank caller.frame.function at bound
    omega
  have leftRead := inputs (Scan.punctuationSite.leftArgument,.bits .w8 left) (by simp)
  have rightRead := inputs (Scan.punctuationSite.rightArgument,.bits .w8 right) (by simp)
  obtain ⟨callee,prepared,ready,calleeInputs,_,_⟩ :=
    punct_preparation c Scan.punctuationSite.destination Scan.punctuationSite.leftArgument Scan.punctuationSite.rightArgument
      left right binding (by rw [type]) leftRead rightRead (fun b hb => (live.bounds b hb).1) live.fresh currentRank ranks
  have setup := Validator.Lower.FragmentV1.Simulation.Frames.prepareCall_preserves lexerS3 c callee _ _ _ prepared
  let entry := calleeScope S6.Pilot.punct s.context [("c",Val.nat .u8 left.toNat),("next",Val.nat .u8 right.toNat)]
  have plain : Plain.ContextOK entry.context := by
    intro pair member
    simp only [entry,calleeScope,callEntry,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> exact ⟨rfl,rfl⟩
  obtain ⟨final,body,heap⟩ := punct_callee_body callees a callee entry left right ready calleeInputs rfl rfl plain
    ⟨setup.1.trans shared.1,setup.2.1.trans shared.2.1⟩
  have arguments : ArgumentsPath fullLayouts fullProgram S6.Pilot.punct S6.Pilot.punct.params [leftExpr,rightExpr]
      [] [] s.context.reservations s.loans s entry s.context [] :=
    ArgumentsPath.cons leftValue rfl rfl (ArgumentsPath.cons rightValue rfl rfl ArgumentsPath.nil)
  have copy : copyOut s.context final.context [] = .ok s.context := by
    simp only [copyOut,callExit,heap,entry,calleeScope,callEntry,List.foldlM,Pure.pure,Except.pure]
  have sourceCall := ExprPath.call (fn := S6.Pilot.punct) (layouts := fullLayouts) (p := fullProgram) rfl arguments body copy
  obtain ⟨t,checked,frame,callers,result,memory,initialized,grows,future,cells,access,codeBound,twoByte⟩ :=
    punct_call_checked a (helper_summaries a).punct c Scan.punctuationSite.destination Scan.punctuationSite.leftArgument
      Scan.punctuationSite.rightArgument Scan.punctuationSite.site left right binding (by rw [type])
      (live.bounds target (CoreRules.binding_member binding)).1 leftRead rightRead
      (fun b hb => (live.bounds b hb).1) live.fresh currentRank ranks
  have other : ∀ name, name ≠ Scan.punctuationSite.destination → t.frame.read t.state name = c.frame.read c.state name := by
    intro name different
    exact read_preserved_except live.distinct (fun b hb => (live.bounds b hb).1) binding frame cells different
  have effect : AllocReadEffect Scan.scanReadonly c.frame c.state t.state := by
    refine ⟨by omega,memory,initialized,?_,?_,?_,[],by simpa using access,by simp⟩
    · intro cell old outside
      exact cells cell old ((outside target (CoreRules.binding_member binding)).symm)
    · intro name member
      have different : name ≠ Scan.punctuationSite.destination := by
        simp only [Scan.scanReadonly,List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
      have same := other name different
      simpa only [frame] using same
    · intro _ _; exact future
  exact ⟨t,checked,frame,callers,effect,result,sourceCall,shared_alloc_read_effect shared effect,
    live.after frame callers (by omega) future,codeBound,twoByte,other⟩

#print axioms punct_call_joint
end S6.ScanLine
