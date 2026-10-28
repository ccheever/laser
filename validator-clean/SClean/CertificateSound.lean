import SClean.CertificateChecks00
import SClean.CertificateChecks01
import SClean.CertificateChecks02
import SClean.CertificateChecks03
import SClean.CertificateChecks04
import SClean.CertificateChecks05
import SClean.CertificateChecks06
import SClean.CertificateChecks07
import SClean.CertificateChecks08
import SClean.CertificateChecks09
import SClean.CertificateChecks10
import SClean.CertificateChecks11
import SClean.CertificateChecks12
import SClean.CertificateChecks13
import SClean.CertificateChecks14
import SClean.CertificateChecks15
import SClean.CertificateChecks16
import SClean.CertificateChecks17
import SClean.CertificateChecks18
import SClean.CertificateChecks19
import SClean.CertificateChecks20
import SClean.CertificateChecks21
import SClean.CertificateChecks22
import SClean.CertificateChecks23
import SClean.CertificateChecks24
import SClean.CertificateChecks25
import SClean.CertificateChecks26
import SClean.CertificateChecks27
import SClean.CertificateChecks28
import SClean.CertificateChecks29
import SClean.CertificateChecks30
import SClean.CertificateChecks31
import SClean.CertificateChecks32
import SClean.CertificateChecks33
import SClean.CertificateChecks34
import SClean.CertificateChecks35
import SClean.CertificateChecks36
import SClean.CertificateChecks37
import SClean.CertificateChecks38
import SClean.CertificateChecks39
import SClean.CertificateChecks40
import SClean.CertificateChecks41
import SClean.CertificateChecks42
import SClean.CertificateChecks43
import SClean.CertificateChecks44
import SClean.CertificateChecks45
import SClean.CertificateChecks46
import SClean.CertificateChecks47
import SClean.CertificateChecks48
import SClean.CertificateChecks49
import SClean.CertificateChecks50
import SClean.CertificateChecks51
import SClean.CertificateChecks52
import SClean.CertificateChecks53
import SClean.CertificateChecks54
import SClean.CertificateChecks55
import SClean.CertificateChecks56

namespace SClean.CertificateSound
-- @ref LLP 0002.003#34-producers — every concrete block is covered by checked batches.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] BlockData.blocks

