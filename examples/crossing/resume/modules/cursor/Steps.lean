-- @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
import Schedule
open ArmBlock ArmBlock.ByteAccess Laser.Edit Laser.Edit.K.Product
namespace PCs.Machine
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000
variable {ws : Words} {a : Plan} {e : Env} {s : State} {c d t : View} {h : Heap}
  {es : List Event} {r : Row} {p n : Nat} {b : Bytes}

theorem low {p : Nat} (small : p < limit) : W p = p := Nat.mod_eq_of_lt small
theorem full {p : Nat} (small : p < 2^64) : X p = p := Nat.mod_eq_of_lt small

theorem endWalk (ok : matchesPlan ws a) (mem : MemoryAt c d t e h b)
    (empty : s.result = none) (out : s.r 6 = e.output)
    (events : r.events = es) (same : r.heap = h) (answer : X (s.r 10) = r.see d) :
    Result ws c d t e a.done s es r := by
  have limitOut := mem.endSlot
  have output : Addr.get s (s.r 6) (.plus 0) = e.output := by
    simp [Addr.get,out,full (show e.output < 2^64 by omega)]
  have model : models e r.heap := by rw [same]; exact mem.mem
  have suffix : fetch ws a.done = some (.output64 10 6 (.plus 0)) ∧
      fetch ws (a.done+1) = some (.act (.mov 0 0)) ∧ fetch ws (a.done+2) = some .ret := by
    rw [instruction ok,instruction ok,instruction ok]
    rcases a with ⟨early,copy,wide,exit⟩
    cases exit <;> exact ⟨rfl,rfl,rfl⟩
  exact ⟨[],_,.finish ⟨empty,10,6,.plus 0,_,_,suffix.1,output,answer,
    .plain suffix.2.1 rfl .same,suffix.2.2,rfl,rfl,rfl⟩,
    events,model,mem.slot,mem.endSlot,by simp⟩

theorem failure (ok : matchesPlan ws a) (mem : MemoryAt c d t e h b)
    (empty : s.result = none) (out : s.r 6 = e.output)
    (events : r.events = es) (same : r.heap = h) (answer : r.see d = limit) :
    Result ws c d t e a.bad s es r := by
  rcases a with ⟨early,copy,wide,exit⟩
  cases exit
  · refine step (instruction ok 19) rfl ?_
    exact endWalk ok mem empty out events same answer.symm
  · refine step (instruction ok 19) rfl ?_
    exact endWalk ok mem empty out events same answer.symm
  · refine step (instruction ok 24) rfl ?_
    refine step (instruction ok 25) rfl ?_
    exact endWalk ok mem empty out events same answer.symm

structure Loop (c d t : View) (e : Env) (s : State) (p n : Nat) : Prop where
  src : s.r 0 = c.base
  size : W (s.r 1) = c.len
  dst : n < d.len → s.r 2 = 4*(d.base+n)
  tab : s.r 4 = t.base
  out : s.r 6 = e.output
  empty : s.result = none
  pc : s.r 9 = p
  left : s.r 11 = min c.len d.len - n

theorem sub (x y : Nat) (ok : y ≤ W x) :
    W (x+18446744073709551616-X y) = W x-y := by
  unfold W at ok
  rw [full (show y < 2^64 by omega)]
  unfold W
  omega

theorem copyPC {k} (code : fetch ws k = some save) (state : Loop c d t e s p n)
    (small : p < limit)
    (rest : ∀ z, Loop c d t e z p n → z.r 10 = p → z.r 14 = s.r 14 →
      Result ws c d t e (k+1) z es r) : Result ws c d t e k s es r := by
  have pcLow : s.low 9 = p := by simp [State.low,state.pc,low small]
  refine step code rfl ?_
  exact rest _ ⟨state.src,state.size,state.dst,state.tab,state.out,state.empty,state.pc,state.left⟩
    pcLow rfl

