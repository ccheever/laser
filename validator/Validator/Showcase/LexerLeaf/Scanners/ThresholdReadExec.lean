import Validator.Showcase.LexerLeaf.Scanners.ThresholdInvoke
import Validator.Showcase.FragmentV1Rules.ScopedControl

/-!
[inferred] Numeric loop phases consume the threshold summary through checked calls; source loads retain their byte snapshot.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked read paths with summarized calls.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

noncomputable def thresholdReadAtom (locals : List Local) (readonly : List Name) (a : EntryInput)
    (m : Mem) (arg dst : Name) (site : Site) (env : Env) (stmt : Stmt) : EvalM (Env × Flow) := by
  classical
  exact if stmt = .call [dst] "threshold_digit" [.value (.local arg)] site then do
    let value ← Symbolic.read env arg
    match value with
    | .bits .w64 i =>
      let v := u8 (thresholdValue i.toNat)
      let decl ← (locals.find? (·.name == dst)).toExcept "undeclared threshold destination"
      if dst ∈ readonly then throw "protected threshold destination"
      else if decl.ty = .int .w8 .unsigned .machine then pure ((dst,v)::env,.normal)
      else throw "threshold destination type mismatch"
    | _ => throw "threshold argument type mismatch"
  else controlReadAtom locals readonly (sourceLengths a) (byteFetch "b" a.source (a.n+64) m) env stmt

 theorem threshold_read_exec_sound (c : Config)
    (shape : c.frame.bindings.map (·.decl) = locals) (distinct : CellDistinct c.frame)
    (source : Source a c) (pool : Pool a c) (agree : Agrees c.frame c.state env)
    (bounds : ∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell)
    (fresh : ∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none)
    (rank : 0 < callRank c.frame.function)
    (ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function)
    (run : execControl (thresholdReadAtom locals readonly a c.state.mem arg dst site)
      locals readonly (sourceLengths a) env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt c flow.exit flow.values t ∧ t.frame = c.frame ∧
      AllocReadEffect readonly c.frame c.state t.state ∧ Agrees t.frame t.state env' ∧ ExitStack flow c t := by
  classical
  let Inv : Frame → State → Prop := fun f s => f = c.frame ∧ s.mem = c.state.mem ∧
    s.initialized = c.state.initialized ∧ (∀ b ∈ f.bindings, b.cell < s.nextCell) ∧
    ∀ cell, s.nextCell ≤ cell → s.cells cell = none
  apply execControl_scoped_sound lexerS3 a c.callers _ (AllocReadEffect readonly)
    (allocReadEffectSystem readonly) Inv ?_ ?_ stmt c shape distinct agree
    ⟨rfl,rfl,rfl,bounds,fresh⟩ rfl (source_lengths source) run
  · intro f s t he hi
    exact ⟨hi.1,he.memory.trans hi.2.1,he.initialized.trans hi.2.2.1,
      (fun b hb => Nat.lt_of_lt_of_le (hi.2.2.2.1 b hb) he.grows),
      he.fresh hi.2.2.2.1 hi.2.2.2.2⟩
  · intro stmt env env' flow d shape distinct agree inv scope lens executed
    have sourceD : Source a d := by
      have hf := inv.1; have hm := inv.2.1; have hi := inv.2.2.1
      simpa only [Source,Context,hf,hm,hi] using source
    have poolD : Pool a d := by
      have hf := inv.1; have hm := inv.2.1; have hi := inv.2.2.1
      simpa only [Pool,Context,hf,hm,hi] using pool
    unfold thresholdReadAtom at executed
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
            have liveD : Live d := ⟨inv.2.2.2.1,inv.2.2.2.2,
              by simpa only [inv.1] using rank,by simpa only [scope] using ranks⟩
            obtain ⟨result,t,hpath,hQ,hframe,heffect,hread,hother⟩ := call_threshold_digit poolD distinct liveD
              arg dst ba bd site hba hr hbd ((congrArg Local.ty hbdDecl).trans ty) unprotected
            rcases hQ with ⟨rfl,_,_⟩
            refine ⟨t,hpath,hframe,heffect,?_,trivial⟩
            intro name value hget
            by_cases same : name = dst
            · subst name
              have hv : value = u8 (thresholdValue i.toNat) := by
                simpa [Symbolic.read,List.find?,Option.toExcept] using hget.symm
              subst value
              simpa only [hframe] using hread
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
            (byteFetch "b" a.source (a.n+64) d.state.mem)) locals readonly (sourceLengths a)
            env (.load loadDst buf idx field check) = .ok (env',flow) := by
          simpa only [execControl,inv.2.1] using executed
        obtain ⟨t,hpath,hframe,heffect,hagree,hstack⟩ := execControlRead_sound lexerS3 a _ d shape
          distinct agree (source_lengths sourceD) (source_fetch sourceD) hload
        exact ⟨t,hpath,hframe,AllocReadEffect.of_read heffect,hagree,hstack⟩
      | _ => contradiction

#print axioms threshold_read_exec_sound
end Validator.Showcase.FragmentV1.Lexer.Scanners
