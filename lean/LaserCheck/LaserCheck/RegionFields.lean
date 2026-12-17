import LaserCheck.RegionBlocks

namespace Laser.RegionCredits

-- @ref LLP 0046.044.001#complete-a-traversal-before-reloading-a-field
-- Abstract execution at the boundary of the word and field models.
-- The adapter supplies the size of each stream. Run.read assumes
-- the stream bounds, congruence and identity of loaded bytes.
-- In particular, no premise states
-- that every field was checked, or that a loaded value is valid.
def inGroup (limit : Nat → Nat) (l : Loan) (value : Nat) : Prop :=
  value < limit l.cap ∧ 2^l.alignBits ∣ value

def LowZero (x b : Nat) := 2 ∣ x / 2^b

theorem grouped {x k : Nat} : (∀ b < k, LowZero x b) ↔ 2^k ∣ x := by
  induction k with
  | zero => simp
  | succ k ih =>
    rw [Nat.pow_succ]
    constructor
    · intro all
      have top : 2 ∣ x / 2^k := all k (by omega)
      have small := ih.mp fun b hb => all b (by omega)
      have use := Nat.mul_dvd_mul_left (2^k) top
      rwa [Nat.mul_div_cancel' small] at use
    · intro div b hb
      by_cases eq : b = k
      · subst b
        obtain ⟨n,rfl⟩ := div
        unfold LowZero
        rw [Nat.mul_assoc, Nat.mul_div_cancel_left _ (Nat.pow_pos (by decide))]
        exact Nat.dvd_mul_right _ _
      · exact ih.mpr (Nat.dvd_trans (Nat.dvd_mul_right _ _) div) b (by omega)

-- @ref LLP 0046.044.006#review-revision — optional word offsets.
def ValidField (limit : Nat → Nat) (c : Column) (x : Nat) :=
  x = 4294967295 ∨ (x < limit c.table.cap ∧ 2^c.table.alignBits ∣ x)

-- @ref LLP 0046.044.007#revision — observations accumulate at
-- successive offsets on ONE immutable snapshot. This applies to both
-- a separate scan and a check fused into the validator. No premise
-- states that a particular future reload addresses a valid value.
inductive Observed (limit : Nat → Nat) (c : Column) (words : Nat → Nat) : Nat → Prop
  | start : Observed limit c words 0
  | next {i} : Observed limit c words i →
      i + 2^c.table.alignBits ≤ limit c.table.cap →
      ValidField limit c (words (i + c.lane)) →
      Observed limit c words (i + 2^c.table.alignBits)

theorem Observed.coverage {limit c words endAt} (trace : Observed limit c words endAt) :
    2^c.table.alignBits ∣ endAt ∧
    ∀ i, i < endAt → 2^c.table.alignBits ∣ i → ValidField limit c (words (i + c.lane)) := by
  induction trace with
  | start => exact ⟨Nat.dvd_zero _, fun _ h => by omega⟩
  | @next j _ _ valid ih =>
    refine ⟨Nat.dvd_add ih.1 (Nat.dvd_refl _), ?_⟩
    intro i lt aligned
    by_cases earlier : i < j
    · exact ih.2 i earlier aligned
    have same : i = j := by
      by_cases ne : i = j
      · exact ne
      have gap := Nat.le_of_dvd (by omega : 0 < i - j) (Nat.dvd_sub aligned ih.1)
      omega
    rwa [same]

-- @ref LLP 0046.044.008#revision — after a reserve or append,
-- the committed prefix has identical words, even if the base changes.
theorem Observed.relocate {limit c before after endAt}
    (trace : Observed limit c before endAt) (lane : c.lane < 2^c.table.alignBits)
    (same : ∀ i, i < endAt → before i = after i) :
    Observed limit c after endAt := by
  induction trace with
  | start => exact .start
  | @next i _ bound valid ih =>
    refine .next (ih (fun j hj => same j (by omega))) bound ?_
    rwa [← same _ (by omega)]

theorem Observed.append {limit c before after endAt}
    (trace : Observed limit c before endAt) (lane : c.lane < 2^c.table.alignBits)
    (same : ∀ i, i < endAt → before i = after i)
    (fits : endAt + 2^c.table.alignBits ≤ limit c.table.cap)
    (accepted : ValidField limit c (after (endAt + c.lane))) :
    Observed limit c after (endAt + 2^c.table.alignBits) :=
  .next (trace.relocate lane same) fits accepted

structure Run (ix : Index) where
  live : List Arc → Prop
  total : Loan → Nat
  left : Loan → List Arc → Nat
  pos : Loan → List Arc → Nat
  field : Loan → Nat → Nat
  limit : Nat → Nat
  -- Low W values only. Narrowing the high half is a separate obligation.
  reg : Nat → List Arc → Nat
  carry : List Arc → Bool
  equal : List Arc → Bool
  words : Table → Nat → Nat
  position : Table → Nat → List Arc → Nat
  observed : ∀ c ∈ ix.columns, Observed limit c (words c.table) (limit c.table.cap)
  capEq : ∀ c ∈ ix.columns, ∀ p, live p → reg c.table.cap p = limit c.table.cap
  -- Interpret the existing induction clock and the register/memory
  -- interface. No premise identifies the lane carrying a good value.
  walkIndex : ∀ c ∈ ix.columns, ∀ e p, live (e::p) → (e.pc,c.table) ∈ ix.walks →
    reg (rhs e.w) p < limit c.table.cap ∧ 2^c.table.alignBits ∣ reg (rhs e.w) p
  formWalk : ∀ c ∈ ix.columns, ∀ e p, live (e::p) → (e.pc,c.table) ∈ ix.walks →
    position c.table (dst e.w) (e::p) = reg (rhs e.w) p
  formIndex : ∀ c ∈ ix.columns, ∀ e p, live (e::p) → matchesTable e.w c.table →
    Justified ix p (.narrow (rhs e.w)) →
    position c.table (dst e.w) (e::p) = reg (rhs e.w) p
  keepPosition : ∀ t r e p, live (e::p) → writes e.s e.w r = false →
    position t r (e::p) = position t r p
  wordLoad : ∀ c ∈ ix.columns, ∀ e p r off, live (e::p) → reads e.w →
    e.s.move = 0 → e.s.cursor = src e.w → fieldOffset e r = some off →
    Justified ix p (.block (src e.w) c.table) →
    position c.table (src e.w) p < limit c.table.cap →
    2^c.table.alignBits ∣ position c.table (src e.w) p →
    0 ≤ off → off.toNat + 4 ≤ 4 * 2^c.table.alignBits →
    reg r (e::p) = words c.table (position c.table (src e.w) p + off.toNat / 4)
  laneSize : ∀ c ∈ ix.columns, c.lane < 2^c.table.alignBits
  cmn : ∀ e p r, live (e::p) → isMaximum e.w r → equal (e::p) = false → reg r (e::p) ≠ 4294967295
  keepEqual : ∀ e p, live (e::p) → flags e.w = false → equal (e::p) = equal p
  miss : ∀ e p r, live (e::p) → missesMaximum e → equal p = false ∧ reg r (e::p) = reg r p
  prev : ∀ e p, live (e::p) → live p
  start : ∀ l ∈ ix.loans, ∀ e p, live (e::p) → e.pc = l.init →
    pos l (e::p) = 0 ∧ left l (e::p) = total l
  stay : ∀ l ∈ ix.loans, ∀ e p, live (e::p) → e.s.dec ≠ l.clock → writes e.s e.w l.scan = false →
    pos l (e::p) = pos l p ∧ left l (e::p) = left l p
  keep : ∀ r e p, live (e::p) → ¬writes e.s e.w r → reg r (e::p) = reg r p
  load : ∀ l ∈ ix.loans, ∀ e p r, live (e::p) → e.s.cursor = l.scan → e.s.move = (l.stride : Int) →
    fieldOffset e r = some 0 → pos l (e::p) = pos l p + l.stride ∧
      left l (e::p) = left l p ∧ reg r (e::p) = field l (pos l p)
  dec : ∀ l ∈ ix.loans, ∀ e p, live (e::p) → e.s.dec = l.clock →
    pos l (e::p) = pos l p ∧ left l p = left l (e::p) + 1
  stable : ∀ l ∈ ix.loans, ∀ p, live p → reg l.cap p = limit l.cap
  cmp : ∀ e p, live (e::p) → compareW e.w → carry (e::p) = false →
    reg (src e.w) (e::p) < reg (rhs e.w) (e::p)
  preserve : ∀ e p, live (e::p) → flags e.w = false → carry (e::p) = carry p
  lower : ∀ e p r k, live (e::p) → lowerEdge e.w e.pc e.to →
    carry p = false ∧ reg r (e::p) = reg r p ∧ reg k (e::p) = reg k p
  bit : ∀ e p r b, live (e::p) → clearEdge e r b → LowZero (reg r (e::p)) b
  read : ∀ l ∈ ix.loans, ∀ e p r off, live (e::p) → e.s.cursor = l.reader →
    fieldOffset e r = some off → off % (l.stride : Int) = 0 →
    ∃ i, i + 4 ≤ total l * l.stride ∧ i % l.stride = 0 ∧ reg r (e::p) = field l i
  flagsZero : ∀ l ∈ ix.loans, ∀ e p, live (e::p) → exhausted e → Justified ix p (.tested l) → left l p = 0
  zero : ∀ l ∈ ix.loans, ∀ e p, live (e::p) → emptyEdge l e → left l p = 0

def Run.scan {ix} (t : Run ix) (l : Loan) (p : List Arc) :=
  Prefix (t.field l) (inGroup t.limit l) l.stride (t.total l) (t.pos l p) (t.left l p)

def Run.inv {ix} (t : Run ix) (p : List Arc) : Fact → Prop
  | .block r block => ∀ c ∈ ix.columns, block = c.table →
      t.position c.table r p < t.limit c.table.cap ∧ 2^c.table.alignBits ∣ t.position c.table r p
  | .optional r c => ValidField t.limit c (t.reg r p)
  | .maximum r => t.equal p = false → t.reg r p ≠ 4294967295
  | .scanned l | .tested l => l ∈ ix.loans ∧ t.scan l p
  | .pending l r => l ∈ ix.loans ∧ ∃ pos,
    Prefix (t.field l) (inGroup t.limit l) l.stride (t.total l) pos (t.left l p) ∧
    t.pos l p = pos + l.stride ∧ t.reg r p = t.field l pos
  | .complete l => l ∈ ix.loans ∧ ∃ pos, Prefix (t.field l) (inGroup t.limit l) l.stride (t.total l) pos 0
  | .below r k => t.reg r p < t.reg k p
  | .compared r k => t.carry p = false → t.reg r p < t.reg k p
  | .zeroBit r b => LowZero (t.reg r p) b
  | _ => True

theorem paidStep {ix e p needs l} (t : Run ix) (live : t.live (e::p))
    (why : needs ∈ paid e l)
    (ih : ∀ x ∈ needs, t.inv p x) :
    l ∈ ix.loans ∧ t.scan l (e::p) := by
  unfold paid at why
  split at why
  · contradiction
  rename_i deb
  obtain ⟨r,_,rfl⟩ := List.mem_map.mp why
  obtain ⟨known,pos,walk,atPos,eq⟩ := ih (.pending l r) (by simp)
  refine ⟨known,?_⟩
  have seen : inGroup t.limit l (t.reg r p) := by
    constructor
    · rw [← t.stable l known p (t.prev e p live)]
      exact ih (.below r l.cap) (by simp)
    · exact grouped.mp fun b hb => ih (.zeroBit r b) (by simp [hb])
  obtain ⟨still,minus⟩ := t.dec l known e p live (by simpa using deb)
  rw [eq] at seen
  rw [minus] at walk
  unfold Run.scan
  rw [still,atPos]
  exact .step walk seen

theorem fromReload {ix e p r accept needs} (t : Run ix) (live : t.live (e::p))
    (src : needs ∈ reloads ix e r accept) (ih : ∀ x ∈ needs, t.inv p x) :
    ∃ l ∈ ix.loans, accept l ∧ inGroup t.limit l (t.reg r (e::p)) := by
  unfold reloads at src
  split at src
  · contradiction
  rename_i off loaded
  obtain ⟨l,mem,h⟩ := List.mem_filterMap.mp src
  split at h
  · rename_i found
    simp at h found
    obtain ⟨_,_,done⟩ := ih (.complete l) (by simp [← h])
    obtain ⟨i,within,aligned,value⟩ := t.read l mem e p r off live found.1.1 loaded found.1.2
    refine ⟨l,mem,found.2,?_⟩
    rw [value]
    exact completeReload done within aligned
  · contradiction

theorem fromColumn {ix e p needs r accept} (t : Run ix) (live : t.live (e::p))
    (h : needs ∈ refineColumns ix e r accept)
    (ih : ∀ x ∈ needs, t.inv p x) :
    ∃ c ∈ ix.columns, accept c ∧ t.reg r (e::p) < t.reg c.table.cap (e::p) ∧
      2^c.table.alignBits ∣ t.reg r (e::p) := by
  unfold refineColumns at h
  split at h
  · rename_i edge
    obtain ⟨c,mem,pair⟩ := List.mem_filterMap.mp h
    split at pair
    · rename_i accepted
      simp at pair
      subst needs
      obtain ⟨ne,same⟩ := t.miss e p r live edge
      have nz := ih (.maximum r) (by simp) ne
      have valid : ValidField t.limit c (t.reg r p) := ih (.optional r c) (by simp)
      refine ⟨c,mem,accepted,?_⟩
      rw [same,t.capEq c mem _ live]
      exact valid.resolve_left nz
    · contradiction
  · contradiction

theorem pathFields {ix p f} (t : Run ix) (why : Justified ix p f) :
    t.live p → t.inv p f := by
  induction why with
  | @push e p f needs deriv proof ih =>
    intro live
    have back := fun x hx => ih x hx (t.prev e p live)
    cases f with
    | block r block =>
      intro c mem eq
      subst block
      simp only [support] at deriv
      split at deriv
      · rename_i walk
        simp at walk
        rw [← walk.1,t.formWalk c mem e p live walk.2]
        exact t.walkIndex c mem e p live walk.2
      simp only [prior] at deriv
      split at deriv
      · rename_i origin
        simp only [Bool.and_eq_true,beq_iff_eq] at origin
        simp at deriv
        subst needs
        have narrow := proof (.narrow (rhs e.w)) (by simp)
        rw [← origin.1.1.1,t.formIndex c mem e p live origin.2 narrow]
        constructor
        · rw [← t.capEq c mem p (t.prev e p live)]
          exact back (.below (rhs e.w) c.table.cap) (by simp)
        · exact grouped.mp fun b hb => back (.zeroBit (rhs e.w) b) (by simp [hb])
      · split at deriv
        · contradiction
        rename_i same
        simp at deriv
        rw [t.keepPosition c.table r e p live (by simp [same])]
        exact back (.block r c.table) (by simp [deriv]) c mem rfl
    | optional r c =>
      change ValidField t.limit c (t.reg r (e::p))
      simp only [support] at deriv
      split at deriv
      · rename_i found
        obtain ⟨mem,field⟩ := Bool.and_eq_true_iff.mp found
        have member := List.contains_iff_mem.mp mem
        have need : Fact.block (src e.w) c.table ∈ needs := by simp at deriv; simp [deriv]
        have pair := back _ need c member rfl
        simp only [Column.readsLane,Bool.and_eq_true,beq_iff_eq] at field
        obtain ⟨⟨⟨⟨⟨isRead,_⟩,noMove⟩,cursor⟩,_⟩,offset⟩ := field
        have fit := t.laneSize c member
        rw [t.wordLoad c member e p r _ live isRead noMove cursor offset (proof _ need) pair.1 pair.2
          (by omega) (by omega)]
        have bytes : ((4 : Int) * c.lane).toNat / 4 = c.lane := by omega
        rw [bytes]
        exact (t.observed c member).coverage.2 _ pair.1 pair.2
      · simp only [prior] at deriv
        split at deriv
        · contradiction
        rename_i same
        simp at deriv
        rw [t.keep r e p live same]
        exact back (.optional r c) (by simp [deriv])
    | maximum r =>
      change t.equal (e::p) = false → t.reg r (e::p) ≠ 4294967295
      simp only [support] at deriv
      split at deriv
      · exact t.cmn e p r live ‹_›
      simp only [prior] at deriv
      split at deriv
      · contradiction
      rename_i kept
      split at deriv
      · contradiction
      rename_i same
      simp at deriv
      rw [t.keepEqual e p live (by simp [kept]),t.keep r e p live same]
      exact back (.maximum r) (by simp [deriv])
    | scanned l =>
      simp only [support] at deriv
      split at deriv
      · rename_i known
        rcases List.mem_append.mp deriv with h|h
        · simp only [prior] at h
          split at h
          · rename_i fresh
            obtain ⟨cursor,counter⟩ := t.start l (List.contains_iff_mem.mp known) e p live
              (by simpa using fresh)
            refine ⟨List.contains_iff_mem.mp known,?_⟩
            unfold Run.scan
            rw [cursor,counter]
            exact .start
          split at h
          · contradiction
          rename_i keep
          simp at h keep
          obtain ⟨mem,scan⟩ := back (.scanned l) (by simp [h])
          obtain ⟨cursor,counter⟩ := t.stay l mem e p live keep.1 keep.2
          refine ⟨mem,?_⟩
          unfold Run.scan
          rw [cursor,counter]
          exact scan
        · exact paidStep t live h back
      · contradiction
    | pending l r =>
      simp only [support] at deriv
      split at deriv
      · rename_i load
        simp at deriv load
        obtain ⟨mem,scan⟩ := back (.scanned l) (by simp [deriv])
        obtain ⟨cursor,counter,got⟩ :=
          t.load l mem e p r live load.1.1 load.1.2 load.2
        refine ⟨mem,t.pos l p,?_,cursor,got⟩
        rw [counter]
        exact scan
      · simp only [prior] at deriv
        split at deriv
        · contradiction
        rename_i stay
        split at deriv
        · contradiction
        rename_i keep
        simp at stay deriv
        obtain ⟨mem,pos,walk,atPos,got⟩ := back (.pending l r) (by simp [deriv])
        obtain ⟨cursor,counter⟩ := t.stay l mem e p live stay.1 stay.2
        refine ⟨mem,pos,?_,cursor.trans atPos,(t.keep r e p live keep).trans got⟩
        rw [counter]
        exact walk
    | tested l =>
      simp only [support] at deriv
      split at deriv
      · exact paidStep t live deriv back
      · contradiction
    | complete l =>
      simp only [support, prior, Option.toList_some] at deriv
      split at deriv
      · rename_i done
        simp only [List.mem_cons,List.not_mem_nil,or_false] at deriv
        rcases deriv with h|h
        · obtain ⟨mem,scan⟩ := back (.tested l) (by simp [h])
          have zero := t.flagsZero l mem e p live done (proof _ (by simp [h]))
          refine ⟨mem,t.pos l p,?_⟩
          rw [← zero]
          exact scan
        · exact back (.complete l) (by simp [h])
      split at deriv
      · rename_i empty
        simp only [List.mem_cons,List.not_mem_nil,or_false] at deriv
        rcases deriv with h|h
        · obtain ⟨mem,scan⟩ := back (.scanned l) (by simp [h])
          refine ⟨mem,t.pos l p,?_⟩
          rw [← t.zero l mem e p live empty]
          exact scan
        · exact back (.complete l) (by simp [h])
      · simp at deriv
        exact back (.complete l) (by simp [deriv])
    | compared r k =>
      simp only [support, prior] at deriv
      split at deriv
      · rename_i here
        simp at here
        rw [← here.1.2, ← here.2]
        exact t.cmp e p live here.1.1
      split at deriv
      · contradiction
      rename_i kept
      split at deriv
      · contradiction
      rename_i same
      simp at deriv kept
      change t.carry (e::p) = false → t.reg r (e::p) < t.reg k (e::p)
      rw [t.preserve e p live kept.1,t.keep r e p live same,
        t.keep k e p live (by simp [kept.2])]
      exact back (.compared r k) (by simp [deriv])
    | below r k =>
      change t.reg r (e::p) < t.reg k (e::p)
      simp only [support] at deriv
      have old : needs ∈ (prior ix.tables e (.below r k)).toList →
          t.reg r (e::p) < t.reg k (e::p) := by
        intro haveOld
        simp only [prior] at haveOld
        split at haveOld
        · contradiction
        rename_i sameK
        split at haveOld
        · contradiction
        rename_i sameR
        simp at haveOld
        rw [t.keep r e p live sameR,t.keep k e p live sameK]
        exact back (.below r k) (by simp [haveOld])
      split at deriv
      · rename_i edge
        rcases List.mem_cons.mp deriv with h | h
        · obtain ⟨low,a,b⟩ := t.lower e p r k live edge
          rw [a,b]
          exact back (.compared r k) (by simp [h]) low
        · exact old h
      · rcases List.mem_append.mp deriv with prev | column
        case inr =>
          obtain ⟨c,_,cap,lt,_⟩ := fromColumn t live column back
          simpa [show c.table.cap = k by simpa using cap] using lt
        rcases List.mem_append.mp prev with h | h
        · exact old h
        · obtain ⟨l,mem,cap,below,_⟩ := fromReload t live h back
          simp at cap
          rw [← cap,t.stable l mem _ live]
          exact below
    | zeroBit r b =>
      simp only [support] at deriv
      split at deriv
      · exact t.bit e p r b live ‹_›
      rcases List.mem_append.mp deriv with prev | column
      case inr =>
        obtain ⟨c,_,lt,_,align⟩ := fromColumn t live column back
        exact grouped.mpr align b (by simpa using lt)
      rcases List.mem_append.mp prev with h | h
      · simp only [prior] at h
        split at h
        · contradiction
        rename_i same
        simp at h
        change LowZero (t.reg r (e::p)) b
        rw [t.keep r e p live same]
        exact back (.zeroBit r b) (by simp [h])
      · obtain ⟨l,_,lt,_,align⟩ := fromReload t live h back
        exact grouped.mpr align b (by simpa using lt)
    | _ => trivial

def CompletedFields (ws : Words) (code : List Site) (ix : Index) :=
  ∀ (t : Run ix) pc path, Walk ws code pc path → t.live path →
    ∀ l, Fact.complete l ∈ ix.atPC pc → ∀ off, off + 4 ≤ t.total l * l.stride →
      off % l.stride = 0 → inGroup t.limit l (t.field l off)

theorem completedAt {ws code ix} (checked : indexedEdges ws code ix) :
    CompletedFields ws code ix := by
  intro t pc path walk live l fact off bounds aligned
  obtain ⟨_,_,done⟩ := pathFields t (onPath checked walk _ fact) live
  exact completeReload done bounds aligned

def Checked (ws : Words) (bs : Bases) (cs : List Clock) (ts : List ExitTest) (ix : Index)
    (code : List Site) (budgets : List Budget) : Prop :=
    validImage ws bs cs ts ix code budgets ∧
    (∀ pc path, Walk ws code pc path → ∀ f ∈ ix.atPC pc, Justified ix path f) ∧
    (∀ (t : Run ix) pc path, Walk ws code pc path → t.live path →
      ∀ f ∈ ix.atPC pc, t.inv path f) ∧
    CompletedFields ws code ix ∧
    (∀ pc path, Walk ws code pc path → ∀ s, code[pc]? = some s →
      allowsBlock bs (ix.atPC pc) (ws.getD pc 0) s.op →
      Covered bs ix path (ws.getD pc 0) s.op) ∧
    ∀ b ∈ budgets, ∀ start pc c used s,
      Visit code b.key start pc c used → code[pc]? = some s →
      (s.op.dec ≠ 16 → 0 < c s.op.dec) ∧ used + need b.key s.op ≤ b.ask 0 start

theorem certified {ws bs cs ts ix code budgets}
    (h : validImage ws bs cs ts ix code budgets) :
    Checked ws bs cs ts ix code budgets := by
  refine ⟨h, ?_⟩
  unfold validImage at h
  have edges := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp
    (Bool.and_eq_true_iff.mp h).1).1).2
  refine ⟨fun _ _ walk => onPath edges walk,
    fun t _ _ walk live _ mem => pathFields t (onPath edges walk _ mem) live,
    completedAt edges,
    fun _ _ walk _ _ => coverAt edges walk, ?_⟩
  intro b hb _ _ _ _ _
  exact safe (Bool.and_eq_true_iff.mp
    (List.all_eq_true.mp (Bool.and_eq_true_iff.mp h).2 b hb)).2

