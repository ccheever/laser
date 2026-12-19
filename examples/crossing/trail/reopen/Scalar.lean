-- @ref LLP 0049.017.011#restoring-room-after-a-pop
-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import FeedRelation
import ReadStep
namespace Trail.Feed
open ArmBlock ArmBlock.Path Laser.Portable
set_option maxHeartbeats 4000000
set_option maxRecDepth 8192
variable {a : Views} {e : Env} {s : State} {i n : Nat} {u : Locals}

-- Expose the next fetched instruction before splitting on an
-- unresolved condition. Share the prefix of sibling paths.
macro "follow_op" : tactic => `(tactic| (
  rw [wp]
  simp [step,change,ordinary,ArmBlock.next,exec,Operand.get,State.low,State.set,
    State.flags,clip,Option.join,guard,-below,prior,indexed,Env.load, *]))

-- @ref LLP 0049.017.011#carrying-the-cache-through-every-edge
def batch := (writer.location? "batch").get (by decide +kernel)

def window (a : Views) (i n limit : Nat) :=
  i ≤ limit ∧ limit ≤ a.len ∧ n+(limit-i) ≤ a.cap ∧
    limit = min (a.cap-n+i) a.len

theorem fastPath (span : window a i n limit) :
    i+2 ≤ limit ↔ i+2 ≤ a.len ∧ n+2 ≤ a.cap := by
  unfold window at span
  omega

-- Preserve the exact end even on the cold path. The consumer
-- constrains the value at the next header, not its derivation.
def resume (a : Views) (e : Env) (u : Locals) (i n : Nat) : Post
  | .ret _,_,_ => False
  | .cut k,t,w =>
    if k = batch then
      visit a e u i n (.cut header) t w ∧ window a (i+1) (after n w) (t.r 11)
    else k = publishPC ∧ visit a e u i n (.cut k) t w

-- Convert the conditional select to arithmetic once. It is the
-- low word of the length register that belongs to the contract.
theorem clamp32 {raw y : Nat} (len : W raw = y) (x : Nat) :
    W (if (compare32 (W x) y).test .lo then W x else raw) = min (W x) y := by
  simp [Flags.test,compare32]
  split <;> simp [len] <;> omega

theorem exactWindow {j m endAt : Nat} (le : j ≤ a.len) (fits : m ≤ a.cap)
    (h : endAt = min (a.cap-m+j) a.len) : window a j m endAt := by
  unfold window
  omega

-- The change is the input advance less the change in occupancy.
-- This equation also covers a shrinking prefix. The update must
-- fit before clipping. No trust in a particular encoding of delta.
theorem bump {j m old d : Nat} (span : window a i n old)
    (le : j ≤ a.len) (fits : m ≤ a.cap) (valid : n ≤ a.cap)
    (delta : i+m+d = j+n) (small : old+d < 4294967296) :
    window a j m (min (W (old+d)) a.len) := by
  apply exactWindow le fits
  rw [show W (old+d) = old+d from Nat.mod_eq_of_lt small]
  unfold window at span
  omega

theorem rebuilt {j m r} (cap : W r = a.cap) (le : j ≤ a.len) (fits : m ≤ a.cap)
    (room : a.cap + j < 4294967296) :
    window a j m (min (W (W (difference r (X m))+j)) a.len) := by
  apply exactWindow le fits
  have base : W (difference r (X m)) = a.cap-m := by
    unfold difference W X at *; omega
  rw [base,show W (a.cap-m+j) = a.cap-m+j from Nat.mod_eq_of_lt (by omega)]

macro "carry_end " span:ident " using " cap:ident " and " len:ident : tactic => `(tactic| (
  have upper := ($span).2.1
  try rw [clamp32 $len]
  try rw [rearrange]
  first
  | apply rebuilt $cap <;> omega
  | apply bump $span <;> omega
  | apply exactWindow <;> (have was := $span; unfold window at was; omega)))

