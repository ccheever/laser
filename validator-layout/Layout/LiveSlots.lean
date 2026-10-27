import Layout.AddressRules
import Layout.Paths

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] use the existing initialized-byte ghost to avoid assuming arbitrary initial frame bytes are valid saved links.
namespace Layout.AddressUse
open Validator Arm64
open Lower.FragmentV1

def ready (initialized : Addr → Bool) (slot : Addr) : Prop :=
  ∀ k, k < 8 → initialized (slot+BitVec.ofNat 64 k) = true

def mark (initialized : Addr → Bool) (base : Addr) (bytes : Nat) (addr : Addr) : Bool :=
  initialized addr || (List.range bytes).any (fun k => addr == base+BitVec.ofNat 64 k)

theorem mark_outside (initialized : Addr → Bool) (base addr : Addr) (bytes : Nat)
    (outside : ¬ Window base bytes addr) : mark initialized base bytes addr = initialized addr := by
  cases hit : (List.range bytes).any (fun k => addr == base+BitVec.ofNat 64 k) with
  | false => simp [mark, hit]
  | true =>
    obtain ⟨k, member, eq⟩ := List.any_eq_true.mp hit
    exact False.elim (outside ⟨k, List.mem_range.mp member, beq_iff_eq.mp eq⟩)

theorem mark_ready (initialized : Addr → Bool) (slot : Addr) : ready (mark initialized slot 8) slot := by
  intro k hk
  have hit : (List.range 8).any (fun j => slot+BitVec.ofNat 64 k == slot+BitVec.ofNat 64 j) = true :=
    List.any_eq_true.mpr ⟨k, List.mem_range.mpr hk, by simp⟩
  simp [mark, hit]

