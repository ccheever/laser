a=read('sound')
a=a[:a.index('pub struct Audio')]+bridge('sound')+'\n'+a[a.index('#[derive(Clone, Debug, PartialEq)]\npub enum Source'):]
a=method(a,'frames','k::ga_frames(self.data.len() as u64,self.stereo as u64).unwrap() as _')
a=method(a,'refusal','reason(k::ga_filter_refusal(self.low_pass,self.high_pass).unwrap())')
a=method(a,'refusal','let (model,[a,b,c])=self.words(); reason(k::ga_distance_refusal(model as _,a,b,c).unwrap())',a.index('impl Distance {'))
a=method(a,'gain','let (model,[a,b,c])=self.words(); k::ga_distance_gain(model as _,a,b,c,d,0).unwrap()')
a=a[:a.rindex('    #[',0,a.index('pub(crate) fn seeded'))]+a[a.index('    fn words('):]
a=a[:a.index('    fn from_words(')]+'}\nimpl Source {pub fn refusal(&self)->Option<&\'static str>{reason(k::ga_source_refusal(&source_row(self),0).unwrap())}}\n'
put('sound',a)
