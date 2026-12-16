use crate::style::{profiled,roles,wide,ColorValue};
use laser_style as k;

fn packed(c: Option<ColorValue>) -> k::KsPackedColor {
    k::ks_svg_pack_color(&super::bridge::project_color(c)).unwrap()
}

#[derive(Default)]
struct Session {
    rows: Vec<k::KsPaintRow>,
    pool: Vec<u8>,
}
impl Session {
    fn resource(&mut self, color: ColorValue) {
        use ColorValue::*;
        let mut r = k::KsPaintRow::default();
        let c = packed(Some(color));
        r.tag = c.tag;
        r.id = c.bits as u32;
        r.first = self.pool.len() as u32;
        match color {
            Platform(id) => {
                let Some(p) = roles::platform(id) else {return};
                r.value = packed(Some(p.fallback));
                self.pool.extend(p.text.bytes());
                r.count = p.text.len() as u32;
                if let Some(web) = &p.web {
                    r.flags |= 4;
                    r.web = self.pool.len() as u32;
                    r.size = web.len() as u32;
                    self.pool.extend(web.bytes());
                }
            }
            Wide(id) => {
                let Some(p) = wide::wide(id) else {return};
                r.value = packed(Some(p.fallback()));
                self.pool.extend(p.text.bytes());
                r.count = p.text.len() as u32;
            }
            Profiled(id) => {
                let Some(p) = profiled::profiled(id) else {return};
                self.pool.extend(p.text.bytes());
                r.count = p.text.len() as u32;
            }
            _ => return,
        }
        self.rows.push(r);
    }
    fn capture(values: &[ColorValue]) -> Self {
        let mut session = Self::default();
        for &c in values {session.resource(c);}
        for (id,value) in roles::overrides() {
            session.resource(value);
            session.rows.push(k::KsPaintRow{tag:2,id:id.into(),value:packed(Some(value)),..Default::default()});
        }
        for ((kind,id,dark),value) in roles::svg_reports() {
            let tag = 2+u32::from(kind);
            let id = u32::from(id);
            let i = session.rows.iter().position(|r|r.id==id && r.tag==tag).unwrap_or_else(|| {
                session.rows.push(k::KsPaintRow{tag,id,value:packed(None),..Default::default()});
                session.rows.len()-1
            });
            let r = &mut session.rows[i];
            if dark {r.flags|=2;r.dark=value.0;} else {r.flags|=1;r.light=value.0;}
        }
        session
    }
}
pub(super) fn text(c:ColorValue, mode:crate::gradient::ColorText) -> String {
    let v = packed(Some(c));
    let session = Session::capture(&[c]);
    let neutral = roles::column()==roles::Column::Neutral;
    let wire = matches!(mode,crate::gradient::ColorText::Wire);
    super::bridge::render(|dst|k::ks_svg_color_text(v,&session.rows,&session.pool,neutral,roles::svg_live(),wire,dst).unwrap())
}
pub(super) fn resolve(receiver:u32,current:ColorValue,stored:Option<ColorValue>,dark:bool) -> Option<crate::Color> {
    let accent = roles::scoped_accent();
    let values = [Some(current),stored,accent].into_iter().flatten().collect::<Vec<_>>();
    let session = Session::capture(&values);
    let r = k::ks_svg_appearance(receiver,packed(Some(current)),packed(stored),packed(accent),&session.rows,dark,roles::column()==roles::Column::Neutral).unwrap();
    (r>>32==1).then_some(crate::Color(r as u32))
}
