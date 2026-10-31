import SDscan.Split.InlineIdent.Origins.CoreWrite
import SDscan.Split.InlineIdent.Origins.Homes

/-! [inferred] Component updates preserve the other invariant components.
-- @ref LLP 0002.003#34-producers — keep the semantic interpreter compositional.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem origin_replace_homes_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (homes : List (Nat × OriginFact)) :
    OriginCoreHolds a host {facts with homes} s := holds

theorem origin_write_home_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (offset : Nat) (fact : OriginFact) :
    OriginCoreHolds a host (originWriteHome facts offset fact) s := holds

theorem origin_drop_alias_homes (facts : OriginState) (r : Nat) :
    (originDropAlias facts r).homes = facts.homes := rfl

theorem origin_drops_homes (keys : List Nat) (facts : OriginState) :
    (keys.foldl originDropAlias facts).homes = facts.homes := by
  induction keys generalizing facts with
  | nil => rfl
  | cons key rest ih => rw [List.foldl_cons,ih]; rfl

theorem origin_default_homes (facts : OriginState) (instruction : Instr) :
    (originDefault facts instruction).homes = facts.homes := by
  exact origin_drops_homes _ facts

theorem origin_write_gp_homes (facts : OriginState) (r : Reg) (fact : OriginFact) :
    (originWriteGP facts r fact).homes = facts.homes := by
  unfold originWriteGP
  split <;> rfl

theorem origin_copy_gp_homes (facts : OriginState) (d source : Reg) :
    (originCopyGP facts d source).homes = facts.homes := by
  unfold originCopyGP
  split
  · split <;> exact origin_write_gp_homes facts d _
  · exact origin_write_gp_homes facts d _

#print axioms origin_default_homes
end SDscan.Split.InlineIdent
