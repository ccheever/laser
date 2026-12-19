-- @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
import Advance
open ArmBlock ArmBlock.ByteAccess Laser.Edit Laser.Edit.K.Product
namespace PCs.Machine
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000
variable {f : Field} {ws : Words} {a : Plan} {e : Env} {s : State} {c d t : View} {h : Heap}
  {es : List Event} {r : Row} {p n : Nat} {b : Bytes}

theorem runs (ok : matchesPlan f ws a) (sizeT : t.len = 256)
    (path : ScanWith (table b t) b c d p n h es r)
    (mem : MemoryAt f c d t e h b) (st : Loop f c d t e s p n)
    (count : n ≤ p) (cap : n ≤ d.len) (saved : p = c.len → s.r 10 = last d n h) :
    Result f ws c d t e (resumePC c d p n) s es r := by
  induction path generalizing e s with
  | @done n h es =>
    simp only [resumePC,ite_true]
    refine endWalk ok mem st.empty st.out rfl rfl ?_
    rw [saved rfl]
    change X (last d n h) = last d n h
    apply full
    unfold last
    split
    · decide
    · exact Nat.lt_trans (BitVec.isLt _) (by decide)
  | @failed p n h es w why live atPC reason bad =>
    have answer : (Row.mk p n why w.val h es).see d = limit := by
      simp [Row.see,Row.count,bad,last]
    simp only [resumePC,Nat.ne_of_lt live,ite_false]
    by_cases fullCap : n = d.len
    · rw [ite_eq_left fullCap]
      exact failure ok mem st.empty st.out rfl rfl answer
    rw [ite_eq_right fullCap]
    refine guardPC ok mem st live sizeT atPC ?_
    intro z st' _ _
    have stop : table b t w = 0 ∨ c.len-p < table b t w := by
      unfold error at reason
      repeat' first | omega | split at reason
    rw [ite_eq_left stop]
    exact failure ok mem st'.empty st'.out rfl rfl answer
  | @emit p n h es w r live atPC good tail ih =>
    obtain ⟨pos,fits,free⟩ := room good cap
    simp only [resumePC,Nat.ne_of_lt live,Nat.ne_of_lt free,ite_false]
    refine guardPC ok mem st live sizeT atPC ?_
    intro z st' pc width
    rw [ite_eq_right (by omega)]
    refine advance ok mem st' live free count pc width pos fits ?_
    intro u state prev
    have small := Nat.lt_trans live mem.code.1
    refine ih (saveCell mem free small) state (by omega) free ?_
    intro _
    simp [prev,last,write,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show p < 2^32 from small)]

-- @ref LLP 0050.001.008#checking-both-choices
-- At the call the argument is the actual record base. A suffix can
-- instead begin with the register already pointing at its column.
structure Input (c d t : View) (e : Env) (s : State) (column : Nat := 0) : Prop where
  src : s.r 0 = c.base
  size : W (s.r 1) = c.len
  dst : s.r 2 = if column = 0 then 4*d.base else X (4*d.base + 4*column)
  cap : W (s.r 3) = d.len
  tab : s.r 4 = t.base
  count : W (s.r 5) = t.len
  out : s.r 6 = e.output
  empty : s.result = none