theorem subtract {k} (code : fetch ws k = some minus) (state : Loop c d t e s p n)
    (live : p < c.len)
    (rest : ∀ z, Loop c d t e z p n → z.r 10 = s.r 10 → z.r 13 = s.r 13 →
      z.r 14 = c.len-p → Result ws c d t e (k+1) z es r) : Result ws c d t e k s es r := by
  have diff : W (s.r 1+18446744073709551616-X (s.r 9*2^0)) = c.len-p := by
    rw [sub _ _ (by simp [state.size,state.pc,Nat.le_of_lt live]),state.size,state.pc]
    simp
  have go : next e k s minus = some (k+1,s.set 14 (c.len-p)) := by
    simp only [minus,next,exec,Operand.get,clip, Bool.false_eq_true,ite_false,diff,Option.map_some]
  refine step code go ?_
  exact rest _ ⟨state.src,state.size,state.dst,state.tab,state.out,state.empty,state.pc,state.left⟩
    rfl rfl rfl

-- Compute the two loads from the current replayed memory. The
-- destination of the second is also its index on entry.
theorem look (ok : matchesPlan ws a) (mem : MemoryAt c d t e h b)
    (state : Loop c d t e s p n) (live : p < c.len)
    (sizeT : t.len = 256) {w : Fin 256} (atPC : b (c.base+p) = w)
    (rest : ∀ z, Loop c d t e z p n → z.r 10 = p → z.r 13 = table b t w →
      z.r 14 = c.len-p → Result ws c d t e 10 z es r) :
    Result ws c d t e 6 s es r := by
  have small := Nat.lt_trans live mem.code.1
  have get := mem.src p live
  rw [atPC] at get
  have haveSize : w.val < t.len := sizeT.symm ▸ w.isLt
  have atCode : permits c t 0 (c.base+p) := .inl ⟨rfl,Nat.le_add_right _ _,Nat.add_lt_add_left live _⟩
  have atTable : permits c t 4 (t.base+w.val) := .inr ⟨rfl,Nat.le_add_right _ _,Nat.add_lt_add_left haveSize _⟩
  have ca : c.base+p < 2^64 := Nat.lt_of_lt_of_le (by exact Nat.add_lt_add_left live _) mem.code.2.2.1
  have ta : t.base+w.val < 2^64 := Nat.lt_of_lt_of_le (Nat.add_lt_add_left haveSize _) mem.sizes.2.2.1
  have index (z : State) (saved : Bool) (r0 : z.r 0 = c.base)
      (r9 : z.r 9 = p) (r10 : z.r 10 = p) :
      z.r 0 + z.r (if saved then 10 else 9) = c.base+p := by
    cases saved <;> simp [r0,r9,r10]
  have loads (z : State) (k : Nat) (st : Loop c d t e z p n) (copied : z.r 10 = p)
      (op : fetch ws k = some (data a)) (sizeOp : fetch ws (k+1) = some sizeByte)
      (more : ∀ u, Loop c d t e u p n → u.r 10 = p → u.r 13 = table b t w →
        u.r 14 = z.r 14 → Result ws c d t e (k+2) u es r) :
      Result ws c d t e k z es r := by
    refine read op st.empty (index _ a.saved st.src st.pc copied) ca atCode get ?_
    refine read sizeOp st.empty (show z.r 4 + w.val = t.base+w.val by rw [st.tab])
      ta atTable (mem.tab _ haveSize) ?_
    exact more _ ⟨st.src,st.size,st.dst,st.tab,st.out,st.empty,st.pc,st.left⟩ copied rfl rfl
  rcases a with ⟨early,saved,wide,exit⟩
  cases early
  · refine copyPC (instruction ok 6) state small ?_
    intro z st savedPC _
    refine loads z 7 st savedPC (instruction ok 7) (instruction ok 8) ?_
    intro u st' stored count _
    refine subtract (instruction ok 9) st' live ?_
    intro v st'' kept same diff
    exact rest v st'' (kept.trans stored) (same.trans count) diff
  · refine subtract (instruction ok 6) state live ?_
    intro z st _ _ diff
    refine copyPC (instruction ok 7) st small ?_
    intro y st' savedPC eq
    refine loads y 8 st' savedPC (instruction ok 8) (instruction ok 9) ?_
    intro u st'' stored count kept
    exact rest u st'' stored count (kept.trans (eq.trans diff))

end PCs.Machine
