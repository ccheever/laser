-- @ref LLP 0049.017.010.001#revision-for-storage-identity
import Retry
import Stage
open Laser.Edit Laser.Edit.K.Product Quoted
namespace PCs
set_option maxRecDepth 8192
set_option maxHeartbeats 1200000

variable {b : Bytes} {c d : View} {v : Views} {h : Heap} {es : List Event}
  {r : Row} {p n : Nat} {w : Fin 256} {l : Nat → Nat}

def ascii (s : String) := s.toList.map Char.toNat

-- Pin metadata independently. The fields are logical unsigned values.
-- No assertion about physical ABI packing follows from these equations.
theorem schema :
    [name0,name1,name2,name3] = ["decode.decode_pcs","observe.last_pc",
      "decode.advancing_last","observe.retry"].map ascii ∧
    [modes0,modes1,modes2,modes3] = [[.bytes,.words],[.bytes,.words],
      [.bytes,.words],[.bytes,.bytes,.bytes,.words]] ∧
    shape0 = ⟨.standard,ascii "decode",ascii "Boundary",16,4,[⟨ascii "pc",32,0,4,4⟩,⟨ascii "count",32,4,4,4⟩,
      ⟨ascii "written",32,8,4,4⟩,⟨ascii "status",8,12,1,1⟩,⟨ascii "wire",8,13,1,1⟩]⟩ ∧
    [shape1,shape2,shape3] = List.replicate 3 ⟨.scalar,[],[],8,8,[⟨[],64,0,8,8⟩]⟩ ∧
    [site1_0,site3_0,site3_1,site3_2] = [⟨name0,0,2,[0,1]⟩,⟨name0,0,4,[0,3]⟩,
      ⟨name0,1,6,[1,3]⟩,⟨name0,2,10,[2,3]⟩] := by
  exact ⟨rfl,rfl,rfl,rfl,rfl⟩

theorem stageSchema :
    [Stage.name0,Stage.name1] = ["plate.stage","show.first"].map ascii ∧
    [Stage.modes0,Stage.modes1] = [[.bytes,.words],[.bytes,.words]] ∧
    Stage.shape0 = ⟨.standard,ascii "plate",ascii "Stage",16,4,
      [⟨ascii "offset",32,0,4,4⟩,⟨ascii "count",32,4,4,4⟩,⟨ascii "written",32,8,4,4⟩,
       ⟨ascii "status",8,12,1,1⟩,⟨ascii "marker",8,13,1,1⟩]⟩ ∧
    Stage.shape1 = shape1 ∧ Stage.site1_0 = ⟨Stage.name0,0,2,[0,1]⟩ := by
  exact ⟨rfl,rfl,rfl,rfl,rfl⟩

theorem sizes (path : Scan b c d p n h es r) (safe : legal c d) (cap : n ≤ d.len) :
    r.pc < limit ∧ r.count < limit ∧ r.written < limit ∧
      r.status < 256 ∧ r.wire < 256 := by
  have bound := Nat.lt_of_le_of_lt (frame path cap).2.1 safe.2.1
  have endPC := safe.1
  induction path with
  | done => exact ⟨endPC,bound,bound,by simp,by simp⟩
  | @failed p n h es w e live atPC why bad =>
    refine ⟨Nat.lt_trans live endPC,?_,bound,?_,w.isLt⟩
    · simp [Row.count, bad, limit]
    · subst e
      dsimp only
      unfold error
      repeat' first | omega | split
  | emit _ _ good _ ih => exact ih (room good cap).2.2 bound

-- No output word overlaps any byte of a live source. Instantiate for
-- each input, including other views borrowed across the retry.
theorem preserve {a : View} (path : Scan b c d 0 0 h [] r)
    (apart : separate a d) (i : Nat) (inside : i < a.len) :
    r.heap ((a.base+i)/4) = h ((a.base+i)/4) := by
  obtain ⟨_,bound,keep⟩ := frame path (Nat.zero_le _)
  apply keep
  unfold separate at apart
  omega

def stage (b : Bytes) (c d : View) (h : Heap) : Heap :=
  write (write h d.base (word (b c.base).val)) (d.base+1) (word (b (c.base+1)).val)

