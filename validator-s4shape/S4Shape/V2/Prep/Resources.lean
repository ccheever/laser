import S4Shape.V2.Prep.ScalarEntry
import Validator.Showcase.LexerCore.RootEof.Bundle

/-!
[inferred] Recover resource views and typed scalar inputs at an actual Sync
cut. Effects preserve initialized bytes and current descriptors.
-- @ref LLP 0002.003#118-s4-the-route — retain frozen resource preconditions without a target execution premise.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
variable {writes : Addr → Prop} {before after : Config} {fn : Function} {mutable : List Name}

theorem context_of_effect (context : Context a before)
    (footprint : WritableFootprint lexerS3 a writes)
    (effect : Effect fn before after writes mutable) : Context a after := by
  refine ⟨contract_of_effect context.1 (by decide) footprint effect,?_,?_,?_⟩
  · simpa only [effect.1] using context.2.1
  · simpa only [effect.1] using context.2.2.1
  · intro addr initialized
    exact effect.2.2.2.2.2.1 addr (context.2.2.2 addr initialized)

theorem source_of_effect (source : Source a before)
    (footprint : WritableFootprint lexerS3 a writes)
    (effect : Effect fn before after writes mutable) : Source a after :=
  ⟨context_of_effect source.1 footprint effect,by simpa only [effect.1] using source.2⟩

theorem tokens_of_effect (tokens : Tokens a before)
    (footprint : WritableFootprint lexerS3 a writes)
    (effect : Effect fn before after writes mutable) : Tokens a after :=
  ⟨context_of_effect tokens.1 footprint effect,by simpa only [effect.1] using tokens.2⟩

theorem inputs_of_readEqual (equal : ReadEqual c.frame c.state d.frame d.state)
    (inputs : Inputs c values) : Inputs d values := by
  intro pair member
  exact (equal pair.1).symm.trans (inputs pair member)

theorem root_callers_empty (live : LiveFrame LaserFragment.fn_935 c) : c.callers = [] := by
  apply List.eq_nil_iff_forall_not_mem.mpr
  intro caller member
  have rank := live.callers caller member
  change 4 < callRank caller.frame.function at rank
  unfold callRank at rank
  split at rank <;> omega

theorem sync_vendor_source
    (i : Invocation q LaserFragment.fn_949 LaserFragment.fn_949 VendorPre)
    (paired : Sync (fun _ _ _ => False) [] i c d) : Source i.af c := by
  obtain ⟨_,_,_,source,_⟩ := i.pre
  exact source_of_effect source (fun _ impossible => impossible.elim) paired.frozenEffect

#print axioms context_of_effect
#print axioms root_callers_empty
#print axioms sync_vendor_source
end S4Shape.Callee
