-- @ref LLP 0049.017.010.003#a-ranked-rule-at-loop-headers
import Facts
namespace Trail.Feed
open Laser.Portable
set_option maxHeartbeats 1400000
set_option maxRecDepth 8192

theorem combine (i n : Nat) (small : n < 4294967296) :
    i*4294967296 ||| n = pack i n := by
  have lo := Nat.or_mod_two_pow (a:=i*4294967296) (b:=n) (n:=32)
  have hi := Nat.or_div_two_pow (a:=i*4294967296) (b:=n) (n:=32)
  simp [Nat.mod_eq_of_lt small,Nat.div_eq_of_lt small] at lo hi
  unfold pack
  omega

section Contract
structure Views where
  src : Nat
  len : Nat
  ptr : Nat
  cap : Nat

end Contract

def cursor := writer.source.atLoop (.guard "i")

def ready (a : Views) (s : Locals) (i n : Nat) :=
  s 0 = some (.view a.src a.len) ∧ s 1 = some (.edit a.ptr a.cap) ∧
  s 3 = some (.scalar n) ∧ s 4 = some (.scalar i)

variable {a : Views} {s : Locals} {i n x y : Nat} {m : Memory}

def proceeds (a : Views) (m : Memory) (s : Locals) (w : Writes) (i n : Nat) :=
  ∃ k t, k ≤ 12 ∧ walk m k s cursor = some (w,t,resume cursor) ∧ ready a t i n

def stops (m : Memory) (s : Locals) (i n : Nat) :=
  ∃ k, k ≤ 12 ∧ run m k s cursor = .value (pack i n)

theorem enter (r : Nat → Nat)
    (src : r 0 = a.src) (len : word (r 1) = a.len) (ptr : r 2 = a.ptr)
    (cap : word (r 3) = a.cap) (used : word (r 4) = n)
    (small : a.cap ≤ 1048576) (valid : n ≤ a.cap) :
    ∃ t, walk m 3 (initial r writer.source.params 0) writer.source.body =
      some ([],t,cursor) ∧ ready a t 0 n := by
  change ∃ t, walk m 3 (initial r primary.params 0) primary.body = some ([],t,cursor) ∧ _
  unfold cursor
  conv in writer.source.atLoop _ => cbv
  simp [primary,walk,tick,initial,put,Test.eval,Expr.eval,Cmp.apply,checked,
    src,len,ptr,cap,used,Nat.not_lt.mpr small,Nat.not_lt.mpr valid]
  exact ⟨rfl,rfl,rfl,rfl⟩

theorem invalid (r : Nat → Nat) (cap : word (r 3) = a.cap) (used : word (r 4) = n)
    (bad : a.cap > 1048576 ∨ n > a.cap) :
    run m 2 (initial r writer.source.params 0) writer.source.body =
      .value 18446744073709551615 := by
  change run m 2 (initial r primary.params 0) primary.body = _
  by_cases big : a.cap > 1048576
  · simp [primary,run,tick,initial,put,Test.eval,Expr.eval,Cmp.apply,checked64,checked,cap,big]
  have high : a.cap < n := by omega
  simp [primary,run,tick,initial,put,Test.eval,Expr.eval,Cmp.apply,checked64,checked,
    cap,used,big,high]

theorem exhausted (ok : ready a s i n) (endOfInput : i = a.len)
    (len : a.len ≤ 1048576) (small : a.cap ≤ 1048576) (valid : n ≤ a.cap) :
    stops m s i n := by
  obtain ⟨src,ptr,count,idx⟩ := ok
  have size : n < 4294967296 := by omega
  have fit : longWord (i*4294967296) = i*4294967296 := Nat.mod_eq_of_lt (by omega)
  refine ⟨2,by decide,?_⟩
  unfold cursor
  conv in writer.source.atLoop _ => cbv
  simp [run,tick,Test.eval,Expr.eval,Cmp.apply,Math.apply,checked64,src,idx,count,
    Nat.not_lt.mpr (show a.len ≤ i by omega),fit,combine i n size]

