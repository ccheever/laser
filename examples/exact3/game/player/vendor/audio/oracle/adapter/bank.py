a=read('sound')
a=a[:a.index('pub struct Audio')]+bridge('sound')+'\n'+a[a.index('#[derive(Clone, Debug, PartialEq)]\npub enum Source'):]
a=method(a,'frames','k::ga_frames(self.data.len() as u64,self.stereo as u64).unwrap() as _')
a=method(a,'refusal','reason(k::ga_filter_refusal(self.low_pass,self.high_pass).unwrap())')
a=method(a,'refusal','let (model,[a,b,c])=self.words(); reason(k::ga_distance_refusal(model as _,a,b,c).unwrap())',a.index('impl Distance {'))
a=method(a,'gain','let (model,[a,b,c])=self.words(); k::ga_distance_gain(model as _,a,b,c,d,0).unwrap()')
a=a[:a.rindex('    #[',0,a.index('pub(crate) fn seeded'))]+a[a.index('    fn words('):]
a=a[:a.index('    fn from_words(')]+'}\nimpl Source {pub fn refusal(&self)->Option<&\'static str>{reason(k::ga_source_refusal(&source_row(self),0).unwrap())}}\n'
a=a.replace('use exact_game_core::data::{DecodeError, Reader, Writer};','')
for channels,name in enumerate(['mono','stereo'],1):
    a=method(a,name,'let w=defaults(rate,'+str(channels)+',0.,0.);Self{rate:w[3] as _,stereo:w[2]!=0,data:data.into()}')
for name,cutoffs in [('low_pass','hz,0.'),('high_pass','0.,hz')]:
    a=method(a,name,'let w=defaults(0,1,'+cutoffs+');Self{low_pass:crate::rows::f(w[12]),high_pass:crate::rows::f(w[13])}')
a=method(a,'default','let w=blank();Self{attack:crate::rows::f(w[8]),decay:crate::rows::f(w[9]),sustain:crate::rows::f(w[10]),release:crate::rows::f(w[11])}',a.index('impl Default for Envelope'))
a=method(a,'default','let w=blank();Self::Inverse{reference:crate::rows::f(w[15]),rolloff:crate::rows::f(w[16])}',a.index('impl Default for Distance'))
put('sound',a)