-- @ref LLP 0046.044.009#revision — exact element addresses at
-- every decoded use of a requested root. The hardware interface
-- supplies physical extents and canonical X values for W indices.
-- Interpret a live positive or already-decremented loop counter in
-- stride units. This is a machine interface assumption, independent
-- of the row group. Derive the grouped bound from the decoded clock.
def CounterUnits (cs : List Clock) (code : List Site) {ix} (run : Run ix)
    (pc : Nat) (path : List Arc) : Prop :=
  ∀ c ∈ cs, c.live pc → !c.atEntry → c.mask = 0 → c.form ≠ .wide →
    (if c.up then code[pc]?.any (fun s => s.positive.contains c.slot)
     else (ix.atPC pc).contains (.stepped c.dest)) = true →
    ∃ units rest, run.reg c.dest path = units * c.stride ∧
      run.reg c.input path = run.reg c.dest path + rest + 1

-- For memory-derived indices the checker below instead derives
-- both the bound and each low bit from the predecessors.
def RowAddresses (ws : Words) (ix : Index) (code : List Site) (cs : List Clock)
    (requests : List (Table × Nat)) : Prop :=
  ∀ (t : Table) size, (t,size) ∈ requests → ∀ (run : Run ix) pc path,
    Walk ws code pc path → run.live path → pc < ws.length →
    let w := ws.getD pc 0
    let i := run.reg (rhs w) path
    let group := 2^t.alignBits
    readsRoot w t.root →
    scaled w ∧ src w = t.root ∧
    ∀ n, run.reg t.cap path = n * group →
      CounterUnits cs code run pc path →
      ((pc,t) ∈ ix.walks ∨ Justified ix path (.narrow (rhs w))) ∧
      i * 2^(bits w 10 6) = i / group * size ∧ i / group < n

