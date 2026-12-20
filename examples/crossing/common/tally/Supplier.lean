-- @ref LLP 0049.017.014#chunk-contracts
import Network

namespace Network
open Route Lap Rows Walking Splice PublicCall PacketView Regions

-- Begin at the actual entry for every width. No path or pre-recorded
-- fragment answers are supplied to the executable.
def body (a : Image) (v : Lanes.Values) (ticks : Nat) : Direct.Body Log := fun s l => do
  let (.done t dst last,_) ← Mixed.goes (code a) a.base (s,⟨l,Mixed.bank v⟩) ticks | none
  return ({r:=t},dst,last)

variable {p : Mapped.Images} {r : Regs} {l : Log} {live : Nat → Lanes.Values}
  {out : Slot.Output}

theorem complete (h : Checked p.validator) (ok : Producer.Checked (Mapped.site p.validator))
    (j : Judgment p r l live out) :
    Runs p.validator p.validator.base (Chain.entry (Mapped.program p) r)
      (Chain.stack r l.mem) (r 0) (if low (r 1) < low (r 2) then 0 else low (r 2)) out := by
  let x := Chain.entry (Mapped.program p) r
  have count : low (x 1) = low (r 1) := Calls.low_low _
  cases j with
  | width bad sent _ =>
    have e : low (x 1) < low (x 2) := by rw [count];exact bad
    have step := ok.cut x (Chain.stack r l.mem)
    rw [Producer.initial,ite_eq_left e] at step
    exact pureStep h.split (j:=2) (fits h (by decide)) step (finish h.badWidth sent)
  | success t valid hit sent _ _ =>
    rw [ite_eq_right valid]
    exact accepted h ok hit sent
  | error t kind valid miss sent _ _ =>
    rw [ite_eq_right valid]
    exact rejected h ok miss sent

-- Extrema separation applies to the updater on success only.
def Supported (r : Regs) (m : Memory) :=
  ¬low (r 1) < low (r 2) → Producer.All r m → Ordinary r m

theorem below (tiny : (low (r 2)).toNat < 64) (m : Memory) : Supported r m :=
  fun _ _ big => False.elim (Nat.not_lt.mpr big tiny)

theorem refused (bad : low (r 1) < low (r 2) ∨ ¬Producer.All r l.mem) : Supported r l.mem :=
  fun width all => False.elim (bad.elim width (· all))

theorem call (checked : Verified p) (h : Checked p.validator) (layout : Regions.Layout r)
    (use : Supported r l.mem) (v : Lanes.Values) :
    Returned.Covered (body p.validator v) p r l := by
  obtain ⟨out,j,fields,sp⟩ := prepared checked layout use (fun _ _ => 0)
  obtain ⟨k,ws,rs,addr,reads,done⟩ := complete h checked.checker j
  apply Returned.supply (k:=k) j fields sp addr reads
  intro n
  let s := {r:=Chain.entry (Mapped.program p) r : State}
  obtain ⟨_,_,go⟩ := done s (start r l).events _ (Mixed.initial v) n
  change Mixed.goes (code p.validator) p.validator.base
      (s,⟨start r l,Mixed.bank v⟩) (n+k) = _ at go
  change body p.validator v (n+k) s (start r l) = _
  unfold body
  rw [go];rfl

-- All widths including tightly clustered successes. Return facts here
-- concern the actual validation call, before the updater is selected.
def Report (p : Mapped.Images) (r : Regs) (l : Log) (out : Slot.Output) :=
  let x := Chain.entry (Mapped.program p) r
  let m := Chain.stack r l.mem
  let w := Slot.load64 out.stack (Wrapper.base r+16)
  out.link = x 30 ∧ out.r 31 = Wrapper.base r ∧
  out.writes = Slot.cells (Wrapper.base r+16) ∧
  Writes.Outside (fun a => a ∈ out.writes) m out.stack ∧
  Runs p.validator p.validator.base x m (r 0) (if low (r 1) < low (r 2) then 0 else low (r 2)) out ∧
  ((low (r 1) < low (r 2) ∧ w = 0x100000000) ∨
   (¬low (r 1) < low (r 2) ∧
     (Producer.Bad r l.mem w ∨
       (w = 0 ∧ Producer.All r l.mem ∧ ∃ q, Slot.Transport x m q ∧
        (Mapped.port p).inspect out.r out.stack =
          some (.call q,Slot.reads (Wrapper.base r))))))

