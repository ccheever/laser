-- @ref LLP 0049.017.010.001#byte-inputs-and-register-schedules
import Steps
open ArmBlock ArmBlock.ByteAccess Laser.Edit Laser.Edit.K.Product
namespace PCs.Machine
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000
variable {ws : Words} {a : Plan} {e : Env} {s : State} {c d t : View} {h : Heap}
  {es : List Event} {r : Row} {p n : Nat} {b : Bytes}

theorem guardPC (ok : matchesPlan ws a) (mem : MemoryAt c d t e h b)
    (state : Loop c d t e s p n) (live : p < c.len)
    (sizeT : t.len = 256) {w : Fin 256} (atPC : b (c.base+p) = w)
    (rest : ∀ z, Loop c d t e z p n → z.r 10 = p → z.r 13 = table b t w →
      Result ws c d t e
        (if table b t w = 0 ∨ c.len-p < table b t w then a.bad else 13) z es r) :
    Result ws c d t e 6 s es r := by
  apply look ok mem state live sizeT atPC
  intro z st saved count diff
  have small : table b t w < limit := Nat.lt_trans (b (t.base+w.val)).isLt (by decide)
  have left := Nat.lt_of_le_of_lt (Nat.sub_le c.len p) mem.code.1
  let v := z.flags (compare32 (z.low 13) 0)
  let u := v.flags (if v.f.test .ne then compare32 (v.low 14) (v.low 13) else ⟨false,false⟩)
  have go : next e 12 u (.branch .lo a.bad) =
      some ((if table b t w = 0 ∨ c.len-p < table b t w then a.bad else 13),u) := by
    have val : z.low 13 = table b t w := by simp [State.low,count,low small]
    have len : z.low 14 = c.len-p := by simp [State.low,diff,low left]
    have vm : v.low 13 = table b t w := val
    have vl : v.low 14 = c.len-p := len
    by_cases zero : table b t w = 0 <;>
      simp [next,u,State.flags,Flags.test,show v.f.z = (table b t w == 0) by
        simp [v,State.flags,compare32,val],zero,compare32,vl,vm]
  refine step (instruction ok 10) (show next e 10 z _ = some (11,v) from rfl) ?_
  refine step (instruction ok 11) (show next e 11 v _ = some (12,u) from rfl) ?_
  refine step (instruction ok 12) go ?_
  exact rest u ⟨st.src,st.size,st.dst,st.tab,st.out,st.empty,st.pc,st.left⟩ saved count

theorem writePC (ok : matchesPlan ws a) (mem : MemoryAt c d t e h b)
    (st : Loop c d t e s p n) (free : n < d.len) (small : p < limit)
    (rest : Result ws c d t (ArmBlock.Edit.replay e [(4*(d.base+n),p)]) 14
      (s.set 2 (X (4*(d.base+n)+4))) (.wrote (d.base+n) (word p)::es) r) :
    Result ws c d t e 13 s es r := by
  obtain ⟨w,u,run,log,m,slot⟩ := rest
  have lowPC : s.low 9 = p := by simp [State.low,st.pc,low small]
  have endD := mem.code.2.2.2.1
  have aligned : s.r 2 % 4 = 0 := by rw [st.dst free]; omega
  have bound : s.r 2+4 ≤ 18446744073709551616 := by rw [st.dst free]; omega
  have part : ArmBlock.Edit.Runs ws e 13 s [(4*(d.base+n),p)] 14
      (s.set 2 (X (4*(d.base+n)+4))) := by
    rw [← st.dst free, ← lowPC]
    exact .storePost (instruction ok 13) st.empty aligned bound .same
  refine ⟨_,_,.block part run,?_,m,mem.slot,mem.endSlot,?_⟩
  · simp [log,event]
  · intro q x hit
    rcases List.mem_cons.mp hit with eq | more
    · cases eq
      have apart := mem.outside
      simp [separate] at apart
      omega
    · exact slot.2.2 q x more

theorem inc {i : Nat} (wide : Bool) (small : i < limit) : clip wide i = i := by
  cases wide
  · exact low small
  · exact full (Nat.lt_trans small (by decide))

def resumePC (a : Plan) (c d : View) (p n : Nat) :=
  if p = c.len then a.done else if n = d.len then a.bad else 6