theorem exactAt {ws bs cs ts ix code budgets requests}
    (ok : Checked ws bs cs ts ix code budgets) (rows : exactRows ws ix requests) :
    RowAddresses ws ix code cs requests := by
  intro t size mem run pc path walk live inside w i group read
  unfold exactRows at rows
  have choice := List.all_eq_true.mp (Bool.and_eq_true_iff.mp rows).2 _ mem
  simp only [Bool.and_eq_true, beq_iff_eq] at choice
  obtain ⟨⟨⟨_,width⟩,_⟩,allPC⟩ := choice
  have hit := List.all_eq_true.mp allPC pc (List.mem_range.mpr inside)
  change readsRoot (ws.getD pc 0) t.root = true at read
  simp only [read, Bool.not_true, Bool.false_or, Bool.and_eq_true,
    Bool.or_eq_true, beq_iff_eq, List.contains_iff_mem] at hit
  obtain ⟨⟨⟨⟨op,base⟩,_⟩,shift⟩,cases⟩ := hit
  refine ⟨op,base,?_⟩
  intro n count step
  have scale : group * 2^(bits w 10 6) = size := by
    unfold w
    rw [shift]
    exact width
  have finish := rowAddress (i:=i) (n:=n) (stride:=2^(bits w 10 6))
    (size:=size) (group:=group) (Nat.pow_pos (by decide))
  rcases cases with clock | ⟨⟨narrow,below⟩,zeros⟩
  · have valid := ok.1
    simp only [validImage, Bool.and_eq_true] at valid
    obtain ⟨⟨⟨⟨⟨⟨⟨⟨⟨_,walks⟩,_⟩,_⟩,_⟩,_⟩,_⟩,_⟩,_⟩,_⟩ := valid
    have active : walkOK ws code cs ix pc t := List.all_eq_true.mp walks (pc,t) clock
    unfold walkOK at active
    obtain ⟨c,member,h⟩ := List.any_eq_true.mp (Bool.and_eq_true_iff.mp active).2
    simp only [Bool.and_eq_true,beq_iff_eq,bne_iff_ne] at h
    obtain ⟨⟨⟨⟨⟨⟨⟨hc,reg⟩,cap⟩,init⟩,mask⟩,form⟩,stride⟩,credit⟩ := h
    obtain ⟨units,rest,index,total⟩ := step c member hc init mask form credit
    have eq : i = units * c.stride := by rw [← index,reg]
    have aligned : group ∣ i := eq.symm ▸ Nat.dvd_mul_left_of_dvd (Nat.dvd_of_mod_eq_zero stride) units
    rw [cap,reg] at total
    have small : i < run.reg t.cap path := by rw [total]; unfold i w; omega
    exact ⟨.inl clock,finish aligned (count ▸ small) scale⟩
  · have inv := ok.2.2.1 run pc path walk live
    have lt : i < run.reg t.cap path := inv _ below
    have aligned : group ∣ i := grouped.mp fun b hb =>
      inv _ (List.contains_iff_mem.mp (List.all_eq_true.mp zeros b (List.mem_range.mpr hb)))
    exact ⟨.inr (ok.2.1 pc path walk _ narrow),finish aligned (count ▸ lt) scale⟩

end Laser.RegionCredits
