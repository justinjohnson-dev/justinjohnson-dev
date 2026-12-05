//! Squarified treemap (Bruls, Huizing, van Wijk).

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn inset(self, d: f64) -> Rect {
        Rect {
            x: self.x + d,
            y: self.y + d,
            w: (self.w - 2.0 * d).max(0.0),
            h: (self.h - 2.0 * d).max(0.0),
        }
    }
}

/// Lays `values` out inside `area`; returns one rect per value, in input order.
/// Zero or negative values get an empty rect.
pub fn squarify(values: &[f64], area: Rect) -> Vec<Rect> {
    let mut out = vec![Rect::default(); values.len()];
    let total: f64 = values.iter().filter(|v| **v > 0.0).sum();
    if total <= 0.0 {
        return out;
    }
    let scale = area.w * area.h / total;
    let areas: Vec<f64> = values.iter().map(|v| v.max(0.0) * scale).collect();
    let mut order: Vec<usize> = (0..values.len()).filter(|&i| areas[i] > 0.0).collect();
    order.sort_by(|&a, &b| areas[b].total_cmp(&areas[a]));

    let mut free = area;
    let mut row: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < order.len() {
        let side = free.w.min(free.h);
        let mut candidate = row.clone();
        candidate.push(order[i]);
        if row.is_empty() || worst(&candidate, &areas, side) <= worst(&row, &areas, side) {
            row = candidate;
            i += 1;
        } else {
            free = lay_row(&row, &areas, free, &mut out);
            row.clear();
        }
    }
    if !row.is_empty() {
        lay_row(&row, &areas, free, &mut out);
    }
    out
}

fn worst(row: &[usize], areas: &[f64], side: f64) -> f64 {
    let s: f64 = row.iter().map(|&i| areas[i]).sum();
    let max = row.iter().map(|&i| areas[i]).fold(0.0, f64::max);
    let min = row.iter().map(|&i| areas[i]).fold(f64::INFINITY, f64::min);
    let (s2, w2) = (s * s, side * side);
    (w2 * max / s2).max(s2 / (w2 * min))
}

fn lay_row(row: &[usize], areas: &[f64], free: Rect, out: &mut [Rect]) -> Rect {
    let s: f64 = row.iter().map(|&i| areas[i]).sum();
    if free.w >= free.h {
        let w = s / free.h;
        let mut y = free.y;
        for &i in row {
            let h = areas[i] / w;
            out[i] = Rect { x: free.x, y, w, h };
            y += h;
        }
        Rect {
            x: free.x + w,
            y: free.y,
            w: free.w - w,
            h: free.h,
        }
    } else {
        let h = s / free.w;
        let mut x = free.x;
        for &i in row {
            let w = areas[i] / h;
            out[i] = Rect { x, y: free.y, w, h };
            x += w;
        }
        Rect {
            x: free.x,
            y: free.y + h,
            w: free.w,
            h: free.h - h,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn overlap(a: &Rect, b: &Rect) -> f64 {
        let w = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
        let h = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
        if w > 0.0 && h > 0.0 { w * h } else { 0.0 }
    }

    #[test]
    fn areas_are_proportional_and_disjoint() {
        let area = Rect {
            x: 10.0,
            y: 20.0,
            w: 600.0,
            h: 200.0,
        };
        let vals = [6.0, 6.0, 4.0, 3.0, 2.0, 2.0, 1.0, 0.0];
        let rects = squarify(&vals, area);
        let total: f64 = vals.iter().sum();
        for (v, r) in vals.iter().zip(&rects) {
            let expect = v / total * area.w * area.h;
            assert!((r.w * r.h - expect).abs() < 1e-6, "{v}: {r:?}");
            if *v > 0.0 {
                assert!(r.x >= area.x - 1e-9 && r.y >= area.y - 1e-9);
                assert!(r.x + r.w <= area.x + area.w + 1e-6 && r.y + r.h <= area.y + area.h + 1e-6);
            }
        }
        for i in 0..rects.len() {
            for j in i + 1..rects.len() {
                assert!(overlap(&rects[i], &rects[j]) < 1e-6);
            }
        }
    }
}
