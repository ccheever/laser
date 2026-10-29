import SClean.TargetDemandChecks00
import SClean.TargetDemandChecks01
import SClean.TargetDemandChecks02
import SClean.TargetDemandChecks03
import SClean.TargetDemandChecks04
import SClean.TargetDemandChecks05
import SClean.TargetDemandChecks06
import SClean.TargetDemandChecks07
import SClean.TargetDemandChecks08
import SClean.TargetDemandChecks09
import SClean.TargetDemandChecks10
import SClean.TargetDemandChecks11
import SClean.TargetDemandChecks12
import SClean.TargetDemandChecks13
import SClean.TargetDemandChecks14
import SClean.TargetDemandChecks15
import SClean.TargetDemandChecks16
import SClean.TargetDemandChecks17
import SClean.TargetDemandChecks18
import SClean.TargetDemandChecks19
import SClean.TargetDemandChecks20
import SClean.TargetDemandChecks21
import SClean.TargetDemandChecks22
import SClean.TargetDemandChecks23
import SClean.TargetDemandChecks24
import SClean.TargetDemandChecks25
import SClean.TargetDemandChecks26
import SClean.TargetDemandChecks27
import SClean.TargetDemandChecks28
import SClean.TargetDemandChecks29
import SClean.TargetDemandChecks30
import SClean.TargetDemandChecks31
import SClean.TargetDemandChecks32
import SClean.TargetDemandChecks33
import SClean.TargetDemandChecks34
import SClean.TargetDemandChecks35
import SClean.TargetDemandChecks36
import SClean.TargetDemandChecks37
import SClean.TargetDemandChecks38
import SClean.TargetDemandChecks39
import SClean.TargetDemandChecks40
import SClean.TargetDemandChecks41
import SClean.TargetDemandChecks42
import SClean.TargetDemandChecks43
import SClean.TargetDemandChecks44
import SClean.TargetDemandChecks45
import SClean.TargetDemandChecks46
import SClean.TargetDemandChecks47
import SClean.TargetDemandChecks48
import SClean.TargetDemandChecks49
import SClean.TargetDemandChecks50
import SClean.TargetDemandChecks51
import SClean.TargetDemandChecks52
import SClean.TargetDemandChecks53
import SClean.TargetDemandChecks54
import SClean.TargetDemandChecks55
import SClean.TargetDemandChecks56

namespace SClean.TargetDemandComplete
-- @ref LLP 0002.003#34-producers — every block has checked target liveness and materialized keys.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks TargetDemand.proposal

