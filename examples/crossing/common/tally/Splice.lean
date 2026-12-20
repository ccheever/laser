-- @ref LLP 0049.017.014#chunk-contracts
import Mixed
import Returned

-- Lift an existing scalar fragment certificate without restarting
-- execution at its destination. Every branch, even an early exit,
-- must carry the real flags, memory, vector file and prior log.
namespace Splice
open Route Lap Pause Rows Mixed Walking

def Matches (c : Code) (q : Bank) (old : List Event) (n : Nat)
    (fragment : Option Outcome) (whole : Option (Outcome × Bank)) :=
  ∀ t pc l, pc < 2^64 → fragment = some (.done t (BitVec.ofNat 64 pc) l) →
    ∃ (s : State) (k : Nat), s.r = t ∧ n ≤ k ∧
      whole = goes c pc (s,⟨⟨l.mem,l.events ++ old⟩,q⟩) k

section
variable {c : Code} {q : Bank} {old : List Event} {n k pc : Nat}
  {x y : Option Outcome} {u z : Option (Outcome × Bank)}

theorem fork {p : Prop} [Decidable p] (yes : Matches c q old n x u)
    (no : Matches c q old n y z) :
    Matches c q old n (if p then x else y) (if p then u else z) := by
  split <;> assumption

theorem arrive {s : State} {r : Regs} {l : Log} {data : Data} (space : pc < 2^64)
    (budget : n ≤ k) (reg : s.r = r) (trace : data = ⟨⟨l.mem,l.events ++ old⟩,q⟩) :
    Matches c q old n
      (some (.done r (BitVec.ofNat 64 pc) l))
      (execute c policy k pc s data) := by
  subst r data
  intro t dst log h eq
  obtain ⟨r,e,a⟩ := Outcome.done.inj (Option.some.inj eq)
  rw [←BitVec.toNat_inj,BitVec.toNat_ofNat,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt space,Nat.mod_eq_of_lt h] at e
  subst dst log t
  exact ⟨s,k,rfl,budget,rfl⟩

end

def follows (a : Image) (i steps : Nat) (frag : Batch.Cut) :=
  ∀ s (l : Log) q n, Matches (code a) q l.events n
    (frag s.r l.mem) (goes (code a) (a.pc i) (s,⟨l,q⟩) (n+steps))

-- The old writer signature records addresses only. Compare the
-- value-carrying execution as well, preserving every incoming event.
def returns (a : Image) (i k : Nat) :=
  ∀ r m, ∃ out ws, Mapped.writer a i k r m = some out ∧
    List.map Prod.fst ws = out.writes ∧ ∀ (s : State) old q n,
      goes (code a) (a.pc i) ({s with r:=r},⟨⟨m,old⟩,q⟩) (n+k) =
        some (.done out.r out.link ⟨out.stack,Returned.history ws [] ++ old⟩,q)

-- Each local proof gives a budget for the continuation, possibly
-- leaving slack when a branch exits early. The read list and cost
-- work for all incoming flags, Q contents and previous transactions.
def Runs (a : Image) (pc : Nat) (r : Regs) (m : Memory) (base count : Word)
    (out : Slot.Output) :=
  ∃ k writes reads, List.map Prod.fst writes = out.writes ∧
    (∀ x ∈ reads, Within base count x) ∧ ∀ (s : State) old q, normalized q → ∀ n,
    ∃ last, Keeps a.words q last ∧ goes (code a) pc ({s with r:=r},⟨⟨m,old⟩,q⟩) (n+k) =
      some (.done out.r out.link ⟨out.stack,Returned.history writes reads ++ old⟩,last)

variable {a : Image} {r t : Regs} {m : Memory} {i j steps : Nat}
  {out : Slot.Output} {base count : Word} {reads : List Word}

theorem finish (endAt : returns a i steps) (written : Mapped.writer a i steps r m = some out) :
    Runs a (a.pc i) r m base count out := by
  obtain ⟨_,ws,hit,addr,done⟩ := endAt r m
  cases hit.symm.trans written
  exact ⟨steps,ws,[],addr,by simp,fun s old q _ n => ⟨q,fun _ _ => rfl,done s old q n⟩⟩

theorem prepend {frag : Batch.Cut} (step : follows a i steps frag)
    (fits : a.pc j < 2^64)
    (advance : frag r m = some (.done t (BitVec.ofNat 64 (a.pc j)) ⟨m,reads.map Event.read⟩))
    (safe : ∀ x ∈ reads, Within base count x)
    (tail : Runs a (a.pc j) t m base count out) :
    Runs a (a.pc i) r m base count out := by
  obtain ⟨k,ws,rs,addr,allowed,done⟩ := tail
  refine ⟨k+steps,ws,rs ++ reads,addr,?_,?_⟩
  · intro x hx
    exact (List.mem_append.mp hx).elim (allowed x) (safe x)
  intro s old q ok n
  obtain ⟨u,rem,regs,room,eq⟩ :=
    step {s with r:=r} ⟨m,old⟩ q (n+k) t _ _ fits advance
  subst t
  rw [←Nat.add_assoc,eq,show rem = rem-k+k by omega]
  simpa only [Returned.history,List.map_append,List.append_assoc] using
    done u (reads.map Event.read ++ old) q ok (rem-k)

theorem pureStep {frag : Batch.Cut} (step : follows a i steps frag)
    (fits : a.pc j < 2^64) (go : frag r m = Batch.exit (a.pc j) t m)
    (tail : Runs a (a.pc j) t m base count out) :
    Runs a (a.pc i) r m base count out :=
  prepend (reads:=[]) step fits go (by simp) tail

theorem vector {ws : List Nat} {f : Lanes.File} {v : Lanes.Values} {d : Nat}
    (linked : Mixed.linked (code a) (a.pc i) ws)
    (part : ∀ w ∈ ws, w ∈ a.words)
    (endPC : a.pc i+4*ws.length = a.pc j)
    (checked : Lanes.run d ws {} = some f) (closed : Closed f)
    (safe : ∀ x ∈ Lanes.addresses f, Within base count (VectorStep.cell (r d) x))
    (tail : Runs a (a.pc j) (VectorStep.realize m (r d) r v f).gpr m base count out) :
    Runs a (a.pc i) r m base count out := by
  obtain ⟨k,writes,rs,addr,allowed,done⟩ := tail
  let visits := ((Lanes.addresses f).map (VectorStep.cell (r d))).reverse
  refine ⟨k+ws.length,writes,rs ++ visits,addr,?_,?_⟩
  · intro x hx
    rcases List.mem_append.mp hx with seen|read
    · exact allowed x seen
    obtain ⟨y,hy,rfl⟩ := List.mem_map.mp (List.mem_reverse.mp read)
    exact safe y hy
  intro s old q ok n
  obtain ⟨u,fit,kept,eq⟩ := region linked checked closed {s with r:=r} ⟨m,old⟩ v ok
  rw [←Nat.add_assoc,eq,endPC]
  obtain ⟨last,frame,run⟩ := done s (visits.map Event.read ++ old) u fit n
  refine ⟨last,?_,?_⟩
  · intro d keep
    rw [frame d keep]
    apply kept
    exact List.all_eq_true.mpr fun w hw => List.all_eq_true.mp keep w (part w hw)
  simpa only [visits,Returned.history,List.map_append,List.append_assoc] using run

end Splice