theorem staged (b : Bytes) (v : Views) (h : Heap) (src : 2 ≤ (v 0).len)
    (dst : 2 ≤ (v 1).len) :
    Stage.closed0 b v h = some ⟨[0,1,2,(b ((v 0).base+1)).val,0],
      stage b (v 0) (v 1) h,[.wrote ((v 1).base+1) (word (b ((v 0).base+1)).val),
      .wrote (v 1).base (word (b (v 0).base).val)]⟩ := by
    simp [Stage.closed0, Stage.open0, K.Product.run, K.Product.seq, branch, K.disj,
      K.lt, K.cmp, K.len, K.start, K.lit, Nat.not_lt_of_ge src,
      Nat.not_lt_of_ge dst, wordOp, byte, K.set, K.State.set, K.get, store,
      access, K.store, follow, finish, values, stage, show 0 < (v 0).len by omega,
      show 0 < (v 1).len by omega, show 1 < (v 0).len by omega, show 1 < (v 1).len by omega]

theorem inhabitedLoans : ∃ v, borrows [.bytes,.words] 1 v := by
  refine ⟨fun _ => ⟨0,0⟩,rfl,by decide,by decide,?_⟩
  intro i bound ne
  change i < 2 at bound
  have : i = 0 := by omega
  subst i
  exact ⟨rfl,by simp [legal, limit, separate]⟩

example (f : Service) : ¬ admits modes0 0 shape0 f := by
  rintro ⟨⟨_,wrong,_⟩,_⟩
  contradiction

theorem decoderAdmits : admits modes0 1 shape0 closed0 := by
  refine ⟨inhabitedLoans,?_⟩
  intro b v h loans
  have ok := (loans.2.2.2 0 (by decide) (by decide)).2
  obtain ⟨r,path⟩ := total b (v 0) (v 1) 0 0 h [] (Nat.zero_le _) (Nat.zero_le _)
  refine ⟨_,provider b v h r ok path,?_,?_⟩
  · obtain ⟨a,n,m,s,t⟩ := sizes path ok (Nat.zero_le _)
    exact ⟨a,n,m,s,t,True.intro⟩
  · obtain ⟨_,bound,keep⟩ := frame path (Nat.zero_le _)
    intro i outside
    exact keep i (by omega)

theorem stageAdmits : admits Stage.modes0 1 Stage.shape0 Stage.closed0 := by
  refine ⟨inhabitedLoans,?_⟩
  intro b v h _
  by_cases ready : 2 ≤ (v 0).len ∧ 2 ≤ (v 1).len
  · refine ⟨_,staged b v h ready.1 ready.2,?_,?_⟩
    · exact ⟨by decide,by decide,by decide,(b _).isLt,by decide,True.intro⟩
    · intro i outside
      simp [stage, write, show i ≠ (v 1).base+1 by omega, show i ≠ (v 1).base by omega]
  · have stopped : Stage.closed0 b v h = some ⟨[0,0,0,1,0],h,[]⟩ := by
      have short : (v 0).len < 2 ∨ (v 1).len < 2 := by omega
      rcases short with a | a <;>
        simp [Stage.closed0, Stage.open0, K.Product.run, K.Product.seq, branch, K.disj,
          K.lt, K.cmp, K.len, K.start, K.lit, a, follow, finish, values]
    exact ⟨_,stopped,⟨by decide,by decide,by decide,by decide,by decide,True.intro⟩,fun _ _ => rfl⟩

theorem reuse (b : Bytes) (v : Views) (h : Heap) (live : legal (v 0) (v 1))
    (src : 2 ≤ (v 0).len) (dst : 2 ≤ (v 1).len) :
    Stage.closed1 b v h = some (watch (v 1)
      (if (b ((v 0).base+1)).val = 0 then 1 else 0) (stage b (v 0) (v 1) h)) ∧
    ∀ i, i < (v 0).len → (stage b (v 0) (v 1) h) (((v 0).base+i)/4) = h (((v 0).base+i)/4) := by
  constructor
  · exact observer (v := v) (staged b (args v 0 1) h src dst) (by intro; omega)
  · intro i hi
    have sep := live.2.2.2.2
    unfold separate at sep
    simp [stage, write, show ((v 0).base+i)/4 ≠ (v 1).base+1 by omega,
      show ((v 0).base+i)/4 ≠ (v 1).base by omega]

example : ¬ fits shape0.fields [0,1,2,256,0] := by simp [shape0, fits]

#print axioms decoderAdmits
#print axioms stageAdmits
#print axioms sizes
#print axioms preserve
#print axioms reuse
end PCs
