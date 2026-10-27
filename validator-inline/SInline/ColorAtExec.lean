import SInline.ColorAt
import SInline.ExtendSymbolic
import SInline.CallerDeclarations
import S4Shape.V2.ScanJoint.ColorAtAtom

-- @ref LLP 0002.003#118-s4-the-route — execute existing color acceptance certificates with the unchanged at atom and enlarged private declarations.
namespace SInline.ColorAt
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open SInline.Ident.Primitive
open S4Shape.V2.ScanJoint.Quoted.Color
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput} {m : Mem} {env out : Symbolic.Env} {stmt : Stmt} {flow : Flow}

theorem at_exec_sound (before : Config) (live : LiveFrame inlineScan before) (source : VSource a before)
    (names : Validator.Showcase.FragmentV1.distinct (before.frame.buffers.map (·.name)) = true)
    (input : Inputs before env)
    (run : execControl (atAtom a before.state.mem) inlineScan.locals postKeep noLengths env stmt = .ok (out,flow)) :
    ∃ t, Checked inlineProgram a stmt before flow.exit flow.values t ∧ t.frame = before.frame ∧
      AllocReadEffect postKeep before.frame before.state t.state ∧ Agrees t.frame t.state out ∧ ExitStack flow before t := by
  classical
  let Inv : Frame → State → Prop := fun f s => f = before.frame ∧ s.mem = before.state.mem ∧
    s.initialized = before.state.initialized ∧ (∀ b ∈ f.bindings, b.cell < s.nextCell) ∧
    ∀ cell, s.nextCell ≤ cell → s.cells cell = none
  apply execControl_scoped_sound inlineProgram a before.callers _ (AllocReadEffect postKeep)
    (allocReadEffectSystem postKeep) Inv ?_ ?_ stmt before live.shape live.distinct
    (Simple.agrees_of_inputs input) ⟨rfl,rfl,rfl,(fun b hb => (live.bounds b hb).1),live.fresh⟩ rfl
    (noLengths_sound _ _) run
  · intro f s t effect inv
    exact ⟨inv.1,effect.memory.trans inv.2.1,effect.initialized.trans inv.2.2.1,
      (fun b hb => Nat.lt_of_lt_of_le (inv.2.2.2.1 b hb) effect.grows),
      effect.fresh inv.2.2.2.1 inv.2.2.2.2⟩
  · intro code env out flow d shape distinct agree inv scope lens executed
    obtain ⟨which,found,readRun⟩ := bind_ok.mp executed
    have selected : selectAt code = some which := by
      cases h : selectAt code <;> simp_all [Option.toExcept]
    have codeEq := selectAt_sound selected
    subst code
    obtain ⟨value,read,resultRun⟩ := bind_ok.mp readRun
    cases value with
    | bits width index =>
      cases width <;> try contradiction
      simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at resultRun
      obtain ⟨rfl,rfl⟩ := resultRun
      have sourceD : VSource a d := by simpa only [VSource,S4Shape.Callee.SourceView,inv.1,inv.2.1,inv.2.2.1] using source
      have argRead := agree _ _ read
      obtain ⟨ba,hba⟩ : ∃ ba, d.frame.binding "i@1393" = .ok ba := by
        unfold Frame.read at argRead
        cases h : d.frame.binding "i@1393" with
        | error msg => simp [h,Bind.bind,Except.bind] at argRead
        | ok ba => exact ⟨ba,rfl⟩
      have declared : inlineScan.locals.find? (·.name == atDest which) =
          some ⟨atDest which,.int .w8 .unsigned .machine,atDest which⟩ := by cases which <;> rfl
      obtain ⟨bd,hbd,declEq⟩ := binding_of_decl shape declared
      have rank : 0 < callRank before.frame.function := by rw [live.function]; decide
      have ranks : ∀ caller ∈ before.callers, 0 < callRank caller.frame.function := by
        intro caller member
        have h := live.callers caller member
        change 3 < callRank caller.frame.function at h
        omega
      obtain ⟨t,checked,frame,effect,dstRead,other⟩ := call_at (readonly := postKeep) sourceD
        (by simpa only [inv.1] using names) distinct (by simpa only [inv.1] using rank)
        (by simpa only [scope] using ranks) inv.2.2.2.1 inv.2.2.2.2 "i@1393" (atDest which) ba bd (atSite which)
        hba argRead hbd (congrArg Local.ty declEq) (by cases which <;> decide)
      refine ⟨t,checked,frame,effect,?_,trivial⟩
      intro name value input
      by_cases same : name = atDest which
      · subst name
        have valueEq : value = u8 (if index.toNat < a.n+64 then byteAt a before.state.mem index.toNat else 0) := by
          simpa [Symbolic.read,List.find?,Option.toExcept] using input.symm
        subst value
        simpa only [frame,inv.2.1] using dstRead
      · have old : Symbolic.read env name = .ok value := by
          simpa [Symbolic.read,List.find?,Option.toExcept,
            show (atDest which == name) = false from beq_eq_false_iff_ne.mpr (Ne.symm same)] using input
        rw [frame,other name same]
        exact agree _ _ old
    | _ => contradiction

 theorem extend (run : execControl (atAtom a m) S4Shape.V2.shapeScan.locals postKeep noLengths env stmt = .ok (out,flow)) :
    execControl (atAtom a m) inlineScan.locals postKeep noLengths env stmt = .ok (out,flow) :=
   ExtendSymbolic.control S4Shape.V2.shapeScan.locals inlineScan.locals CallerDeclarations.scan _ _
     (fun _ _ => Sound.refl _) postKeep noLengths stmt env out flow run

#print axioms at_exec_sound
#print axioms extend
end SInline.ColorAt
