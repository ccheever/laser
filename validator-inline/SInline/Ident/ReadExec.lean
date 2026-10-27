import SInline.Ident.AtCall
import Validator.Showcase.LexerLeaf.Scanners.ReadExec

-- @ref LLP 0002.003#118-s4-the-route — checked read-only symbolic paths with V's direct lookahead call.
namespace SInline.Ident.Primitive
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

def nextIndex (i : BitVec 64) : Nat := (i+1).toNat

noncomputable def rangeReadAtom (locals : List Local) (readonly : List Name) (a : EntryInput)
    (m : Mem) (arg dst : Name) (site : Site) (fetch : Fetch) (env : Symbolic.Env) (stmt : Stmt) : EvalM (Symbolic.Env × Flow) := by
  classical
  exact if stmt = .call [dst] "at" [.buffer "b",.value (.binary .add .unsigned (.local arg) (.lit (.bits .w64 1)))] site then do
    let value ← Symbolic.read env arg
    match value with
    | .bits .w64 i =>
      let v := u8 (if (nextIndex i) < a.n+64 then byteAt a m (nextIndex i) else 0)
      let decl ← (locals.find? (·.name == dst)).toExcept "undeclared lookahead destination"
      if dst ∈ readonly then throw "protected lookahead destination"
      else if decl.ty = .int .w8 .unsigned .machine then pure ((dst,v)::env,.normal)
      else throw "lookahead destination type mismatch"
    | _ => throw "lookahead argument type mismatch"
  else controlReadAtom locals readonly (sourceLengths a) fetch env stmt

 theorem range_read_exec_sound (c : Config)
    (shape : c.frame.bindings.map (·.decl) = locals) (distinct : CellDistinct c.frame)
    (source : VSource a c)
    (names : Validator.Showcase.FragmentV1.distinct (c.frame.buffers.map (·.name)) = true)
    (fetch : Fetch) (fetchSound : FetchSound inlineProgram a c.frame c.state.mem c.state.initialized fetch) (agree : Agrees c.frame c.state env)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function)
    (run : execControl (rangeReadAtom locals readonly a c.state.mem arg dst site fetch)
      locals readonly (sourceLengths a) env stmt = .ok (env',flow)) :
    ∃ t, Checked inlineProgram a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      AllocReadEffect readonly c.frame c.state t.state ∧ Agrees t.frame t.state env' ∧ ExitStack flow c t := by
  classical
  let Inv : Frame → State → Prop := fun f s => f = c.frame ∧ s.mem = c.state.mem ∧
    s.initialized = c.state.initialized ∧ (∀ b ∈ f.bindings, b.cell < s.nextCell) ∧
    ∀ cell, s.nextCell ≤ cell → s.cells cell = none
  apply execControl_scoped_sound inlineProgram a c.callers _ (AllocReadEffect readonly)
    (allocReadEffectSystem readonly) Inv ?_ ?_ stmt c shape distinct agree
    ⟨rfl,rfl,rfl,bounds,fresh⟩ rfl (v_source_lengths source) run
  · intro f s t he hi
    exact ⟨hi.1,he.memory.trans hi.2.1,he.initialized.trans hi.2.2.1,
      (fun b hb => Nat.lt_of_lt_of_le (hi.2.2.2.1 b hb) he.grows),
      he.fresh hi.2.2.2.1 hi.2.2.2.2⟩
  · intro stmt env env' flow d shape distinct agree inv scope lens executed
    have sourceD : VSource a d := by
      have hf := inv.1; have hm := inv.2.1; have hi := inv.2.2.1
      simpa only [VSource,S4Shape.Callee.SourceView,hf,hm,hi] using source
    unfold rangeReadAtom at executed
    split at executed
    next hstmt =>
      subst stmt
      rcases bind_ok.mp executed with ⟨v,hv,executed⟩
      cases v with
      | bits w i =>
        cases w <;> try contradiction
        rcases bind_ok.mp executed with ⟨decl,hd,executed⟩
        have hdecl : locals.find? (·.name == dst) = some decl := by
          cases he : locals.find? (·.name == dst) <;> simp_all [Option.toExcept]
        split at executed
        next isProtected => contradiction
        next unprotected =>
          split at executed
          next ty =>
            simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at executed
            rcases executed with ⟨rfl,rfl⟩
            have hr := agree _ _ hv
            obtain ⟨ba,hba⟩ : ∃ ba, d.frame.binding arg = .ok ba := by
              unfold Frame.read at hr
              cases he : d.frame.binding arg with
              | error msg => simp [he,Bind.bind,Except.bind] at hr
              | ok ba => exact ⟨ba,rfl⟩
            obtain ⟨bd,hbd,hbdDecl⟩ := binding_of_decl shape hdecl
            obtain ⟨t,hpath,hframe,heffect,hread,hother⟩ := call_at_next sourceD (by simpa only [inv.1] using names) distinct
              (by simpa only [inv.1] using rank)
              (by simpa only [scope] using ranks) inv.2.2.2.1 inv.2.2.2.2
              arg dst ba bd site hba hr hbd ((congrArg Local.ty hbdDecl).trans ty) unprotected
            refine ⟨t,hpath,hframe,heffect,?_,trivial⟩
            intro name value hget
            by_cases same : name = dst
            · subst name
              have hv : value = u8 (if (nextIndex i) < a.n+64 then byteAt a c.state.mem (nextIndex i) else 0) := by
                simpa [Symbolic.read,List.find?,Option.toExcept] using hget.symm
              subst value
              simpa only [hframe,inv.2.1,nextIndex] using hread
            · have hg : Symbolic.read env name = .ok value := by
                simpa [Symbolic.read,List.find?,Option.toExcept,show (dst == name) = false from beq_eq_false_iff_ne.mpr (Ne.symm same)] using hget
              rw [hframe,hother name same]
              exact agree name value hg
          next bad => contradiction
      | _ => contradiction
    next notCall =>
      cases stmt with
      | load loadDst buf idx field check =>
        have hload : execControl (controlReadAtom locals readonly (sourceLengths a)
            fetch) locals readonly (sourceLengths a)
            env (.load loadDst buf idx field check) = .ok (env',flow) := by
          simpa only [execControl,inv.2.1] using executed
        obtain ⟨t,hpath,hframe,heffect,hagree,hstack⟩ := execControlRead_sound inlineProgram a _ d shape
          distinct agree (v_source_lengths sourceD) (by simpa only [inv.1,inv.2.1,inv.2.2.1] using fetchSound) hload
        exact ⟨t,hpath,hframe,AllocReadEffect.of_read heffect,hagree,hstack⟩
      | _ => contradiction


#print axioms range_read_exec_sound
end SInline.Ident.Primitive