theorem allWidths (h : Checked p.validator) (ok : Verified p)
    (layout : Regions.Layout r) (l : Log) : ∃ out, Report p r l out := by
  let x := Chain.entry (Mapped.program p) r
  let m := Chain.stack r l.mem
  have count : low (x 1) = low (r 1) := Calls.low_low _
  by_cases bad : low (r 1) < low (r 2)
  · obtain ⟨out,sent⟩ := Denial.stop ok.bridge ok.width x (Producer.split x)
      (Wrapper.base r) m rfl rfl rfl rfl (by decide)
    have e : low (x 1) < low (x 2) := by rw [count];exact bad
    have step := ok.checker.cut x m
    rw [Producer.initial,ite_eq_left e] at step
    exact ⟨out,sent.2.1,sent.2.2.1,sent.2.2.2.1,
      Stores.writer p.validator 2 4 sent.1,
      pureStep h.split (j:=2) (fits h (by decide)) step (finish h.badWidth sent.1),
      .inl ⟨bad,sent.2.2.2.2.1⟩⟩
  have legal : ¬low (x 1) < low (x 2) := by rw [count];exact bad
  have room : Chain.Room x := by unfold Chain.Room;rw [count];exact layout.data
  have full := Chain.extent room legal
  have size : Lap.Fits (x 0) (low (x 2)) := by
    have c : (x 0).toNat + (low (low (x 2))).toNat*4 < 2^64 := full.1
    rw [Calls.low_low] at c
    exact Nat.le_of_lt c
  have ctx : Slot.Context x (Wrapper.base r) := Slot.context _ _
  have same := callerKeys layout bad l.mem
  rcases Producer.verify ok.checker x m size legal (fun _ _ => 0) with ⟨t,hit|⟨kind,miss,failure⟩⟩
  · obtain ⟨q,⟨out,sent⟩,transport⟩ := Slot.receive ok.bridge ok.checker hit ctx legal full m
    obtain ⟨written,link,sp,fields,next,_,_,_,_,lo,hi,mem⟩ := sent
    refine ⟨out,link,sp,fields,?_,?_,.inr ⟨bad,.inr ⟨?_,authorized (g:=Mapped.program p)
      same (Producer.authorized hit),q,transport,next⟩⟩⟩
    · split at written
      · exact Stores.writer p.validator 46 4 written
      · exact Stores.writer p.validator 17 3 written
    · rw [ite_eq_right bad]
      exact accepted h ok.checker hit written

    rw [mem]
    exact (Slot.fields _ _ _ _).1
  obtain ⟨out,sent⟩ := Denial.rejected (f:=Mapped.reject p.validator)
    ok.bridge ok.checker ok.errors ctx m miss failure
  refine ⟨out,sent.2.1,sent.2.2.1,sent.2.2.2.1,Stores.reject p kind sent.1,?_,.inr ⟨bad,.inl ?_⟩⟩
  · rw [ite_eq_right bad]
    exact rejected h ok.checker miss sent.1

  rw [sent.2.2.2.2.1]
  exact invalid (g:=Mapped.program p) same failure

-- Supply the actual final bank before projecting onto the scalar ABI.
-- Untouched Q registers preserve all four lanes, hence also their D halves.
theorem preserved (h : Checked p.validator) (report : Report p r l out)
    (v : Lanes.Values) :
    let s := {r:=Chain.entry (Mapped.program p) r : State}
    ∃ k ws rs, ∀ n, ∃ q : Mixed.Bank,
      (∀ d, 8 ≤ d → d < 16 → q d = Mixed.bank v d) ∧
      Mixed.goes (code p.validator) p.validator.base (s,⟨start r l,Mixed.bank v⟩) (n+k) =
        some (.done out.r out.link
          ⟨out.stack,Returned.history ws rs ++ (start r l).events⟩,q) := by
  obtain ⟨_,_,_,_,⟨k,ws,rs,_,_,go⟩,_⟩ := report
  refine ⟨k,ws,rs,?_⟩
  intro n
  obtain ⟨q,frame,eq⟩ := go {r:=r} (start r l).events _ (Mixed.initial v) n
  refine ⟨q,?_,eq⟩
  intro d lo hi
  apply frame
  have saved := List.all_eq_true.mp h.saved (d-8) (by simp;omega)
  rwa [show 8+(d-8) = d by omega] at saved

end Network
