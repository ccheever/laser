import S4Shape.V2.ScanJoint.ColorAtDirect

-- @ref LLP 0002.003#118-s4-the-route — the color post interpreter executes exactly its two direct, read-only at calls.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
open S4Shape.V2.IdentProof
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {m : Mem} {env out : Symbolic.Env} {stmt : Stmt} {flow : Flow}

def postKeep := ScanSplit.Quoted.routeKeep
def atDest (which : Bool) : Name := if which then "$callResult362" else "$callResult329"
def atSite (which : Bool) : Site := (Scan.lookaheadSite (if which then .colorDash else .colorWord)).site
def atStatement (which : Bool) : Stmt :=
  .call [atDest which] "at" [.buffer "b",.value (.local "i@1393")] (atSite which)

noncomputable def selectAt (stmt : Stmt) : Option Bool := by
  classical
  exact if stmt = atStatement false then some false else if stmt = atStatement true then some true else none

theorem at_statement_ne : atStatement false ≠ atStatement true := by decide
theorem selectAt_code (which : Bool) : selectAt (atStatement which) = some which := by
  classical
  cases which <;> simp [selectAt,at_statement_ne,Ne.symm at_statement_ne]
theorem selectAt_sound (found : selectAt stmt = some which) : stmt = atStatement which := by
  classical
  unfold selectAt at found
  split at found
  · cases found; assumption
  · split at found
    · cases found; assumption
    · contradiction

noncomputable def atAtom (a : EntryInput) (snapshot : Mem) (env : Symbolic.Env) (stmt : Stmt) :
    EvalM (Symbolic.Env × Flow) := do
  let which ← (selectAt stmt).toExcept "not a literal color at call"
  let value ← Symbolic.read env "i@1393"
  match value with
  | .bits .w64 index => pure ((atDest which,u8 (if index.toNat < a.n+64 then byteAt a snapshot index.toNat else 0))::env,.normal)
  | _ => throw "literal color at index is not a size"

theorem atAtom_code (which : Bool) : atAtom a m env (atStatement which) = (do
    let value ← Symbolic.read env "i@1393"
    match value with
    | .bits .w64 index => pure ((atDest which,u8 (if index.toNat < a.n+64 then byteAt a m index.toNat else 0))::env,.normal)
    | _ => throw "literal color at index is not a size") := by
  simp only [atAtom,selectAt_code,Option.toExcept,Bind.bind,Except.bind]

theorem at_call (which : Bool) (read : Symbolic.read env "i@1393" = .ok (u64 index))
    (bound : index < a.n+64) (small : index < 2^64) :
    execControl (atAtom a m) shapeScan.locals postKeep noLengths env (atStatement which) =
      .ok ((atDest which,u8 (byteAt a m index))::env,.normal) := by
  change atAtom a m env (atStatement which) = _
  rw [atAtom_code]
  simp only [read,u64,Width.bits,Bind.bind,Except.bind,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt small,bound,↓reduceIte,Pure.pure,Except.pure]

theorem at_exec_sound (before : Config) (live : LiveFrame shapeScan before) (source : VSource a before)
    (names : Validator.Showcase.FragmentV1.distinct (before.frame.buffers.map (·.name)) = true)
    (input : Inputs before env)
    (run : execControl (atAtom a before.state.mem) shapeScan.locals postKeep noLengths env stmt = .ok (out,flow)) :
    ∃ t, Checked shapeProgram a stmt before flow.exit flow.values t ∧ t.frame = before.frame ∧
      AllocReadEffect postKeep before.frame before.state t.state ∧ Agrees t.frame t.state out ∧ ExitStack flow before t := by
  classical
  let Inv : Frame → State → Prop := fun f s => f = before.frame ∧ s.mem = before.state.mem ∧
    s.initialized = before.state.initialized ∧ (∀ b ∈ f.bindings, b.cell < s.nextCell) ∧
    ∀ cell, s.nextCell ≤ cell → s.cells cell = none
  apply execControl_scoped_sound shapeProgram a before.callers _ (AllocReadEffect postKeep)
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
      have sourceD : VSource a d := by simpa only [VSource,inv.1,inv.2.1,inv.2.2.1] using source
      have argRead := agree _ _ read
      obtain ⟨ba,hba⟩ : ∃ ba, d.frame.binding "i@1393" = .ok ba := by
        unfold Frame.read at argRead
        cases h : d.frame.binding "i@1393" with
        | error msg => simp [h,Bind.bind,Except.bind] at argRead
        | ok ba => exact ⟨ba,rfl⟩
      have declared : shapeScan.locals.find? (·.name == atDest which) =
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

#print axioms at_exec_sound
end S4Shape.V2.ScanJoint.Quoted.Color
