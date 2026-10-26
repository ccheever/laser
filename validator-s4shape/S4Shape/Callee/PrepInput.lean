import S4Shape.Callee.PrepStorage
import Validator.Showcase.LexerCore.Rules.Immutable

/-!
[inferred] Recover the callee's caller/input metadata at a frozen call prefix.
The original region contract and public relation suffice; output bytes may
have changed since parent entry.
-- @ref LLP 0002.003#118-s4-the-route — preserve the original caller regions and input contract at prepared callee entry.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {writes : Addr → Prop}

def WritableFootprint (p : Program) (a : EntryInput) (writes : Addr → Prop) : Prop :=
  ∀ addr, writes addr → ∃ region ∈ entryRegions p a, region.writable = true ∧ region.Contains addr

theorem readonly_not_written (contract : InputContract p a m)
    (footprint : WritableFootprint p a writes)
    (member : region ∈ entryRegions p a) (readonly : region.writable = false)
    (inside : region.Contains addr) : ¬ writes addr := by
  intro written
  obtain ⟨other,otherMember,writable,otherInside⟩ := footprint addr written
  have different : other ≠ region := by intro same; rw [same,readonly] at writable; contradiction
  have compatible := contract.2.2.2.2.2.2.2.1 other otherMember region member different
  rcases compatible with disjoint | image | image
  · rcases disjoint with before | after
    · have := inside.1; have := otherInside.2; omega
    · have := inside.2; have := otherInside.1; omega
  · have noWrite := image.2.2.2.1; rw [writable] at noWrite; contradiction
  · have noWrite := image.2.2.2.2.1; rw [writable] at noWrite; contradiction

theorem immutable_of_effect (contract : InputContract p a before.state.mem)
    (footprint : WritableFootprint p a writes) (effect : Effect fn before after writes mutable) :
    ImmutablePreserved p a before.state.mem after.state.mem := by
  intro region member readonly addr inside
  exact (effect.2.2.2.2.1 addr (readonly_not_written contract footprint member readonly inside)).1

theorem contract_of_effect (contract : InputContract p a before.state.mem)
    (padding : 64 ≤ p.entry.paddingBytes) (footprint : WritableFootprint p a writes)
    (effect : Effect fn before after writes mutable) : InputContract p a after.state.mem :=
  Hoare.CoreRules.input_contract_preserved contract padding (immutable_of_effect contract footprint effect)

theorem poolsReady_of_effect (ready : PoolsReady p a before)
    (contract : InputContract p a before.state.mem) (footprint : WritableFootprint p a writes)
    (effect : Effect fn before after writes mutable) : PoolsReady p a after := by
  intro pool member
  obtain ⟨placement,found,buffer,bytes⟩ := ready pool member
  let region : Region := ⟨pool.name,.constant,placement.base,pool.bytes.length,pool.alignment,false⟩
  have regionMember : region ∈ entryRegions p a := by
    apply List.mem_append_right
    exact List.mem_filterMap.mpr ⟨pool,member,by simp only [found,Option.map_some]; rfl⟩
  have nowrap := (contract.2.2.2.2.2.2.1 region regionMember).1
  refine ⟨placement,found,by simpa only [effect.1] using buffer,?_⟩
  intro j bound
  have inside : region.Contains (placement.base + BitVec.ofNat 64 j) :=
    Hoare.CoreRules.region_offset_contains region nowrap j bound
  have preserved := effect.2.2.2.2.1 _ (readonly_not_written contract footprint regionMember rfl inside)
  simpa only [preserved.1,preserved.2] using bytes j bound

theorem caller_region_public (member : region ∈ (entryRegions lexerS3 a).take 5)
    (inside : region.Contains addr) : Public a addr := by
  refine ⟨region,List.mem_of_mem_take member,?_,?_,inside⟩
  all_goals
    simp only [entryRegions,List.cons_append,List.nil_append,List.take_succ_cons,List.take_zero,
      List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl
    all_goals dsimp only
    all_goals decide

theorem sameCaller_of_sync
    {writes : EntryInput → Config → Addr → Prop}
    (i : Invocation q fn fn P) (paired : Sync writes mutable i c d) :
    FragmentV1Machine.SameCaller lexerS3 i.af i.av c.state.mem d.state.mem := by
  obtain ⟨source,tokens,refusals,scratch,length,capacity,_⟩ := i.same
  refine ⟨source,tokens,refusals,scratch,length,capacity,?_⟩
  intro region member addr inside
  exact (paired.memory addr (caller_region_public member inside)).1.symm

#print axioms poolsReady_of_effect
#print axioms sameCaller_of_sync
end S4Shape.Callee
