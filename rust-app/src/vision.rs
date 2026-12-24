use crate::capture::Surface;
fn red(c: u32) -> bool {
    let [b, g, r, _] = c.to_le_bytes();
    r > 110 && r.saturating_sub(g) > 63 && r.saturating_sub(b) > 65
}
fn blue(c: u32) -> bool {
    let [b, g, r, _] = c.to_le_bytes();
    b > 115 && b.saturating_sub(g) > 38 && b.saturating_sub(r) > 52
}
#[derive(Clone, Copy, Debug)]
struct Bar {
    x: usize,
    y: usize,
    hp: i32,
    mp: i32,
}
fn run(line: &[u32], test: fn(u32) -> bool) -> usize {
    let mut end = 0;
    for (i, &c) in line.iter().enumerate() {
        if test(c) {
            end = i + 1
        } else if i >= end + 2 {
            break;
        }
    }
    end
}
fn scan(p: &[u32], w: usize, h: usize, width: usize) -> Vec<Bar> {
    let mut bars: Vec<Bar> = vec![];
    if w < width + 8 || h < width || p.len() != w * h {
        return bars;
    }
    for y in (2..h - width / 6).step_by(2) {
        let row = &p[y * w..][..w];
        let mut x = 3;
        while x + width + 3 < w {
            if !red(row[x]) {
                x += 1;
                continue;
            }
            let start = x;
            let hp = run(&row[x..x + width], red);
            x += hp.max(1);
            if hp < 5
                || !red(p[(y + 2) * w + start + 3])
                || bars
                    .iter()
                    .any(|b| b.y.abs_diff(y) < width / 10 && b.x.abs_diff(start) < 10)
            {
                continue;
            }
            let mut mp = 0;
            for j in y + width / 20..=y + width / 7 {
                let line = &p[j * w + start..][..width];
                if blue(line[2]) {
                    mp = mp.max(run(line, blue))
                }
            }
            if mp < 5 {
                continue;
            }
            let dark = |v: &u32| v.to_le_bytes()[..3].iter().all(|&a| a < 75);
            let tail = &row[start + hp..start + width];
            if tail.len() > 6 && tail.iter().filter(|v| dark(v)).count() * 4 < tail.len() * 3 {
                continue;
            }
            if red(row[start + width + 2]) || !row[start - 3..start].iter().any(dark) {
                continue;
            }
            bars.push(Bar {
                x: start,
                y,
                hp: (hp * 100 / width) as i32,
                mp: (mp * 100 / width) as i32,
            });
            if bars.len() >= 6 {
                return bars;
            }
        }
    }
    bars
}
#[derive(Default)]
struct Track {
    last: Option<Bar>,
    pending: Option<(i32, i32)>,
}
impl Track {
    fn sample(&mut self, bars: &[Bar]) -> Option<(i32, i32, i32)> {
        let [b] = bars else {
            *self = Self::default();
            return None;
        };
        let a = self.last.replace(*b)?;
        let drop = a.mp - b.mp;
        let previous = self.pending.take();
        if a.x.abs_diff(b.x) > 135 || a.y.abs_diff(b.y) > 110 || a.hp.abs_diff(b.hp) > 32 {
            return None;
        }
        if (10..=75).contains(&drop) {
            self.pending = Some((drop, b.mp))
        }
        let spent = previous
            .filter(|(_, level)| level.abs_diff(b.mp) <= 3)
            .map_or(0, |v| v.0);
        Some((b.hp, b.mp, spent))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_mana_drop_only() {
        let mut t = Track::default();
        let b = Bar {
            x: 0,
            y: 0,
            hp: 70,
            mp: 91,
        };
        let c = Bar { mp: 57, ..b };
        assert_eq!(t.sample(&[b]), None);
        assert_eq!(t.sample(&[c]).unwrap().2, 0);
        assert_eq!(t.sample(&[c]).unwrap().2, 34);
        assert_eq!(t.sample(&[b, c]), None);
        assert_eq!(t.sample(&[b]), None);
    }
}

use crate::{V,json};
use std::time::Instant;
pub fn start(glass:std::sync::Arc<std::sync::Mutex<Option<eframe::egui::ColorImage>>>)->(std::sync::mpsc::SyncSender<(String,usize,bool)>,std::sync::Arc<std::sync::Mutex<(Instant,V)>>){
 let (tx,rx)=std::sync::mpsc::sync_channel::<(String,usize,bool)>(1);
 let shared=std::sync::Arc::new(std::sync::Mutex::new((Instant::now(),V::Null)));let output=shared.clone();
 std::thread::spawn(move||{
 let mut small=None;let mut strip=None;let mut cache=None;let mut track=Track::default();let mut prev=String::new();let mut last=Instant::now();let mut next=last;let mut cast=(last,0);
 for (key,width,blur) in rx{let start=Instant::now();if start<next{continue}
 if prev!=key||last.elapsed().as_millis()>850{track=Track::default();cast=(start,0)}
 let bars=if key.is_empty(){vec![]}else{Surface::read(&mut cache,crate::capture::Region::Lane).map(|(p,w,h,height)|scan(p,w,h,if width<45{(height*100/1080)as usize}else{width.min(300)})).unwrap_or_default()};
 let mut val=if let Some((hp,mp,drop))=track.sample(&bars){if drop>0{cast=(start,drop)}
 json!({"key":key,"hp":hp,"mp":mp,"drop":if cast.0.elapsed().as_millis()<2400{cast.1}else{0}})}else{cast=(start,0);V::Null};
 if let Some((pixels,w,h,height))=Surface::read(&mut strip,crate::capture::Region::Skills){
 val["plus"]=json!(plus_buttons(pixels,w,h,height));
 }
 if blur&&start.elapsed().as_millis()<5{
 if let Some((p,w,h,_))=Surface::read(&mut small,crate::capture::Region::Glass){
 let rgb=p.iter().flat_map(|pixel|{let [b,g,r,_]=pixel.to_le_bytes();[r,g,b]}).collect();
 if let Some(img)=image::RgbImage::from_raw(w as u32,h as u32,rgb){
 let soft=image::imageops::blur(&img,1.35);
 *glass.lock().unwrap()=Some(eframe::egui::ColorImage::from_rgb([w,h],soft.as_raw()));
 }
 }}
 let ms=start.elapsed().as_millis();next=start+std::time::Duration::from_millis(if ms>16{10000}else if ms>5{600}else{295});
 *output.lock().unwrap()=(start,val);prev=key;last=start
 }
 });(tx,shared)
}

// Coordinates in a 1080p HUD, relative to the centre of the ability bar.
fn plus_buttons(p:&[u32],w:usize,h:usize,height:i32)->Vec<i32>{
 let z=height as f32/1080.;
 let mut result=vec![];
 let rgb=|x:usize,y:usize|p[y*w+x].to_le_bytes();
 for dx in -188..=188{
 let x=(w as f32/2.+dx as f32*z).round() as usize;
 if result.last().is_some_and(|last|dx-last<35){continue}
 for dy in -6..=6{
 let y=(h as f32/2.+dy as f32*z).round()as usize;
 let sample=|a:f32,b:f32|rgb((x as f32+a*z).round()as usize,(y as f32+b*z).round()as usize);
 let brown=|[b,g,r,_]:[u8;4]|r<125&&g<90&&b<42;
 let gold=|[b,g,r,_]:[u8;4]|r>=120&&r>g&&g>85&&g.saturating_sub(b)>30;
 if brown(sample(0.,0.))&&brown(sample(0.,-7.))&&[-1.,1.].iter().all(|&d|
 brown(sample(7.*d,0.))&&gold(sample(17.*d,0.))&&gold(sample(11.*d,-7.))){
 result.push(dx+2);break
 }
 }
 }
 result
}