theorem advance (ok : matchesPlan ws a) (mem : MemoryAt c d t e h b)
    (st : Loop c d t e s p n) (live : p < c.len) (free : n < d.len)
    (count : n ≤ p) (saved : s.r 10 = p) {k} (width : s.r 13 = k)
    (pos : 0 < k) (fits : p+k ≤ c.len)
    (rest : ∀ u, Loop c d t (ArmBlock.Edit.replay e [(4*(d.base+n),p)]) u (p+k) (n+1) →
      u.r 10 = p → Result ws c d t (ArmBlock.Edit.replay e [(4*(d.base+n),p)])
        (resumePC a c d (p+k) (n+1)) u (.wrote (d.base+n) (word p)::es) r) :
    Result ws c d t e 13 s es r := by
  let e' := ArmBlock.Edit.replay e [(4*(d.base+n),p)]
  let z := s.set 2 (X (4*(d.base+n)+4))
  let y := z.set 9 (p+k)
  let left := min c.len d.len - (n+1)
  let u := y.set 11 left
  let v := u.flags (compare32 (p+k) c.len)
  have size := mem.code.1
  have bound := Nat.lt_of_le_of_lt fits size
  have lsmall : min c.len d.len - n < limit :=
    Nat.lt_of_le_of_lt (Nat.le_trans (Nat.sub_le _ _) (Nat.min_le_left _ _)) size
  have leftSmall : left < limit := Nat.lt_of_le_of_lt (Nat.sub_le _ _) (Nat.lt_of_le_of_lt (Nat.min_le_left _ _) size)
  have nextAddr : n+1 < d.len → v.r 2 = 4*(d.base+(n+1)) := by
    intro more
    have endD := mem.code.2.2.2.1
    change X (4*(d.base+n)+4) = _
    rw [full (by omega)]
    omega
  have post : Loop c d t e' v (p+k) (n+1) :=
    ⟨st.src,st.size,nextAddr,st.tab,st.out,st.empty,rfl,rfl⟩
  have sum : next e' 14 z (.act (.add a.wide 9 9 (.lsl 13 0))) = some (15,y) := by
    have xp : z.r 9 = p := st.pc
    have xk : z.r 13 = k := width
    simp [next,exec,Operand.get,xp,xk,inc _ bound,y]
  have dec : next e' 15 y (.act (.sub false 11 11 (.imm 1))) = some (16,u) := by
    have yl : y.r 11 = min c.len d.len - n := st.left
    have lpos : 1 ≤ W (y.r 11) := by rw [yl,low lsmall]; omega
    have diff : W (y.r 11+18446744073709551616-X 1) = left := by
      rw [sub _ _ lpos,yl,low lsmall,Nat.sub_sub]
    simp only [next,exec,Operand.get,clip,Bool.false_eq_true,ite_false,diff,Option.map_some,u]
  have cmp (i : Nat) : next e' i u (.act (.cmp 9 (.lsl 1 0))) = some (i+1,v) := by
    have xp : u.r 9 = p+k := rfl
    have xc : W (u.r 1) = c.len := st.size
    simp [next,exec,State.low,xp,low bound,Operand.get,xc,v]
  have branch : next e' 17 v (.branch .hs 20) =
      some ((if p+k = c.len then 20 else 18),v) := by
    simp [next,v,State.flags,Flags.test,compare32,show p+k ≥ c.len ↔ p+k = c.len by omega]
  refine writePC ok mem st free (Nat.lt_trans live size) ?_
  refine step (instruction ok 14) sum ?_
  have stop (short : p+k ≠ c.len) : left = 0 ↔ n+1 = d.len := by unfold left; omega
  rcases a with ⟨early,copy,wide,join⟩
  cases join
  · refine step (instruction ok 15) dec ?_
    refine step (instruction ok 16) (cmp 16) ?_
    refine step (instruction ok 17) branch ?_
    have tail := rest v post saved
    by_cases done : p+k = c.len
    · rw [ite_eq_left done]
      rwa [resumePC,ite_eq_left done] at tail
    rw [ite_eq_right done]
    have vl : v.low 11 = left := low leftSmall
    refine step (instruction ok 18) ?_ tail
    simp [next,vl,stop done,resumePC,done,Plan.bad]
  -- SUBS leaves Z set on the last slot. CCMP then forces C,
  -- forwarding either exit to one final comparison outside the loop.
  · let j := u.flags (compare32 (min c.len d.len - n) 1)
    let x := u.flags (if left = 0 then ⟨false,true⟩ else compare32 (p+k) c.len)
    have flag : next e' 15 y (.act (.subs32 11 11 1)) = some (16,j) := by
      have yl : y.low 11 = min c.len d.len - n := by simp [State.low,show y.r 11 = _ from st.left,low lsmall]
      have diff : subWord (min c.len d.len - n) 1 = left := by
        unfold subWord W left
        unfold limit at lsmall
        omega
      simp only [next,exec,yl,diff,Option.map_some,j,u]
    have condition : j.f.test .ne = decide (left ≠ 0) := by
      have eq : (min c.len d.len - n = 1) ↔ left = 0 := by unfold left; omega
      by_cases zero : left = 0
      · simp [j,State.flags,compare32,Flags.test,eq.mpr zero,zero]
      · simp [j,State.flags,compare32,Flags.test,mt eq.mp zero,zero]
    have check : next e' 16 j (.act (.ccmp 9 1 .ne 2)) = some (17,x) := by
      have pc : j.low 9 = p+k := low bound
      have len : j.low 1 = c.len := st.size
      simp only [next,exec,condition,pc,len,Option.map_some]
      by_cases zero : left = 0 <;> simp [zero,x,j,State.flags]
    have jump : next e' 17 x (.branch .lo 6) =
        some ((if p+k = c.len ∨ n+1 = d.len then 18 else 6),x) := by
      by_cases done : p+k = c.len
      · by_cases zero : left = 0 <;> simp [next,x,State.flags,Flags.test,zero,done,compare32]
      by_cases zero : left = 0
      · simp [next,x,State.flags,Flags.test,zero,(stop done).mp zero]
      · simp [next,x,State.flags,Flags.test,zero,compare32,mt (stop done).mpr zero,done,
          Nat.lt_of_le_of_ne fits done]
    refine step (instruction ok 15) flag ?_
    refine step (instruction ok 16) check ?_
    refine step (instruction ok 17) jump ?_
    by_cases endLoop : p+k = c.len ∨ n+1 = d.len
    · rw [ite_eq_left endLoop]
      refine step (instruction ok 18) rfl ?_
      have finish : next e' 23 x (.act (.cmp 9 (.lsl 1 0))) = some (24,v) := by
        have pc : x.low 9 = p+k := low bound
        have len : W (x.r 1) = c.len := st.size
        simp only [next,exec,pc,Operand.get,Option.map_some]
        simp [len]
        <;> rfl
      refine step (instruction ok 23) finish ?_
      have endTest : next e' 24 v (.branch .hs 20) =
          some ((if p+k = c.len then 20 else 25),v) := by
        simp [next,v,State.flags,Flags.test,compare32,show p+k ≥ c.len ↔ p+k = c.len by omega]
      refine step (instruction ok 24) endTest ?_
      have tail := rest v post saved
      by_cases done : p+k = c.len
      · rw [ite_eq_left done]
        rwa [resumePC,ite_eq_left done] at tail
      rw [ite_eq_right done]
      refine step (instruction ok 25) rfl ?_
      simpa only [resumePC,done,endLoop.resolve_left done,ite_false,ite_true,Plan.bad] using tail
    · rw [ite_eq_right endLoop]
      have again : Loop c d t e' x (p+k) (n+1) :=
        ⟨st.src,st.size,nextAddr,st.tab,st.out,st.empty,rfl,rfl⟩
      simp only [not_or] at endLoop
      simpa only [resumePC,endLoop.1,endLoop.2,ite_false] using rest x again saved

  -- Capacity first. A full scratch buffer needs a separate end test,
  -- while the hot path can branch back on the actual cursor comparison.
  · refine step (instruction ok 15) dec ?_
    have leftW : u.low 11 = left := low leftSmall
    have gate : next e' 16 u (.zero 11 22) = some ((if left = 0 then 22 else 17),u) := by
      simp [next,leftW]
    refine step (instruction ok 16) gate ?_
    have tail := rest v post saved
    by_cases empty : left = 0
    · rw [ite_eq_left empty]
      refine step (instruction ok 22) (cmp 22) ?_
      have test : next e' 23 v (.branch .hs 19) =
          some ((if p+k = c.len then 19 else 24),v) := by
        simp [next,v,State.flags,Flags.test,compare32,show p+k ≥ c.len ↔ p+k = c.len by omega]
      refine step (instruction ok 23) test ?_
      by_cases done : p+k = c.len
      · rw [ite_eq_left done]
        rwa [resumePC,ite_eq_left done] at tail
      · rw [ite_eq_right done]
        rwa [resumePC,ite_eq_right done,ite_eq_left ((stop done).mp empty)] at tail
    rw [ite_eq_right empty]
    refine step (instruction ok 17) (cmp 17) ?_
    refine step (instruction ok 18) ?_ tail
    by_cases done : p+k = c.len
    · simp [next,v,State.flags,Flags.test,compare32,resumePC,done,Plan.done]
    · simp [next,v,State.flags,Flags.test,compare32,resumePC,done,mt (stop done).mpr empty,
        Nat.lt_of_le_of_ne fits done]

end PCs.Machine