theorem values (index : Nat) (bound : index < 901) :
  Tables.check (BlockData.blocks[index]'(by rw [BlockCount.count]; exact bound)) = true := by
  have choices : index/16 = 0 ∨ index/16 = 1 ∨ index/16 = 2 ∨ index/16 = 3 ∨ index/16 = 4 ∨ index/16 = 5 ∨ index/16 = 6 ∨ index/16 = 7 ∨ index/16 = 8 ∨ index/16 = 9 ∨ index/16 = 10 ∨ index/16 = 11 ∨ index/16 = 12 ∨ index/16 = 13 ∨ index/16 = 14 ∨ index/16 = 15 ∨ index/16 = 16 ∨ index/16 = 17 ∨ index/16 = 18 ∨ index/16 = 19 ∨ index/16 = 20 ∨ index/16 = 21 ∨ index/16 = 22 ∨ index/16 = 23 ∨ index/16 = 24 ∨ index/16 = 25 ∨ index/16 = 26 ∨ index/16 = 27 ∨ index/16 = 28 ∨ index/16 = 29 ∨ index/16 = 30 ∨ index/16 = 31 ∨ index/16 = 32 ∨ index/16 = 33 ∨ index/16 = 34 ∨ index/16 = 35 ∨ index/16 = 36 ∨ index/16 = 37 ∨ index/16 = 38 ∨ index/16 = 39 ∨ index/16 = 40 ∨ index/16 = 41 ∨ index/16 = 42 ∨ index/16 = 43 ∨ index/16 = 44 ∨ index/16 = 45 ∨ index/16 = 46 ∨ index/16 = 47 ∨ index/16 = 48 ∨ index/16 = 49 ∨ index/16 = 50 ∨ index/16 = 51 ∨ index/16 = 52 ∨ index/16 = 53 ∨ index/16 = 54 ∨ index/16 = 55 ∨ index/16 = 56 := by omega
  rcases choices with b0 | b1 | b2 | b3 | b4 | b5 | b6 | b7 | b8 | b9 | b10 | b11 | b12 | b13 | b14 | b15 | b16 | b17 | b18 | b19 | b20 | b21 | b22 | b23 | b24 | b25 | b26 | b27 | b28 | b29 | b30 | b31 | b32 | b33 | b34 | b35 | b36 | b37 | b38 | b39 | b40 | b41 | b42 | b43 | b44 | b45 | b46 | b47 | b48 | b49 | b50 | b51 | b52 | b53 | b54 | b55 | b56
  · have same : index = 0+index%16 := by omega
    have checked := CertificateChecks00.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 16+index%16 := by omega
    have checked := CertificateChecks01.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 32+index%16 := by omega
    have checked := CertificateChecks02.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 48+index%16 := by omega
    have checked := CertificateChecks03.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 64+index%16 := by omega
    have checked := CertificateChecks04.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 80+index%16 := by omega
    have checked := CertificateChecks05.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 96+index%16 := by omega
    have checked := CertificateChecks06.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 112+index%16 := by omega
    have checked := CertificateChecks07.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 128+index%16 := by omega
    have checked := CertificateChecks08.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 144+index%16 := by omega
    have checked := CertificateChecks09.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 160+index%16 := by omega
    have checked := CertificateChecks10.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 176+index%16 := by omega
    have checked := CertificateChecks11.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 192+index%16 := by omega
    have checked := CertificateChecks12.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 208+index%16 := by omega
    have checked := CertificateChecks13.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 224+index%16 := by omega
    have checked := CertificateChecks14.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 240+index%16 := by omega
    have checked := CertificateChecks15.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 256+index%16 := by omega
    have checked := CertificateChecks16.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 272+index%16 := by omega
    have checked := CertificateChecks17.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 288+index%16 := by omega
    have checked := CertificateChecks18.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 304+index%16 := by omega
    have checked := CertificateChecks19.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 320+index%16 := by omega
    have checked := CertificateChecks20.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 336+index%16 := by omega
    have checked := CertificateChecks21.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 352+index%16 := by omega
    have checked := CertificateChecks22.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 368+index%16 := by omega
    have checked := CertificateChecks23.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 384+index%16 := by omega
    have checked := CertificateChecks24.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 400+index%16 := by omega
    have checked := CertificateChecks25.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 416+index%16 := by omega
    have checked := CertificateChecks26.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 432+index%16 := by omega
    have checked := CertificateChecks27.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 448+index%16 := by omega
    have checked := CertificateChecks28.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 464+index%16 := by omega
    have checked := CertificateChecks29.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 480+index%16 := by omega
    have checked := CertificateChecks30.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 496+index%16 := by omega
    have checked := CertificateChecks31.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 512+index%16 := by omega
    have checked := CertificateChecks32.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 528+index%16 := by omega
    have checked := CertificateChecks33.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 544+index%16 := by omega
    have checked := CertificateChecks34.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 560+index%16 := by omega
    have checked := CertificateChecks35.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 576+index%16 := by omega
    have checked := CertificateChecks36.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 592+index%16 := by omega
    have checked := CertificateChecks37.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 608+index%16 := by omega
    have checked := CertificateChecks38.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 624+index%16 := by omega
    have checked := CertificateChecks39.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 640+index%16 := by omega
    have checked := CertificateChecks40.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 656+index%16 := by omega
    have checked := CertificateChecks41.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 672+index%16 := by omega
    have checked := CertificateChecks42.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 688+index%16 := by omega
    have checked := CertificateChecks43.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 704+index%16 := by omega
    have checked := CertificateChecks44.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 720+index%16 := by omega
    have checked := CertificateChecks45.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 736+index%16 := by omega
    have checked := CertificateChecks46.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 752+index%16 := by omega
    have checked := CertificateChecks47.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 768+index%16 := by omega
    have checked := CertificateChecks48.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 784+index%16 := by omega
    have checked := CertificateChecks49.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 800+index%16 := by omega
    have checked := CertificateChecks50.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 816+index%16 := by omega
    have checked := CertificateChecks51.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 832+index%16 := by omega
    have checked := CertificateChecks52.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 848+index%16 := by omega
    have checked := CertificateChecks53.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 864+index%16 := by omega
    have checked := CertificateChecks54.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 880+index%16 := by omega
    have checked := CertificateChecks55.values (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 896+index%16 := by omega
    have checked := CertificateChecks56.values (index%16) (by omega)
    simpa only [←same] using checked

theorem flow (index : Nat) (bound : index < 901) :
  Flow.check (BlockData.blocks[index]'(by rw [BlockCount.count]; exact bound)) = true := by
  have choices : index/16 = 0 ∨ index/16 = 1 ∨ index/16 = 2 ∨ index/16 = 3 ∨ index/16 = 4 ∨ index/16 = 5 ∨ index/16 = 6 ∨ index/16 = 7 ∨ index/16 = 8 ∨ index/16 = 9 ∨ index/16 = 10 ∨ index/16 = 11 ∨ index/16 = 12 ∨ index/16 = 13 ∨ index/16 = 14 ∨ index/16 = 15 ∨ index/16 = 16 ∨ index/16 = 17 ∨ index/16 = 18 ∨ index/16 = 19 ∨ index/16 = 20 ∨ index/16 = 21 ∨ index/16 = 22 ∨ index/16 = 23 ∨ index/16 = 24 ∨ index/16 = 25 ∨ index/16 = 26 ∨ index/16 = 27 ∨ index/16 = 28 ∨ index/16 = 29 ∨ index/16 = 30 ∨ index/16 = 31 ∨ index/16 = 32 ∨ index/16 = 33 ∨ index/16 = 34 ∨ index/16 = 35 ∨ index/16 = 36 ∨ index/16 = 37 ∨ index/16 = 38 ∨ index/16 = 39 ∨ index/16 = 40 ∨ index/16 = 41 ∨ index/16 = 42 ∨ index/16 = 43 ∨ index/16 = 44 ∨ index/16 = 45 ∨ index/16 = 46 ∨ index/16 = 47 ∨ index/16 = 48 ∨ index/16 = 49 ∨ index/16 = 50 ∨ index/16 = 51 ∨ index/16 = 52 ∨ index/16 = 53 ∨ index/16 = 54 ∨ index/16 = 55 ∨ index/16 = 56 := by omega
  rcases choices with b0 | b1 | b2 | b3 | b4 | b5 | b6 | b7 | b8 | b9 | b10 | b11 | b12 | b13 | b14 | b15 | b16 | b17 | b18 | b19 | b20 | b21 | b22 | b23 | b24 | b25 | b26 | b27 | b28 | b29 | b30 | b31 | b32 | b33 | b34 | b35 | b36 | b37 | b38 | b39 | b40 | b41 | b42 | b43 | b44 | b45 | b46 | b47 | b48 | b49 | b50 | b51 | b52 | b53 | b54 | b55 | b56
  · have same : index = 0+index%16 := by omega
    have checked := CertificateChecks00.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 16+index%16 := by omega
    have checked := CertificateChecks01.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 32+index%16 := by omega
    have checked := CertificateChecks02.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 48+index%16 := by omega
    have checked := CertificateChecks03.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 64+index%16 := by omega
    have checked := CertificateChecks04.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 80+index%16 := by omega
    have checked := CertificateChecks05.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 96+index%16 := by omega
    have checked := CertificateChecks06.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 112+index%16 := by omega
    have checked := CertificateChecks07.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 128+index%16 := by omega
    have checked := CertificateChecks08.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 144+index%16 := by omega
    have checked := CertificateChecks09.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 160+index%16 := by omega
    have checked := CertificateChecks10.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 176+index%16 := by omega
    have checked := CertificateChecks11.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 192+index%16 := by omega
    have checked := CertificateChecks12.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 208+index%16 := by omega
    have checked := CertificateChecks13.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 224+index%16 := by omega
    have checked := CertificateChecks14.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 240+index%16 := by omega
    have checked := CertificateChecks15.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 256+index%16 := by omega
    have checked := CertificateChecks16.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 272+index%16 := by omega
    have checked := CertificateChecks17.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 288+index%16 := by omega
    have checked := CertificateChecks18.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 304+index%16 := by omega
    have checked := CertificateChecks19.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 320+index%16 := by omega
    have checked := CertificateChecks20.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 336+index%16 := by omega
    have checked := CertificateChecks21.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 352+index%16 := by omega
    have checked := CertificateChecks22.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 368+index%16 := by omega
    have checked := CertificateChecks23.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 384+index%16 := by omega
    have checked := CertificateChecks24.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 400+index%16 := by omega
    have checked := CertificateChecks25.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 416+index%16 := by omega
    have checked := CertificateChecks26.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 432+index%16 := by omega
    have checked := CertificateChecks27.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 448+index%16 := by omega
    have checked := CertificateChecks28.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 464+index%16 := by omega
    have checked := CertificateChecks29.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 480+index%16 := by omega
    have checked := CertificateChecks30.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 496+index%16 := by omega
    have checked := CertificateChecks31.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 512+index%16 := by omega
    have checked := CertificateChecks32.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 528+index%16 := by omega
    have checked := CertificateChecks33.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 544+index%16 := by omega
    have checked := CertificateChecks34.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 560+index%16 := by omega
    have checked := CertificateChecks35.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 576+index%16 := by omega
    have checked := CertificateChecks36.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 592+index%16 := by omega
    have checked := CertificateChecks37.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 608+index%16 := by omega
    have checked := CertificateChecks38.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 624+index%16 := by omega
    have checked := CertificateChecks39.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 640+index%16 := by omega
    have checked := CertificateChecks40.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 656+index%16 := by omega
    have checked := CertificateChecks41.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 672+index%16 := by omega
    have checked := CertificateChecks42.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 688+index%16 := by omega
    have checked := CertificateChecks43.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 704+index%16 := by omega
    have checked := CertificateChecks44.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 720+index%16 := by omega
    have checked := CertificateChecks45.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 736+index%16 := by omega
    have checked := CertificateChecks46.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 752+index%16 := by omega
    have checked := CertificateChecks47.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 768+index%16 := by omega
    have checked := CertificateChecks48.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 784+index%16 := by omega
    have checked := CertificateChecks49.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 800+index%16 := by omega
    have checked := CertificateChecks50.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 816+index%16 := by omega
    have checked := CertificateChecks51.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 832+index%16 := by omega
    have checked := CertificateChecks52.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 848+index%16 := by omega
    have checked := CertificateChecks53.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 864+index%16 := by omega
    have checked := CertificateChecks54.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 880+index%16 := by omega
    have checked := CertificateChecks55.flow (index%16) (by omega)
    simpa only [←same] using checked
  · have same : index = 896+index%16 := by omega
    have checked := CertificateChecks56.flow (index%16) (by omega)
    simpa only [←same] using checked

end SClean.CertificateSound