theorem pop (ok : ready a s i n) (more : i < a.len) (pos : 0 < n)
    (len : a.len ≤ 1048576) (valid : n ≤ a.cap)
    (edge : m (a.src+4*i) = some x) (top : m (a.ptr+4*(n-1)) = some y)
    (same : word y = word x) : proceeds a m s [] (i+1) (n-1) := by
  obtain ⟨src,ptr,count,idx⟩ := ok
  have next : i+1 < 4294967296 := by omega
  have near : n-1 < a.cap := by omega
  have nz : n ≠ 0 := by omega
  refine ⟨11,?_⟩
  unfold cursor
  conv in (occs := *) writer.source.atLoop _ => cbv
  simp (config := {maxSteps := 150000}) [walk,tick,resume,Test.eval,Expr.eval,Cmp.apply,
    Math.apply,checked,load,put,src,ptr,idx,count,more,Nat.le_of_lt more,valid,
    next,near,edge,top,same,show (n != 0) = true from bne_iff_ne.mpr nz,show 1 ≤ n from pos]
  exact ⟨src,ptr,rfl,rfl⟩

-- There is no comparison at all on an empty prefix.
def misses (m : Memory) (a : Views) (n x : Nat) :=
  n = 0 ∨ (0 < n ∧ ∃ y, m (a.ptr+4*(n-1)) = some y ∧ word y ≠ word x)

theorem push (ok : ready a s i n) (more : i < a.len) (len : a.len ≤ 1048576)
    (room : n < a.cap) (small : a.cap ≤ 1048576)
    (edge : m (a.src+4*i) = some x) (miss : misses m a n x) :
    proceeds a m s [(a.ptr+4*n,word x)] (i+1) (n+1) := by
  obtain ⟨src,ptr,count,idx⟩ := ok
  have next : i+1 < 4294967296 := by omega
  have extra : n+1 < 4294967296 := by omega
  have fit : word x < 4294967296 := Nat.mod_lt _ (by decide)
  have ne : n ≠ a.cap := by omega
  rcases miss with empty|⟨pos,y,top,diff⟩
  · subst n
    refine ⟨10,?_⟩
    unfold cursor
    conv in (occs := *) writer.source.atLoop _ => cbv
    simp (config := {maxSteps := 150000}) [walk,tick,resume,Test.eval,Expr.eval,Cmp.apply,
      Math.apply,checked,load,put,src,ptr,idx,count,more,Nat.le_of_lt more,
      next,edge,fit,ne,room]
    exact ⟨src,ptr,rfl,rfl⟩
  · have near : n-1 < a.cap := by omega
    have nz : (n != 0) = true := bne_iff_ne.mpr (by omega)
    refine ⟨12,?_⟩
    unfold cursor
    conv in (occs := *) writer.source.atLoop _ => cbv
    simp (config := {maxSteps := 150000}) [walk,tick,resume,Test.eval,Expr.eval,Cmp.apply,
      Math.apply,checked,load,put,src,ptr,idx,count,more,Nat.le_of_lt more,Nat.le_of_lt room,
      next,near,edge,top,diff,nz,show 1 ≤ n from pos,fit,ne,room,extra]
    exact ⟨src,ptr,rfl,rfl⟩

theorem full (ok : ready a s i n) (more : i < a.len) (len : a.len ≤ 1048576)
    (eq : n = a.cap) (small : a.cap ≤ 1048576)
    (edge : m (a.src+4*i) = some x) (miss : misses m a n x) :
    stops m s i n := by
  obtain ⟨src,ptr,count,idx⟩ := ok
  have fit : longWord (i*4294967296) = i*4294967296 := Nat.mod_eq_of_lt (by omega)
  have size : a.cap < 4294967296 := by omega
  subst n
  rcases miss with empty|⟨pos,y,top,diff⟩
  · refine ⟨9,by decide,?_⟩
    unfold cursor
    conv in writer.source.atLoop _ => cbv
    simp (config := {maxSteps := 150000}) [run,tick,exitLoop,Test.eval,Expr.eval,Cmp.apply,
      Math.apply,checked,checked64,load,put,src,ptr,idx,count,more,Nat.le_of_lt more,
      edge,empty,fit,pack]
  · have near : a.cap-1 < a.cap := by omega
    have nz : (a.cap != 0) = true := bne_iff_ne.mpr (by omega)
    refine ⟨11,by decide,?_⟩
    unfold cursor
    conv in writer.source.atLoop _ => cbv
    simp (config := {maxSteps := 150000}) [run,tick,exitLoop,Test.eval,Expr.eval,Cmp.apply,
      Math.apply,checked,checked64,load,put,src,ptr,idx,count,more,Nat.le_of_lt more,
      near,edge,top,diff,nz,show 1 ≤ a.cap from pos,fit,combine i a.cap size]

#print axioms push
#print axioms full
end Trail.Feed
