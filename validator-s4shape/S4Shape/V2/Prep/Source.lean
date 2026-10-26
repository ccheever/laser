import S4Shape.V2.Prep.Resources
import S4Shape.Callee.Frozen

/-!
[inferred] A synchronized call in the original activation is strictly before
its proved local return. Determinism then supplies successful source preparation.
-- @ref LLP 0002.003#118-s4-the-route — derive source call success from the frozen summary and reachability.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

theorem frozenRun_localStop (i : Invocation q fn fn P)
    (run : FrozenRun fn i.af i.frozen footprint mutable) : LocalStop i run.exit := by
  refine ⟨run.effect.1,run.effect.2.1,?_⟩
  cases run.segment with
  | returned path pending scope evaluated => exact ⟨_,_,pending⟩

theorem sync_call_before_return {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (run : FrozenRun fn i.af i.frozen (writes i.af i.frozen) mutable)
    (reached : Steps lexerS3 count {i.frozen with todo := .stmt fn.body :: i.frozen.todo} c)
    (call : CallHead c) : count < run.count := by
  apply Nat.lt_of_not_ge
  intro bound
  have suffix := cancel_prefix run.segment.path reached bound
  have stopped := frozenRun_localStop i run
  have counter : i.frozen.state.nextCell ≤ run.exit.state.nextCell := run.effect.2.2.1
  generalize remainingEq : count-run.count = remaining at suffix
  cases suffix with
  | refl =>
    obtain ⟨dst,name,args,site,rest,pending⟩ := call
    obtain ⟨_,_,es,tail,returned⟩ := stopped
    cases (List.cons.inj (pending.symm.trans returned)).1
  | cons first tail =>
    have absent := frameAbsent_steps old (Nat.le_trans counter (step_nextCell_mono first))
      (localStop_next_absent i stopped first) tail
    exact absent.1 paired.frozenEffect.1

theorem sync_call_next {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (frozen : FrozenReturns fn P writes mutable) (call : CallHead c) :
    ∃ t, step lexerS3 c = .next t := by
  obtain ⟨run⟩ := frozen i.af i.frozen i.pre
  obtain ⟨count,reached⟩ := paired.reached
  have bound := sync_call_before_return i paired old run reached call
  exact next_of_steps_positive (by omega) (cancel_prefix reached run.segment.path (Nat.le_of_lt bound))

theorem frozen_call_prepared_of_sync {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d)
    (old : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (frozen : FrozenReturns fn P writes mutable)
    (pending : c.todo = .stmt (.call dst name args site) :: rest) :
    ∃ entered, prepareCall lexerS3 {c with todo := rest} dst name args = .ok entered := by
  obtain ⟨t,next⟩ := sync_call_next i paired old frozen ⟨dst,name,args,site,rest,pending⟩
  have transfer : FrameTransfer c := by simp only [FrameTransfer,pending]
  cases Frames.sourceTransfer lexerS3 c t transfer next with
  | call dst' name' args' site' rest' todo prepared =>
    have heads := List.cons.inj (pending.symm.trans todo)
    cases heads.1
    cases heads.2
    exact ⟨t,prepared⟩
  | returned es values tail todo evaluated returned => cases (List.cons.inj (pending.symm.trans todo)).1
  | implicit todo void returned => simp only [pending,List.cons_ne_nil] at todo

#print axioms frozen_call_prepared_of_sync
#print axioms sync_call_before_return
end S4Shape.Callee
