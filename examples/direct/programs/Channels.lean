-- @ref LLP 0048.005#revision — supplied after RegionCredits and
-- stereo/Halves.lean by check_channels.py. Focus on the six words
-- between the load and the store. No assertion about the whole loop.
namespace Channels

open Laser.RegionCredits
abbrev File := Nat → Nat → Int
def signed16 (x : Int) := (x + 32768) % 65536 - 32768
def half (k : Half) (x y : Int) := signed16 (match k with
  | .add => (x+y)/2
  | .sub => (x-y)/2
  | .rounded => (x+y+1)/2)

def write (f : File) (d : Nat) (v : Nat → Int) : File :=
  fun r => if r == d then v else f r

-- Interpret only full-width signed halves and unary 16-bit routing.
-- The checked sequence below excludes all other instructions.
def step (f : File) : Option VectorOp → File
  | some (.route d a none 16 true _ ids) => write f d (fun i => f a (ids.getD i 0))
  | some (.halve d a b 16 true false op) => write f d (fun i => half op (f a i) (f b i))
  | _ => fun _ _ => 0

def swap : List Nat := [1,0,3,2,5,4,7,6]
def schedule (action : Half) : List (Option VectorOp) :=
  [some (.route 2 0 none 16 true 0x6e600800 swap),
   some (.route 3 1 none 16 true 0x6e600800 swap),
   some (.halve 2 0 2 16 true false action),
   some (.halve 3 1 3 16 true false action),
   some (.halve 2 0 2 16 true false .add),
   some (.halve 3 1 3 16 true false .add)]

def desired (subtract : Bool) (x y : Int) :=
  if subtract then (3*x-y)/4 else (3*x+y)/4
def action (subtract : Bool) : Half := if subtract then .sub else .add

theorem represent (x : Int) (lo : -32768 ≤ x) (hi : x ≤ 32767) : signed16 x = x := by
  unfold signed16
  rw [Int.emod_eq_of_lt (by omega) (by omega)]
  omega

theorem lane (b : Bool) (x y : Int) (hx : Stereo.sample x) (hy : Stereo.sample y) :
    half .add x (half (action b) x y) = desired b x y := by
  have h := Stereo.both x y hx hy
  unfold Stereo.sample at *
  cases b
  · change signed16 ((x + signed16 ((x+y)/2))/2) = (3*x+y)/4
    rw [represent ((x+y)/2) (by omega) (by omega), represent _ (by omega) (by omega)]
    exact h.1
  · change signed16 ((x + signed16 ((x-y)/2))/2) = (3*x-y)/4
    rw [represent ((x-y)/2) (by omega) (by omega), represent _ (by omega) (by omega)]
    exact h.2

-- The only data premise is the signed sample domain of v0 and v1.
-- The initial values of both destination registers are immaterial.
theorem channels {ws : Words} {b : Bool}
    (checked : ws.map decodeVector = schedule (action b)) (f : File)
    (inputs : ∀ r i, r < 2 → i < 8 → Stereo.sample (f r i)) :
    ∀ r i, r < 2 → i < 8 →
      ((ws.map decodeVector).foldl step f) (r+2) i =
        desired b (f r i) (f r (i ^^^ 1)) := by
  rw [checked]
  intro r i hr hi
  have mate : swap.getD i 0 = i ^^^ 1 ∧ i ^^^ 1 < 8 :=
    (show ∀ j : Fin 8, swap.getD j.val 0 = j.val ^^^ 1 ∧ j.val ^^^ 1 < 8 by
      decide +kernel) ⟨i,hi⟩
  have h := lane b (f r i) (f r (swap.getD i 0)) (inputs r i hr hi)
    (inputs r _ hr (by rw [mate.1]; exact mate.2))
  rw [← mate.1]
  have : r = 0 ∨ r = 1 := by omega
  rcases this with h0|h1
  · subst r; exact h
  · subst r; exact h

#print axioms channels
-- Enter a nonempty eight-frame group in the primary listing.
-- Check the W zero extension, skip on a zero count, CBNZ X4, and
-- the post-indexed load and store. No labels enter this calculation.
def select (ws : Words) (mode : Bool) : Option Words := do
  guard (ws[4]? == some 0x53007c84 && ws[5]? == some 0xb40002e3)
  let br ← ws[6]?
  guard (br &&& 0xff00001f == 0xb5000004)
  let disp := bits br 5 19
  guard (disp < 262144)
  let i := if mode then 6+disp else 7
  guard (ws[i]? == some 0xacc10400 && ws[i+7]? == some 0xac810c22)
  return (ws.drop (i+1)).take 6

def deployed (ws : Words) (mode : Bool) :=
  ((select ws mode).getD []).map decodeVector

-- Mathematical u32 operations corresponding to the K mix helper.
-- For a 16-bit code, XOR 32768 flips exactly its high bit.
def readSample (n : Int) :=
  (if n < 32768 then n+32768 else n-32768) - 32768

def portable (minus : Bool) (a b : Int) :=
  let x := readSample a % 4294967296
  let y := readSample b % 4294967296
  let p := x * 3 % 4294967296
  let total := (if minus then p-y else p+y) % 4294967296
  total / 4 % 65536

theorem logical (x : Int) :
    x % 4294967296 / 4 % 65536 = x / 4 % 65536 := by
  have h : x % 4294967296 / 4 = x / 4 - (x / 4294967296 * 16384) * 65536 := by omega
  rw [h, Int.sub_mul_emod_self_right]

theorem equalsK (b : Bool) (x y : Int) :
    portable b x y = desired b (readSample x) (readSample y) % 65536 := by
  have triple : (readSample x % 4294967296) * 3 % 4294967296 =
      (3 * readSample x) % 4294967296 := by
    rw [Int.mul_comm (readSample x % 4294967296), Int.mul_emod 3 (readSample x)]
    rfl
  unfold portable
  simp only [triple]
  cases b
  · change ((3 * readSample x % 4294967296 + readSample y % 4294967296) % 4294967296) /
       4 % 65536 = (3 * readSample x + readSample y) / 4 % 65536
    rw [← Int.add_emod, logical]
  · change ((3 * readSample x % 4294967296 - readSample y % 4294967296) % 4294967296) /
       4 % 65536 = (3 * readSample x - readSample y) / 4 % 65536
    rw [← Int.sub_emod, logical]

-- Each channel of each packed input is a 16-bit code. Its partner is
-- the other halfword of that frame. This is the lane result before STP.
theorem matchesK {ws : Words} {b : Bool}
    (checked : deployed ws b = schedule (action b)) (codes : File)
    (valid : ∀ r i, r < 2 → i < 8 → 0 ≤ codes r i ∧ codes r i < 65536)
    (r i : Nat) (reg : r < 2) (laneIndex : i < 8) :
    let f : File := fun x k => readSample (codes x k)
    (deployed ws b).foldl step f (r+2) i % 65536 =
      portable b (codes r i) (codes r (i ^^^ 1)) := by
  let f : File := fun x k => readSample (codes x k)
  have samples : ∀ x k, x < 2 → k < 8 → Stereo.sample (f x k) := by
    intro x k hx hk
    have bounds := valid x k hx hk
    unfold f readSample Stereo.sample
    split <;> omega
  have same := channels (ws:=(select ws b).getD []) (b:=b) checked f samples r i reg laneIndex
  exact (congrArg (fun z : Int => z % 65536) same).trans (equalsK _ _ _).symm

#print axioms matchesK
end Channels