def MemoryPolicy.LiveRel (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (initialized : Addr → Bool) (old new : Mem) : Prop :=
  MemoryRelation.AgreeOn p.keep old new ∧
  (∀ slot ∈ p.slots, ready initialized slot → resume (old.readLE slot 8) (new.readLE slot 8)) ∧
  (∀ k, k < p.poolBytes → old (p.oldPool+BitVec.ofNat 64 k) = new (p.newPool+BitVec.ofNat 64 k))

theorem MemoryPolicy.live_initial (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (initialized : Addr → Bool) (old new : Mem)
    (publicBytes : MemoryRelation.AgreeOn p.keep old new)
    (uninitialized : ∀ slot ∈ p.slots, initialized slot = false)
    (poolBytes : ∀ k, k < p.poolBytes → old (p.oldPool+BitVec.ofNat 64 k) = new (p.newPool+BitVec.ofNat 64 k)) :
    p.LiveRel resume initialized old new := by
  refine ⟨publicBytes, ?_, poolBytes⟩
  intro slot member initializedSlot
  have first := initializedSlot 0 (by decide)
  rw [show slot+BitVec.ofNat 64 0 = slot from BitVec.add_zero slot] at first
  rw [uninitialized slot member] at first
  contradiction

theorem MemoryPolicy.live_save (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (initialized : Addr → Bool) (old new : Mem) (related : p.LiveRel resume initialized old new)
    (slot : Addr) (member : slot ∈ p.slots) (a b : Addr) (links : resume a b) :
    p.LiveRel resume (mark initialized slot 8) (old.writeLE slot 8 a) (new.writeLE slot 8 b) := by
  refine ⟨?_, ?_, ?_⟩
  · intro addr kept
    rw [writeLE_frame _ _ _ _ _ (p.hidden slot member addr kept),
      writeLE_frame _ _ _ _ _ (p.hidden slot member addr kept)]
    exact related.1 addr kept
  · intro other otherMember initializedOther
    by_cases same : other = slot
    · subst other
      rw [readLE_writeLE _ _ 8 _ (by decide), readLE_writeLE _ _ 8 _ (by decide)]
      exact links
    · have outside : ∀ k, k < 8 → ¬ Window slot 8 (other+BitVec.ofNat 64 k) := by
        intro k hk
        exact p.separate other otherMember slot member same _ ⟨k, hk, rfl⟩
      have prior : ready initialized other := by
        intro k hk
        have check := initializedOther k hk
        rwa [mark_outside _ _ _ _ (outside k hk)] at check
      rw [readLE_frame _ _ _ _ _ _ outside, readLE_frame _ _ _ _ _ _ outside]
      exact related.2.1 other otherMember prior
  · intro k hk
    obtain ⟨left, right⟩ := p.poolSeparate slot member k hk
    rw [writeLE_frame _ _ _ _ _ left, writeLE_frame _ _ _ _ _ right]
    exact related.2.2 k hk

theorem MemoryPolicy.live_store (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (initialized : Addr → Bool) (old new : Mem) (related : p.LiveRel resume initialized old new)
    (base : Addr) (n : Nat) (v : BitVec (8*n)) (outside : p.StoreOutside base n) :
    p.LiveRel resume (mark initialized base n) (old.writeLE base n v) (new.writeLE base n v) := by
  refine ⟨MemoryRelation.store_equal _ _ _ _ _ _ related.1, ?_, ?_⟩
  · intro slot member initializedSlot
    have prior : ready initialized slot := by
      intro k hk
      have check := initializedSlot k hk
      rwa [mark_outside _ _ _ _ (outside.1 slot member k hk)] at check
    rw [readLE_frame _ _ _ _ _ _ (outside.1 slot member),
      readLE_frame _ _ _ _ _ _ (outside.1 slot member)]
    exact related.2.1 slot member prior
  · intro k hk
    rw [writeLE_frame _ _ _ _ _ (outside.2 k hk).1,
      writeLE_frame _ _ _ _ _ (outside.2 k hk).2]
    exact related.2.2 k hk

theorem live_restore_sound (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (initialized : Addr → Bool) (e : Env) (s t : Arm64.State)
    (h : Related resume p.oldPool p.newPool (p.LiveRel resume initialized) e s t)
    (off : Addr) (frameData : tag e 6 = .data) (member : s.readX 6+off ∈ p.slots)
    (initializedSlot : ready initialized (s.readX 6+off)) :
    Related resume p.oldPool p.newPool (p.LiveRel resume initialized) (set e 30 .link)
      (exec (.memory true .x 30 6 (.offset off)) s)
      (exec (.memory true .x 30 6 (.offset off)) t) := by
  have frameEq := h.read_data 6 frameData
  change Related _ _ _ _ (set e 30 .link)
    {s.writeX 30 (s.mem.readLE (s.readX 6+off) 8) with pc := s.pc+4}
    {t.writeX 30 (t.mem.readLE (t.readX 6+off) 8) with pc := t.pc+4}
  have values := h.mem.2.1 _ member initializedSlot
  rw [frameEq] at values
  rw [frameEq]
  exact (h.write_kind 30 (by decide) .link _ _ values).pc _ _

theorem live_save_sound (p : MemoryPolicy) (resume : Addr → Addr → Prop)
    (initialized : Addr → Bool) (e : Env) (s t : Arm64.State)
    (h : Related resume p.oldPool p.newPool (p.LiveRel resume initialized) e s t)
    (off : Addr) (frameData : tag e 6 = .data) (linkTyped : tag e 30 = .link)
    (member : s.readX 6+off ∈ p.slots) :
    Related resume p.oldPool p.newPool
      (p.LiveRel resume (mark initialized (s.readX 6+off) 8)) e
      (exec (.memory false .x 30 6 (.offset off)) s)
      (exec (.memory false .x 30 6 (.offset off)) t) := by
  have frameEq := h.read_data 6 frameData
  have links := h.read_kind 30 (by decide)
  rw [linkTyped] at links
  have equation (u : Arm64.State) : exec (.memory false .x 30 6 (.offset off)) u =
      {u with mem := u.mem.writeLE (u.readX 6+off) 8 (u.readX 30), pc := u.pc+4} := by
    simp [Lower.exec_memory, execMemory, address, writeback, Size.bytes, State.readX]
  rw [equation s, equation t]
  refine ⟨h.regs, h.sp, h.flags, h.vectors, ?_⟩
  rw [← frameEq]
  exact p.live_save resume initialized _ _ h.mem _ member _ _ links

theorem mark_agrees (keep : Addr → Prop) (a b : Addr → Bool) (base : Addr) (bytes : Nat)
    (same : ∀ addr, keep addr → a addr = b addr) :
    ∀ addr, keep addr → mark a base bytes addr = mark b base bytes addr := by
  intro addr member
  simp only [mark, same addr member]

theorem ready_of_allowed (s : Paths.MState) (slot : Addr)
    (allowed : Showcase.FragmentV1.FragmentV1Machine.AccessAllowed s ⟨true,slot,8⟩) :
    ready s.initialized slot := by
  obtain ⟨_, region, member, nowrap, lower, upper, initialized⟩ := allowed
  exact initialized

/-- Old all-prefix safety supplies the initialized bytes on every actual LR
reload. Normal stores must satisfy StoreOutside, so they cannot manufacture a
ready private slot without the checked save rule. -/
theorem restore_ready_from_safety (a : Showcase.FragmentV1.EntryInput)
    (fuel : Nat) (s : Paths.MState) (off : Addr) (positive : 0 < fuel)
    (safe : Showcase.FragmentV1.FragmentV1Machine.DataSafe a fuel s)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) =
      some (.memory true .x 30 6 (.offset off))) :
    ready s.initialized (s.machine.readX 6+off) := by
  apply ready_of_allowed
  apply safe.2 0 positive s rfl _ decoded
  simp [Lower.accesses, address, State.readX, Size.bytes]

theorem ghost_save_step (s : Paths.MState) (off : Addr)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) =
      some (.memory false .x 30 6 (.offset off))) :
    Showcase.FragmentV1.FragmentV1Machine.step s = some {
      machine := exec (.memory false .x 30 6 (.offset off)) s.machine
      initialized := mark s.initialized (s.machine.readX 6+off) 8
      entry := s.entry } := by
  simp [Showcase.FragmentV1.FragmentV1Machine.step, Arm64.step, decoded,
    Showcase.FragmentV1.FragmentV1Machine.written, Conformance.stores, address,
    Size.bytes, State.readX]
  rfl

end Layout.AddressUse