theorem beginWalk (ok : matchesPlan f ws a) (mem : MemoryAt f c d t e h b)
    (input : Input c d t e s f.column)
    (good : t.len = 256 → (min c.len d.len = 0 → r.events = [] ∧ r.heap = h ∧ r.see d = limit) ∧
      (∀ u, Loop f c d t e u 0 0 → 0 < min c.len d.len → Result f ws c d t e 6 u [] r))
    (bad : t.len ≠ 256 → r.events = [] ∧ r.heap = h ∧ r.see d = limit) :
    Result f ws c d t e 0 s [] r := by
  let z := s.flags (compare32 t.len 256)
  have start : next e 0 s (.act (.cmp 5 (.imm 256))) = some (1,z) := by
    have eq : W 256 = 256 := rfl
    simp [next,exec,Operand.get,State.low,input.count,eq,z]
  have guard : next e 1 z (.branch .ne 19) =
      some ((if t.len = 256 then 2 else 19),z) := by
    by_cases same : t.len = 256 <;> simp [next,z,State.flags,Flags.test,compare32,same]
  refine step (instruction ok 0) start ?_
  refine step (instruction ok 1) guard ?_
  by_cases same : t.len = 256
  · rw [ite_eq_left same]
    let y := z.flags (compare32 d.len c.len)
    let v := y.set 11 (min c.len d.len)
    have cmp : next e 2 z (.act (.cmp 3 (.lsl 1 0))) = some (3,y) := by
      simp [next,exec,Operand.get,State.low,y,z,State.flags,input.cap,input.size]
    have select : next e 3 y (.act (.select false 11 3 1 .lo)) = some (4,v) := by
      by_cases small : c.len ≤ d.len
      · simp [next,exec,y,v,z,State.flags,Flags.test,compare32,small,clip,
          input.size,Nat.min_eq_left small]
      · simp [next,exec,y,v,z,State.flags,Flags.test,compare32,small,clip,
          input.cap,Nat.min_eq_right (Nat.le_of_not_ge small)]
    have short : min c.len d.len < limit := Nat.lt_of_le_of_lt (Nat.min_le_left _ _) mem.code.1
    have test : next e 4 v (.zero 11 19) =
        some ((if min c.len d.len = 0 then 19 else 5),v) := by
      have left : v.low 11 = min c.len d.len := low short
      simp [next,left]
    refine step (instruction ok 2) cmp ?_
    refine step (instruction ok 3) select ?_
    refine step (instruction ok 4) test ?_
    by_cases empty : min c.len d.len = 0
    · rw [ite_eq_left empty]
      have done := (good same).1 empty
      exact failure ok mem input.empty input.out done.1 done.2.1 done.2.2
    rw [ite_eq_right empty]
    refine step (instruction ok 5) rfl ?_
    have cursor (free : 0 < d.len) : s.r 2 = f.addr d 0 := by
      have span := f.live d free
      have space := mem.storage.fits
      rw [input.dst]
      simp only [Field.addr, Nat.mul_zero, Nat.add_zero] at span ⊢
      split
      · omega
      · rw [full (by omega)]; omega
    exact (good same).2 _ ⟨input.src,input.size,cursor,input.tab,input.out,
      input.empty,rfl,rfl⟩ (Nat.pos_of_ne_zero empty)
  · rw [ite_eq_right same]
    have done := bad same
    exact failure ok mem input.empty input.out done.1 done.2.1 done.2.2

theorem execute (ok : matchesPlan f ws a) (input : Input c d t e s f.column)
    (mem : MemoryAt f c d t e h b) (sizeT : t.len = 256)
    (path : ScanWith (table b t) b c d 0 0 h [] r) :
    Result f ws c d t e 0 s [] r := by
  refine beginWalk ok mem input (fun _ => ⟨?_,?_⟩) (fun bad => False.elim (bad sizeT))
  · intro empty
    generalize hp : 0 = p at path
    -- Split only the first cursor event. No successful emission
    -- has both a live byte and a free word when the trip cap is zero.
    cases path with
    | done => exact ⟨rfl,rfl,by simp [Row.see,Row.count,last,← hp]⟩
    | failed _ _ _ bad => exact ⟨rfl,rfl,by simp [Row.see,Row.count,bad,last]⟩
    | emit live _ good _ =>
      obtain ⟨_,_,left⟩ := room good (by omega)
      omega
  · intro u st pos
    have live : 0 < c.len := by omega
    have free : 0 < d.len := by omega
    have result := runs ok sizeT path mem st (Nat.le_refl _) (Nat.zero_le _)
      (fun eq => False.elim (Nat.ne_of_lt live eq))
    simpa only [resumePC,Nat.ne_of_lt live,Nat.ne_of_lt free,ite_false] using result

end PCs.Machine
