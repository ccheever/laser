import S4Shape.Callee.MemoryAddress
import Validator.Showcase.FragmentV1Rules.StoreMemory

-- @ref LLP 0002.003#118-s4-the-route — transfer authorized public events and retain typed store footprints.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P}

def PublicRegionsAgree (i : Invocation q fn fn P) : Prop :=
  ∀ region ∈ entryRegions lexerS3 i.af, region.role ≠ .frames → region.name ≠ "$image" →
    region ∈ entryRegions q i.av

def PublicRegionFor (i : Invocation q fn fn P) (name : Name) (kind : BufferRole) : Prop :=
  ∀ region ∈ entryRegions lexerS3 i.af, region.name = name → region.role = kind →
    region.role ≠ .frames → region.name ≠ "$image" → region ∈ entryRegions q i.av

theorem publicRegionFor_of_agree (regions : PublicRegionsAgree i) : PublicRegionFor i name kind :=
  fun region member _ _ role image => regions region member role image

theorem accessAllowed_replay_at (regions : PublicRegionFor i event.region event.role)
    (pair : Sync writes mutable i c d)
    (allowed : AccessAllowed lexerS3 i.af c.state event)
    (role : event.role ≠ .frames) (image : event.region ≠ "$image") :
    AccessAllowed q i.av d.state event := by
  obtain ⟨region,member,name,kind,nowrap,lower,upper,permission⟩ := allowed
  have regionRole : region.role ≠ .frames := by simpa only [kind] using role
  have regionName : region.name ≠ "$image" := by simpa only [name] using image
  refine ⟨region,regions region member name kind regionRole regionName,name,kind,nowrap,lower,upper,?_⟩
  cases written : event.write with
  | true => simpa only [written,ite_true] using permission
  | false =>
    simp only [written,ite_false] at permission ⊢
    intro j bound
    have visible := public_access_byte
      (show AccessAllowed lexerS3 i.af c.state event from
        ⟨region,member,name,kind,nowrap,lower,upper,by simpa only [written,ite_false] using permission⟩)
      role image j bound
    exact ((pair.memory _ visible).2).symm.trans (permission j bound)

theorem accessAllowed_replay (regions : PublicRegionsAgree i)
    (pair : Sync writes mutable i c d)
    (allowed : AccessAllowed lexerS3 i.af c.state event)
    (role : event.role ≠ .frames) (image : event.region ≠ "$image") :
    AccessAllowed q i.av d.state event := by
  obtain ⟨region,member,name,kind,nowrap,lower,upper,permission⟩ := allowed
  have regionRole : region.role ≠ .frames := by simpa only [kind] using role
  have regionName : region.name ≠ "$image" := by simpa only [name] using image
  refine ⟨region,regions region member regionRole regionName,name,kind,nowrap,lower,upper,?_⟩
  cases written : event.write with
  | true => simpa only [written,ite_true] using permission
  | false =>
    simp only [written,ite_false] at permission ⊢
    intro j bound
    have visible := public_access_byte
      (show AccessAllowed lexerS3 i.af c.state event from
        ⟨region,member,name,kind,nowrap,lower,upper,by simpa only [written,ite_false] using permission⟩)
      role image j bound
    exact ((pair.memory _ visible).2).symm.trans (permission j bound)

theorem effect_store (effect : Effect fn before c footprint mutable)
    (typed : fld.ty.accepts value = true) (nowrap : addr.toNat + fld.ty.bytes ≤ 2^64)
    (covered : ∀ j, j < fld.ty.bytes → footprint (addr + BitVec.ofNat 64 j)) :
    Effect fn before {c with state := storedState c.state buffer fld addr value site} footprint mutable := by
  have bytes := ByteEffect.store (writes := footprint) c.state buffer fld addr value site typed nowrap
    (fun x lo hi => by
      have addressEq : addr + BitVec.ofNat 64 (x.toNat-addr.toNat) = x := by
        apply BitVec.eq_of_toNat_eq
        rw [Lower.add_toNat _ _ (by omega)]
        omega
      exact addressEq ▸ covered _ (by omega))
  obtain ⟨frame,callers,grows,fresh,outside,initialized,cells,params,delta,log,bounded⟩ := effect
  obtain ⟨outsideNew,initializedNew,newDelta,newLog,newBound⟩ := bytes
  refine ⟨frame,callers,grows,fresh,?_,?_,cells,params,newDelta ++ delta,?_,?_⟩
  · intro x hx
    exact ⟨(outsideNew x hx).1.trans (outside x hx).1,
      (outsideNew x hx).2.trans (outside x hx).2⟩
  · intro x hx
    exact initializedNew x (initialized x hx)
  · rw [newLog,log,List.append_assoc]
  · intro event member write j bound
    rcases List.mem_append.mp member with new | old
    · exact newBound event new write j bound
    · exact bounded event old write j bound

theorem safe_event_of_cons (safe : SafeTransition p a s t)
    (logged : t.accesses = event :: s.accesses) : AccessAllowed p a s event := by
  rcases safe with unchanged | ⟨other,added,allowed⟩
  · have sizes := congrArg List.length (logged.symm.trans unchanged)
    simp only [List.length_cons] at sizes
    omega
  · have same : other = event := (List.cons.inj (added.symm.trans logged)).1
    exact same ▸ allowed

theorem effect_store_covered (before : Effect fn entry c footprint mutable)
    (after_ : Effect fn entry t footprint mutable)
    (logged : t.state.accesses = event :: c.state.accesses) (write : event.write = true) :
    ∀ j, j < event.bytes → footprint (event.addr + BitVec.ofNat 64 j) := by
  obtain ⟨old,oldLog,oldBound⟩ := before.2.2.2.2.2.2.2.2
  obtain ⟨new,newLog,newBound⟩ := after_.2.2.2.2.2.2.2.2
  have equal : new = event :: old := by
    apply List.append_cancel_right (bs := entry.state.accesses)
    rw [← newLog,List.cons_append,← oldLog]
    exact logged
  exact newBound event (by simp [equal]) write

#print axioms accessAllowed_replay
#print axioms effect_store
#print axioms effect_store_covered
end S4Shape.Callee