theorem iteration (bound : Areas a) (ok : regs a e s i n) (le : i ≤ a.len)
    (mem : accessible a e.read n) (here : ready a u i n) (span : window a i n (s.r 11)) :
    Loop.Segment writer.words [batch,header,publishPC] e header s
      (resume a e u i n) := by
  obtain ⟨⟨empty,out,src,len,ptr,cap⟩,idx,count,tip⟩ := ok
  obtain ⟨⟨limit,_,edges⟩,small,valid,cells⟩ := mem
  have cnt : W n = n := Nat.mod_eq_of_lt (by omega)
  have pos : W i = i := Nat.mod_eq_of_lt (by omega)
  have width : W a.cap = a.cap := Nat.mod_eq_of_lt (by omega)
  have hs (x y) : (compare32 x y).test .hs = decide (x ≥ y) := rfl
  -- The same scalar proof can follow an arbitrary checked prefix.
  have head := Eq.refl header
  conv at head => rhs; cbv
  have first := Eq.refl batch
  conv at first => rhs; cbv
  have last := Eq.refl publishPC
  conv at last => rhs; cbv
  have mix : n ||| (i <<< 32) = pack i n := by
    rw [Nat.or_comm,Nat.shiftLeft_eq]; exact combine i n (by omega)
  have fit : X (pack i n) = pack i n := Nat.mod_eq_of_lt (by unfold pack; omega)
  refine ⟨20,?_⟩
  conv in decodeAll _ => cbv
  conv in batch => cbv
  conv in (occs := *) header => cbv
  conv in publishPC => cbv
  by_cases more : i < a.len
  case neg =>
    have ge : i ≥ a.len := by omega
    have halt := exhausted (m:=e.read) here (by omega) limit small valid
    run_path
    simp [resume,visit,first,head,last,out,halt]
  have lt : ¬ i ≥ a.len := by omega
  obtain ⟨x,edge⟩ := edges i more
  obtain ⟨aligned,extent⟩ := bound.src (by omega)
  have atEdge : X (a.src+i*4) = a.src+4*i := by
    rw [Nat.mul_comm i]; exact Nat.mod_eq_of_lt (by omega)
  have align : (a.src+4*i)%4 = 0 := by omega
  have safe : a.src+4*i < 18446744073709551616 := by omega
  have inc : W (i+1) = i+1 := Nat.mod_eq_of_lt (by omega)
  have room (free : n < a.cap) : X (a.ptr+4*n) = a.ptr+4*n ∧
      (a.ptr+4*n)%4 = 0 ∧ a.ptr+4*n+4 ≤ 18446744073709551616 ∧
      W (n+1) = n+1 ∧ a.ptr+4*n+4 = a.ptr+4*(n+1) := by
    obtain ⟨al,sz⟩ := bound.buf (by omega)
    unfold X W
    omega
  iterate 3 follow_op
  by_cases zero : n = 0
  · have miss : misses e.read a n x := .inl zero
    follow_op
    by_cases eq : n = a.cap
    · have stop := full here more limit eq small edge miss
      have z : a.cap = 0 := by omega
      clear eq
      subst zero
      have packed : X (i <<< 32) = pack i 0 := by simpa using (congrArg X mix).trans fit
      run_path
      simp [resume,visit,first,head,last,out,stop]
    · have free : n < a.cap := by omega
      obtain ⟨tipAt,al,sz,inc',plus⟩ := room free
      have pushOne := push here more limit free small edge miss
      have nz : 0 ≠ a.cap := by omega
      subst zero
      simp at al sz tipAt pushOne
      change proceeds a e.read u [(a.ptr,W x)] (i+1) 1 at pushOne
      run_path
      simp [resume,visit,regs,args,after,Edit.replay, *] <;> carry_end span using cap and len
  have positive : 0 < n := by omega
  obtain ⟨y,top⟩ := cells (n-1) (by omega)
  obtain ⟨al,sz⟩ := bound.buf (by omega)
  have back : X (difference (X (a.ptr+4*n)) 4) = a.ptr+4*(n-1) := by
    unfold difference X; omega
  have topAlign : (a.ptr+4*(n-1))%4 = 0 := by omega
  have topSafe : a.ptr+4*(n-1) < 18446744073709551616 := by omega
  follow_op
  rw [readStep (p:=a.ptr+4*(n-1)) (x:=y) (e:=e) 8 9 (.minus 4)
    (by decide) (by rfl) (by decide) (by rfl) (by rw [prior]; simp [tip,back])
    topAlign topSafe top]
  simp only [Nat.reduceSub,Nat.reduceAdd]
  follow_op
  by_cases same : W y = W x
  · have popOne := pop here more positive limit valid edge top same
    have k4 : X 4 = 4 := rfl
    have k1 : X 1 = 1 := rfl
    have dec : W (difference n 1) = n-1 := by unfold difference W; omega
    have baseBefore : X (a.ptr+4*(n-1)) = a.ptr+4*(n-1) := Nat.mod_eq_of_lt topSafe
    simp [wp,step,change,ordinary,ArmBlock.next,exec,↓decrease,Operand.get,
      State.set,State.flags,State.low,clip,Option.join, *]
    simp [resume,visit,regs,args,after,Edit.replay, *] <;> carry_end span using cap and len
  have miss : misses e.read a n x := .inr ⟨positive,y,top,same⟩
  iterate 2 follow_op
  by_cases eq : n = a.cap
  · have stop := full here more limit eq small edge miss
    have eql : (compare32 n a.cap).test .eq = true := by simp [eq]
    clear eq
    run_path
    simp [resume,visit,first,head,last,out,stop]
  have free : n < a.cap := by omega
  obtain ⟨tipAt,al',sz',inc',plus⟩ := room free
  have pushOne := push here more limit free small edge miss
  change proceeds a e.read u [(a.ptr+4*n,W x)] (i+1) (n+1) at pushOne
  run_path
  simp [resume,visit,regs,args,after,Edit.replay, *]
  constructor
  · omega
  · carry_end span using cap and len

#print axioms clamp32
#print axioms bump
#print axioms rebuilt
#print axioms iteration
