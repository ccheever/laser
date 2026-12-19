-- @ref LLP 0049.017.011#provider-substitution
import ElmTwice
import FirTwice
import Count
namespace Switch
open Elm.Laser.Portable
set_option maxRecDepth 8192
set_option maxHeartbeats 5000000

-- Both exports already check their own caller, leaves and disjointness.
-- Also check the pairs that no single export could see.
def separate (a i n b j m : Nat) : Bool :=
  (a+n ≤ b || b+m ≤ a) && (i+n ≤ j || j+m ≤ i)

def sameLink : Bool :=
  let w := Fir.Laser.Portable.mainEntry
  let r := Fir.Laser.Portable.peer0
  let c := Fir.Laser.Portable.caller
  imageBlake3 == Fir.Laser.Portable.imageBlake3 && imageBlake3.length == 64 &&
  peer0.symbol == r.symbol && peer0.words == r.words && peer0.origin == r.origin &&
  peer0.offset == r.offset && peer0.gpr == r.gpr && peer0.simd == r.simd &&
  peer0.nzcv == r.nzcv &&
  mainEntry.symbol != w.symbol && mainEntry.words != w.words &&
  mainEntry.gpr == w.gpr && mainEntry.simd == w.simd && mainEntry.nzcv == w.nzcv &&
  caller.symbol != c.symbol && caller.words.length == 9 && c.words.length == 9 &&
  caller.words.take 2 == c.words.take 2 &&
  (caller.words.drop 3).take 5 == (c.words.drop 3).take 5 &&
  separate caller.origin caller.offset caller.bytes c.origin c.offset c.bytes &&
  separate caller.origin caller.offset caller.bytes w.origin w.offset w.bytes &&
  separate mainEntry.origin mainEntry.offset mainEntry.bytes c.origin c.offset c.bytes &&
  separate mainEntry.origin mainEntry.offset mainEntry.bytes w.origin w.offset w.bytes

theorem linked : sameLink = true ∧ caller.checked linkedEntries = true ∧
    Fir.Laser.Portable.caller.checked Fir.Laser.Portable.linkedEntries = true :=
  ⟨by decide +kernel, callerWords, Fir.Laser.Portable.callerWords⟩

-- Require the original BL at the replacement caller's actual location,
-- with its actual words. The original writer and shared reader exist.
def wrongTarget : Caller :=
  let c := Fir.Laser.Portable.caller
  ⟨c.symbol,c.origin,c.offset,c.alignment,c.words,caller.ops⟩

theorem wrongCall : wrongTarget.checked linkedEntries = false := by decide +kernel

-- The transfer is independent of the example's lengths, addresses,
-- contents, edit history and price. Only the type of the view changes.
theorem transfer {src len ptr cap m out n}
    (loan : Elm.Trail.Feed.Charge.Reusable ⟨src,len,ptr,cap⟩ m out n) :
    Fir.Trail.Feed.Charge.Reusable ⟨src,len,ptr,cap⟩ m out n := by
  refine ⟨loan.1,loan.2.1,?_⟩
  rintro ⟨s,l,p,c⟩ fresh k
  exact loan.2.2 ⟨s,l,p,c⟩ fresh k

open Elm.Trail.Feed.Charge (bank startRegs billed)
open Fir.Trail.Feed.Charge (secondRegs another)
-- Do not replace the returned memory with a freshly initialized example.
theorem switched :
    ∃ t u, Elm.ArmBlock.Link.Run caller linkedEntries 16384 bank
        ⟨startRegs,Elm.Trail.env.read,16384+16,none⟩ t ∧
      t.mem 12288 = some (Fir.ArmBlock.W (secondRegs.r 4)) ∧ t.mem 12296 = some 27 ∧
      Fir.ArmBlock.Link.Run Fir.Laser.Portable.caller Fir.Laser.Portable.linkedEntries
        16384 bank ⟨secondRegs,(another t.mem).read,16384+16,none⟩ u ∧
      u.mem 12288 = some 1 ∧ u.mem 12292 = some 2 ∧ u.mem 12296 = some 9 ∧
      u.mem 8192 = some 8 ∧ u.mem 8196 = some 9 ∧ u.mem 8200 = some 7 := by
  obtain ⟨t,first,_,ready,area,live,_,bill,h0,h1,h2⟩ := billed
  obtain ⟨u,second,last⟩ := Fir.Trail.Feed.Charge.revisit t.mem h0 h1 h2 (transfer ready) area
  exact ⟨t,u,first,live,bill,second,last⟩

-- One wrong but well-typed register. The frozen query accepts it.
-- Exhibit the actual wrong execution, without running native code.
section
open Fir.ArmBlock Fir.Trail
def wrongLog := [(8192,8),(8196,9),(8200,10)]

theorem wrongID :
    countWords = writer.words.set 21 704906216 ∧ countWords ≠ writer.words ∧
    Fir.Laser.Portable.run env.read 160
      (Fir.Laser.Portable.initial args.r writer.source.params 0) writer.source.body =
      Fir.Laser.Portable.prependWrites log (.value answer) ∧
    pack 3 3 ≠ answer ∧
    ∃ pc t, Edit.Runs countWords env 0 args wrongLog pc t ∧
      Wide.End countWords (Edit.replay env wrongLog) pc t (pack 3 3) := by
  refine ⟨by decide +kernel,by decide +kernel,sampleSource,by decide +kernel,?_⟩
  have check : Wide.checkWith (fun _ => true) countWords (pack 3 3) wrongLog env 0 args [] =
      true := by decide +kernel
  simpa using Wide.executedWith check
end

#print axioms wrongCall
#print axioms wrongID
#print axioms linked
#print axioms transfer
#print axioms switched
end Switch