theorem checked (index : Nat) (bound : index < 901) : TargetDemand.check index = true := by
  have choices : index/16 = 0 ∨ index/16 = 1 ∨ index/16 = 2 ∨ index/16 = 3 ∨ index/16 = 4 ∨ index/16 = 5 ∨ index/16 = 6 ∨ index/16 = 7 ∨ index/16 = 8 ∨ index/16 = 9 ∨ index/16 = 10 ∨ index/16 = 11 ∨ index/16 = 12 ∨ index/16 = 13 ∨ index/16 = 14 ∨ index/16 = 15 ∨ index/16 = 16 ∨ index/16 = 17 ∨ index/16 = 18 ∨ index/16 = 19 ∨ index/16 = 20 ∨ index/16 = 21 ∨ index/16 = 22 ∨ index/16 = 23 ∨ index/16 = 24 ∨ index/16 = 25 ∨ index/16 = 26 ∨ index/16 = 27 ∨ index/16 = 28 ∨ index/16 = 29 ∨ index/16 = 30 ∨ index/16 = 31 ∨ index/16 = 32 ∨ index/16 = 33 ∨ index/16 = 34 ∨ index/16 = 35 ∨ index/16 = 36 ∨ index/16 = 37 ∨ index/16 = 38 ∨ index/16 = 39 ∨ index/16 = 40 ∨ index/16 = 41 ∨ index/16 = 42 ∨ index/16 = 43 ∨ index/16 = 44 ∨ index/16 = 45 ∨ index/16 = 46 ∨ index/16 = 47 ∨ index/16 = 48 ∨ index/16 = 49 ∨ index/16 = 50 ∨ index/16 = 51 ∨ index/16 = 52 ∨ index/16 = 53 ∨ index/16 = 54 ∨ index/16 = 55 ∨ index/16 = 56 := by omega
  rcases choices with b0 | b1 | b2 | b3 | b4 | b5 | b6 | b7 | b8 | b9 | b10 | b11 | b12 | b13 | b14 | b15 | b16 | b17 | b18 | b19 | b20 | b21 | b22 | b23 | b24 | b25 | b26 | b27 | b28 | b29 | b30 | b31 | b32 | b33 | b34 | b35 | b36 | b37 | b38 | b39 | b40 | b41 | b42 | b43 | b44 | b45 | b46 | b47 | b48 | b49 | b50 | b51 | b52 | b53 | b54 | b55 | b56
  · have same : index = 0+index%16 := by omega
    have checked := TargetDemandChecks00.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 16+index%16 := by omega
    have checked := TargetDemandChecks01.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 32+index%16 := by omega
    have checked := TargetDemandChecks02.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 48+index%16 := by omega
    have checked := TargetDemandChecks03.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 64+index%16 := by omega
    have checked := TargetDemandChecks04.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 80+index%16 := by omega
    have checked := TargetDemandChecks05.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 96+index%16 := by omega
    have checked := TargetDemandChecks06.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 112+index%16 := by omega
    have checked := TargetDemandChecks07.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 128+index%16 := by omega
    have checked := TargetDemandChecks08.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 144+index%16 := by omega
    have checked := TargetDemandChecks09.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 160+index%16 := by omega
    have checked := TargetDemandChecks10.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 176+index%16 := by omega
    have checked := TargetDemandChecks11.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 192+index%16 := by omega
    have checked := TargetDemandChecks12.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 208+index%16 := by omega
    have checked := TargetDemandChecks13.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 224+index%16 := by omega
    have checked := TargetDemandChecks14.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 240+index%16 := by omega
    have checked := TargetDemandChecks15.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 256+index%16 := by omega
    have checked := TargetDemandChecks16.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 272+index%16 := by omega
    have checked := TargetDemandChecks17.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 288+index%16 := by omega
    have checked := TargetDemandChecks18.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 304+index%16 := by omega
    have checked := TargetDemandChecks19.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 320+index%16 := by omega
    have checked := TargetDemandChecks20.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 336+index%16 := by omega
    have checked := TargetDemandChecks21.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 352+index%16 := by omega
    have checked := TargetDemandChecks22.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 368+index%16 := by omega
    have checked := TargetDemandChecks23.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 384+index%16 := by omega
    have checked := TargetDemandChecks24.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 400+index%16 := by omega
    have checked := TargetDemandChecks25.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 416+index%16 := by omega
    have checked := TargetDemandChecks26.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 432+index%16 := by omega
    have checked := TargetDemandChecks27.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 448+index%16 := by omega
    have checked := TargetDemandChecks28.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 464+index%16 := by omega
    have checked := TargetDemandChecks29.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 480+index%16 := by omega
    have checked := TargetDemandChecks30.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 496+index%16 := by omega
    have checked := TargetDemandChecks31.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 512+index%16 := by omega
    have checked := TargetDemandChecks32.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 528+index%16 := by omega
    have checked := TargetDemandChecks33.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 544+index%16 := by omega
    have checked := TargetDemandChecks34.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 560+index%16 := by omega
    have checked := TargetDemandChecks35.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 576+index%16 := by omega
    have checked := TargetDemandChecks36.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 592+index%16 := by omega
    have checked := TargetDemandChecks37.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 608+index%16 := by omega
    have checked := TargetDemandChecks38.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 624+index%16 := by omega
    have checked := TargetDemandChecks39.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 640+index%16 := by omega
    have checked := TargetDemandChecks40.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 656+index%16 := by omega
    have checked := TargetDemandChecks41.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 672+index%16 := by omega
    have checked := TargetDemandChecks42.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 688+index%16 := by omega
    have checked := TargetDemandChecks43.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 704+index%16 := by omega
    have checked := TargetDemandChecks44.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 720+index%16 := by omega
    have checked := TargetDemandChecks45.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 736+index%16 := by omega
    have checked := TargetDemandChecks46.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 752+index%16 := by omega
    have checked := TargetDemandChecks47.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 768+index%16 := by omega
    have checked := TargetDemandChecks48.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 784+index%16 := by omega
    have checked := TargetDemandChecks49.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 800+index%16 := by omega
    have checked := TargetDemandChecks50.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 816+index%16 := by omega
    have checked := TargetDemandChecks51.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 832+index%16 := by omega
    have checked := TargetDemandChecks52.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 848+index%16 := by omega
    have checked := TargetDemandChecks53.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 864+index%16 := by omega
    have checked := TargetDemandChecks54.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 880+index%16 := by omega
    have checked := TargetDemandChecks55.checked (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 896+index%16 := by omega
    have checked := TargetDemandChecks56.checked (index%16) (by omega)
    simpa only [←same] using checked

#print axioms checked
end SClean.TargetDemandComplete
