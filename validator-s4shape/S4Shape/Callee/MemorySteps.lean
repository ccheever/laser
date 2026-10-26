import S4Shape.Callee.FrameRead
import S4Shape.Callee.MemorySafety

-- @ref LLP 0002.003#118-s4-the-route — replay atomic reads and writes in the related, distinct private frames.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P} {buffer : Buffer}

theorem sync_state_step (pair : Sync writes mutable i c d)
    (active : List Task) (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (sf sv : State)
    (first : step lexerS3 c = .next {c with state := sf,todo := active ++ i.frozen.todo})
    (second : step q d = .next {d with state := sv,todo := active ++ i.variant.todo})
    (safe : SafeTransition q i.av d.state sv)
    (immutable : ImmutablePreserved q i.av d.state.mem sv.mem)
    (reads : ReadEqual c.frame sf d.frame sv)
    (memory : PublicEqual (Public i.af) {c with state := sf} {d with state := sv})
    (effectF : Effect fn i.frozen {c with state := sf} (writes i.af i.frozen) mutable)
    (effectV : Effect fn i.variant {d with state := sv} (writes i.af i.frozen) mutable) :
    ∃ u, Nonempty (Prefix q i.av d u) ∧
      Sync writes mutable i {c with state := sf,todo := active ++ i.frozen.todo} u := by
  obtain ⟨count,reached⟩ := pair.reached
  exact ⟨{d with state := sv,todo := active ++ i.variant.todo},
    ⟨.single q i.av d _ second safe immutable⟩,
    ⟨⟨active,nonempty,rfl,rfl,supported⟩,⟨count+1,reached.trans (.single first)⟩,
      reads,memory,effectF,effectV⟩⟩

theorem Sync.cell_update (pair : Sync writes mutable i c d)
    (source : c.frame.binding name = .ok b) (target : d.frame.binding name = .ok e)
    (allowed : name ∈ fn.params.flatMap paramNames → name ∈ mutable) (value : Value) :
    ReadEqual c.frame (c.state.setCell b.cell value) d.frame (d.state.setCell e.cell value) ∧
    Effect fn i.frozen {c with state := c.state.setCell b.cell value} (writes i.af i.frozen) mutable ∧
    Effect fn i.variant {d with state := d.state.setCell e.cell value} (writes i.af i.frozen) mutable := by
  have distinctF : CellDistinct c.frame := by
    rw [pair.frozenEffect.1]
    exact i.entries.frozenReady.2.2.2.1
  have distinctV : CellDistinct d.frame := by
    rw [pair.variantEffect.1]
    exact i.entries.variantReady.2.2.2.1
  have boundF : b.cell < c.state.nextCell := by
    have member := binding_member source
    rw [pair.frozenEffect.1] at member
    exact Nat.lt_of_lt_of_le (i.entries.frozenReady.2.2.2.2.1 b member).1 pair.frozenEffect.2.2.1
  have boundV : e.cell < d.state.nextCell := by
    have member := binding_member target
    rw [pair.variantEffect.1] at member
    exact Nat.lt_of_lt_of_le (i.entries.variantReady.2.2.2.2.1 e member).1 pair.variantEffect.2.2.1
  exact ⟨paired_assignment_reads pair.reads distinctF distinctV source target value,
    effect_trans _ _ pair.frozenEffect
      (assignment_effect fn c name b value _ _ distinctF source boundF pair.frozenEffect.2.2.2.1 allowed),
    effect_trans _ _ pair.variantEffect
      (assignment_effect fn d name e value _ _ distinctV target boundV pair.variantEffect.2.2.2.1 allowed)⟩

theorem sync_read_step (regions : PublicRegionFor i buffer.region buffer.role) (pair : Sync writes mutable i c d)
    (active : List Task) (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (source : c.frame.binding name = .ok b) (target : d.frame.binding name = .ok e)
    (allowedName : name ∈ fn.params.flatMap paramNames → name ∈ mutable)
    (fld : Field) (addr : Addr) (value : Value) (site : Site)
    (allowed : AccessAllowed lexerS3 i.af c.state ⟨buffer.region,buffer.role,false,addr,fld.ty.bytes,site⟩)
    (role : buffer.role ≠ .frames) (image : buffer.region ≠ "$image")
    (first : step lexerS3 c = .next {c with
      state := recordAccess (c.state.setCell b.cell value) buffer fld addr false site,todo := active ++ i.frozen.todo})
    (second : step q d = .next {d with
      state := recordAccess (d.state.setCell e.cell value) buffer fld addr false site,todo := active ++ i.variant.todo}) :
    ∃ u, Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i
      {c with state := recordAccess (c.state.setCell b.cell value) buffer fld addr false site,todo := active ++ i.frozen.todo} u := by
  obtain ⟨reads,effectF,effectV⟩ := pair.cell_update source target allowedName value
  apply sync_state_step pair active nonempty supported _ _ first second
  · exact Or.inr ⟨_,rfl,accessAllowed_replay_at regions pair allowed role image⟩
  · exact fun _ _ _ _ _ => rfl
  · exact reads
  · exact pair.memory
  · exact effect_record_read _ _ effectF buffer fld addr site
  · exact effect_record_read _ _ effectV buffer fld addr site

theorem sync_store_step (regions : PublicRegionFor i buffer.region buffer.role) (pair : Sync writes mutable i c d)
    (active : List Task) (nonempty : active ≠ []) (supported : TasksSupported fn active)
    (fld : Field) (addr : Addr) (value : Value) (site : Site)
    (typed : fld.ty.accepts value = true)
    (covered : ∀ j, j < fld.ty.bytes → writes i.af i.frozen (addr + BitVec.ofNat 64 j))
    (allowed : AccessAllowed lexerS3 i.af c.state ⟨buffer.region,buffer.role,true,addr,fld.ty.bytes,site⟩)
    (role : buffer.role ≠ .frames) (image : buffer.region ≠ "$image")
    (first : step lexerS3 c = .next {c with state := storedState c.state buffer fld addr value site,todo := active ++ i.frozen.todo})
    (second : step q d = .next {d with state := storedState d.state buffer fld addr value site,todo := active ++ i.variant.todo}) :
    ∃ u, Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i
      {c with state := storedState c.state buffer fld addr value site,todo := active ++ i.frozen.todo} u := by
  have allowedV := accessAllowed_replay_at regions pair allowed role image
  have nowrap : addr.toNat+fld.ty.bytes ≤ 2^64 := by
    obtain ⟨r,_,_,_,wrap,_,hi,_⟩ := allowed
    change addr.toNat+fld.ty.bytes ≤ r.base.toNat+r.bytes at hi
    unfold Region.NoWrap at wrap
    omega
  apply sync_state_step pair active nonempty supported _ _ first second
  · exact Or.inr ⟨_,rfl,allowedV⟩
  · exact store_immutable_of_allowed q i.av d.state buffer fld addr value site
      i.contract.2.2.2.2.2.2.2.1 allowedV typed
  · exact pair.reads
  · exact public_store_equal pair.memory buffer fld addr value site
  · exact effect_store pair.frozenEffect typed nowrap covered
  · exact effect_store pair.variantEffect typed nowrap covered

#print axioms sync_read_step
#print axioms sync_store_step
end S4Shape.Callee
