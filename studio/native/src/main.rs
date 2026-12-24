mod capture;
use capture::Surface;
use std::{
    io::{self, BufRead},
    time::Instant,
};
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
fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 6 && args[1] == "--frame" {
        let bytes = std::fs::read(&args[2]).unwrap();
        let pixels: Vec<_> = bytes
            .chunks_exact(4)
            .map(|p| u32::from_le_bytes(p.try_into().unwrap()))
            .collect();
        let start = Instant::now();
        let bars = scan(
            &pixels,
            args[3].parse().unwrap(),
            args[4].parse().unwrap(),
            args[5].parse().unwrap(),
        );
        println!("{bars:?} {:?}", start.elapsed());
        return;
    }
    Surface::init();
    let mut surface = None;
    let mut track = Track::default();
    let mut last = Instant::now();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let start = Instant::now();
        if last.elapsed().as_millis() > 850 || line.starts_with('!') {
            track = Track::default()
        }
        last = start;
        let mut count = 0;
        let value = Surface::read(&mut surface).and_then(|(p, w, h, height)| {
            let width = line
                .trim_start_matches('!')
                .parse::<usize>()
                .ok()
                .filter(|v| (45..=300).contains(v))
                .unwrap_or((height * 100 / 1080) as usize);
            let bars = scan(p, w, h, width);
            count = bars.len();
            track.sample(&bars)
        });
        if count == 0 {
            track = Track::default()
        }
        let (hp, mp, drop) = value.unwrap_or((-1, -1, 0));
        println!("{hp} {mp} {drop} {count} {}", start.elapsed().as_micros())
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
