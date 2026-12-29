//! Where the islands go: side by side, the whole row in the middle of the screen.

use crate::{rect, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<K> {
    pub kind: K,
    pub w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub x: f32,
    pub w: f32,
}

/// Which sides of a window the pointer has: -1 for left or top, 1 for right or bottom. With none of them it moves.
pub type Edges = (i8, i8);

/// The sides near a point of `r`; corners reach further than the straight parts.
pub fn edges(r: Rect, x: f32, y: f32) -> Edges {
    let near = |d: f32| {
        let side = |at: f32, from: f32, to: f32| {
            if at - from < d {
                -1
            } else if to - at < d {
                1
            } else {
                0
            }
        };
        (side(x, r.x, r.right()), side(y, r.y, r.bottom()))
    };
    let corner = near(20.0);
    if corner.0 != 0 && corner.1 != 0 {
        corner
    } else {
        near(7.0)
    }
}
/// Where `r` is after the pointer has moved by `(dx, dy)`, inside of `room` and never smaller than `min`.
pub fn pulled(r: Rect, by: Edges, (dx, dy): (f32, f32), min: (f32, f32), room: Rect) -> Rect {
    // While one side is pulled, the other direction stays as it is.
    let (dx, dy) = if by == (0, 0) { (dx, dy) } else { (dx * by.0.abs() as f32, dy * by.1.abs() as f32) };
    let one = |side: i8, from: f32, to: f32, d: f32, min: f32, low: f32, high: f32| match side {
        0 => {
            let at = (from + d).min(high - (to - from)).max(low);
            (at, at + to - from)
        }
        1 => (from, (to + d).min(high).max(from + min)),
        _ => ((from + d).max(low).min(to - min), to),
    };
    let (x, right) = one(by.0, r.x, r.right(), dx.round(), min.0, room.x, room.right());
    let (y, bottom) = one(by.1, r.y, r.bottom(), dy.round(), min.1, room.y, room.bottom());
    rect(x, y, right - x, bottom - y)
}

/// A row of islands, centred as a whole.
pub fn row<K: Copy>(items: &[Item<K>], width: f32, gap: f32) -> Vec<Placed<K>> {
    let total = items.iter().map(|i| i.w + gap).sum::<f32>() - gap;
    let mut x = ((width - total) / 2.0).round();
    let mut out = Vec::with_capacity(items.len());
    for i in items {
        out.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + gap;
    }
    out
}

/// One island of a row takes a different width and the others make room for it. `hold` says which
/// point of it stays where it was: 0 is the left edge, 1 the right one. Who no longer fits is left out.
pub fn grow<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let (old, last) = (row[at], (width - margin - w).max(margin));
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(margin, last), w, ..old };
    let mut out = vec![new];
    let mut x = new.x;
    for p in row[..at].iter().rev() {
        x -= gap + p.w;
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
    }
    let mut x = new.x + new.w + gap;
    for p in &row[at + 1..] {
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        x += p.w + gap;
    }
    out
}

/// Would a panel of that width that grows out of `who` push others of the row off the screen?
pub fn pushes_out<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32) -> bool {
    grow(row, who, w, hold, width, gap, margin).len() < row.len()
}

/// How many apps fit. With overflow one slot goes to the "more" button.
pub fn fit_apps(count: usize, slot: f32, pad: f32, room: f32) -> usize {
    let slots = ((room - pad) / slot).floor().max(1.0) as usize;
    if count <= slots {
        count
    } else {
        slots.saturating_sub(1)
    }
}

/// Where a dragged thing belongs, given the centres of all things in order (its own included).
/// A neighbour gives way only once the pointer passes its centre.
pub fn drop_index(centres: &[f32], from: usize, x: f32) -> usize {
    let mut i = from;
    while i + 1 < centres.len() && x > centres[i + 1] {
        i += 1;
    }
    while i > 0 && x < centres[i - 1] {
        i -= 1;
    }
    i
}

/// Where a dragged piece of a row belongs. `row` holds the left edge and the width of each at rest, `at` says
/// which one is dragged and `left` where its left edge is now. A neighbour gives way as soon as the edge that
/// goes ahead passes its centre, wherever on the piece the pointer is.
pub fn make_way(row: &[(f32, f32)], at: usize, left: f32) -> usize {
    let centre = |i: usize| row[i].0 + row[i].1 / 2.0;
    let mut i = at;
    if left > row[at].0 {
        while i + 1 < row.len() && left + row[at].1 > centre(i + 1) {
            i += 1;
        }
    } else {
        while i > 0 && left < centre(i - 1) {
            i -= 1;
        }
    }
    i
}

/// What the home panel is made of, and how much of it fits on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    /// Height of the list under the tabs; 0 without tabs.
    pub list: f32,
    /// Rows of the calendar; 0 without one.
    pub weeks: usize,
    /// Height of such a row.
    pub week: f32,
    /// Lines for the plans of the day.
    pub agenda: usize,
}
impl Home {
    pub const LIST: f32 = 186.0;
    pub const WEEK: f32 = 40.0;
    const LIST_LEAST: f32 = 82.0;
    const WEEK_LEAST: f32 = 22.0;
    pub fn height(&self) -> f32 {
        let mut y = 80.0;
        if self.media {
            y += 126.0;
        }
        if self.timer {
            y += 62.0;
        }
        if self.list > 0.0 {
            y += 56.0 + self.list;
        }
        if self.weeks > 0 {
            y += 126.0 + self.weeks as f32 * self.week + self.agenda as f32 * 40.0;
        }
        y
    }
    /// The same panel in no more than `room`. The calendar is what was asked for when a whole month is open, so
    /// the rest makes room for it: first the list gets shorter, then the plans, then whole parts leave. The rows
    /// of the month only get closer when all of that is not enough.
    pub fn fit(mut self, room: f32) -> Home {
        let all = self;
        let over = |h: &Home| h.height() - room;
        if self.list > 0.0 && over(&self) > 0.0 {
            self.list = (self.list - over(&self)).max(Self::LIST_LEAST.min(self.list));
        }
        if self.weeks == 0 {
            return self;
        }
        for part in 0..4 {
            if over(&self) <= 0.0 {
                break;
            }
            match part {
                0 => self.agenda = self.agenda.min(1),
                1 => self.list = 0.0,
                2 => self.timer = false,
                _ => self.media = false,
            }
        }
        // What left may have made more room than was needed.
        while self.agenda < all.agenda && over(&Home { agenda: self.agenda + 1, ..self }) <= 0.0 {
            self.agenda += 1;
        }
        if over(&self) > 0.0 {
            self.week = (self.week - over(&self) / self.weeks as f32).max(Self::WEEK_LEAST);
        }
        self
    }
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from != to && from < v.len() && to < v.len() {
        let x = v.remove(from);
        v.insert(to, x);
    }
}

/// Where a window of that size goes when it is dropped at a point: around it, but never over the
/// edges of `work`, and no larger than that.
pub fn land(size: (f32, f32), at: (f32, f32), work: Rect) -> Rect {
    let (w, h) = (size.0.min(work.w), size.1.min(work.h));
    let within = |v: f32, a: f32, b: f32| v.clamp(a, b.max(a)).round();
    rect(within(at.0 - w / 2.0, work.x, work.right() - w), within(at.1 - h / 2.0, work.y, work.bottom() - h), w, h)
}

/// Tight bounding box `(x, y, w, h)` covering `boxes`, clamped to `0..w` and `0..h`.
/// Empty input yields `(0, 0, 1, 1)` so an input window stays tiny and never spans the screen.
pub fn input_bounds(boxes: &[(i32, i32, i32, i32, i32)], w: i32, h: i32) -> (i32, i32, i32, i32) {
    let (mw, mh) = (w.max(0), h.max(0));
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &(l, t, r, b, _) in boxes {
        let (l, t, r, b) = (l.clamp(0, mw), t.clamp(0, mh), r.clamp(0, mw), b.clamp(0, mh));
        if r > l && b > t {
            min_x = min_x.min(l);
            min_y = min_y.min(t);
            max_x = max_x.max(r);
            max_y = max_y.max(b);
        }
    }
    if min_x < max_x && min_y < max_y {
        (min_x, min_y, max_x - min_x, max_y - min_y)
    } else {
        (0, 0, 1, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_window_is_moved_and_pulled() {
        let (r, room, min) = (rect(100.0, 100.0, 400.0, 300.0), rect(10.0, 10.0, 980.0, 580.0), (300.0, 200.0));
        let to = |by, d| pulled(r, by, d, min, room);
        assert_eq!(to((0, 0), (50.0, -30.0)), rect(150.0, 70.0, 400.0, 300.0));
        assert_eq!(to((0, 0), (5000.0, -5000.0)), rect(590.0, 10.0, 400.0, 300.0), "it stays on the screen");
        assert_eq!(to((1, 1), (50.0, 40.0)), rect(100.0, 100.0, 450.0, 340.0));
        assert_eq!(to((-1, 0), (-50.0, 40.0)), rect(50.0, 100.0, 450.0, 300.0));
        assert_eq!(to((-1, -1), (5000.0, 5000.0)), rect(200.0, 200.0, 300.0, 200.0), "the other side stays where it is");
        assert_eq!(to((1, 1), (-5000.0, 5000.0)), rect(100.0, 100.0, 300.0, 490.0));
        assert_eq!((edges(r, 300.0, 250.0), edges(r, 103.0, 250.0), edges(r, 485.0, 385.0), edges(r, 300.0, 385.0)), ((0, 0), (-1, 0), (1, 1), (0, 0)));
    }
    #[test]
    fn a_dropped_window_stays_on_its_screen() {
        let work = rect(-1920.0, 360.0, 1920.0, 1040.0);
        assert_eq!(land((800.0, 600.0), (-960.0, 880.0), work), rect(-1360.0, 580.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1919.0, 361.0), work), rect(-1920.0, 360.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1.0, 1399.0), work), rect(-800.0, 800.0, 800.0, 600.0));
        assert_eq!(land((2560.0, 1400.0), (-5.0, 900.0), work), work);
    }
    fn it(k: char, w: f32) -> Item<char> {
        Item { kind: k, w }
    }
    fn even(p: &[Placed<char>]) -> bool {
        p.windows(2).all(|w| (w[1].x - w[0].x - w[0].w - 8.0).abs() < 1e-3)
    }
    #[test]
    fn the_row_is_centred_whatever_is_in_it() {
        for items in [vec![it('p', 230.0)], vec![it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)], vec![it('p', 200.0), it('a', 300.0)]] {
            let p = row(&items, 1920.0, 8.0);
            let last = p.last().unwrap();
            assert!(even(&p) && p.len() == items.len(), "{p:?}");
            assert!((p[0].x - (1920.0 - last.x - last.w)).abs() <= 1.0, "{p:?}");
        }
    }
    #[test]
    fn neighbours_step_back_from_the_one_that_grows() {
        let r = row(&[it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1200.0, 8.0);
        let p = grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0);
        assert!(even(&p) && p.len() == 3);
        assert_eq!(p[1].x + 200.0, r[1].x + 100.0, "it stays over the same place");
        // The one at the end grows outwards and nobody has to move.
        let p = grow(&r, 's', 300.0, 1.0, 1200.0, 8.0, 8.0);
        assert_eq!((p[0].x + p[0].w, p[1], p[2]), (r[0].x + r[0].w, r[1], r[2]));
    }
    #[test]
    fn what_grows_stays_on_the_screen() {
        let r = row(&[it('w', 100.0), it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 's', 400.0, 1.0, 1000.0, 8.0, 8.0);
        assert_eq!(p[0], Placed { kind: 's', x: 8.0, w: 400.0 });
        assert!(even(&p) && p.last().unwrap().x + p.last().unwrap().w <= 992.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "spa", "the outermost gives way");
    }
    #[test]
    fn overflow_keeps_room_for_more() {
        assert_eq!(fit_apps(5, 40.0, 10.0, 210.0), 5);
        assert_eq!(fit_apps(6, 40.0, 10.0, 210.0), 4);
        assert_eq!(fit_apps(3, 40.0, 10.0, 0.0), 0);
    }
    #[test]
    fn islands_give_way_to_the_edge_that_goes_ahead() {
        // A wide one between two small ones, at rest.
        let row = [(100.0, 80.0), (188.0, 400.0), (596.0, 80.0)];
        assert_eq!(make_way(&row, 1, 188.0), 1);
        assert_eq!((make_way(&row, 1, 235.0), make_way(&row, 1, 237.0)), (1, 2));
        assert_eq!((make_way(&row, 1, 141.0), make_way(&row, 1, 139.0)), (1, 0));
        // Once they have changed places it does not go back and forth.
        let after = [(100.0, 80.0), (188.0, 80.0), (276.0, 400.0)];
        assert_eq!(make_way(&after, 2, 237.0), 2);
        assert_eq!((make_way(&row, 0, 5000.0), make_way(&row, 2, -5000.0)), (2, 0));
    }
    #[test]
    fn a_whole_month_fits_on_every_screen() {
        let all = Home { media: true, timer: true, list: Home::LIST, weeks: 5, week: Home::WEEK, agenda: 1 };
        // 1080 lines at 150 %: too high for everything, which used to push the last weeks into each other.
        assert!(all.height() > 696.0);
        let h = all.fit(696.0);
        assert!(h.height() <= 696.0 && h.week == Home::WEEK, "{h:?}");
        assert_eq!(all.fit(2000.0), all);
        // One week needs no more than a shorter list.
        let week = Home { weeks: 1, ..all };
        let h = week.fit(696.0);
        assert!(h.media && h.timer && h.list > 150.0 && h.height() <= 696.0, "{h:?}");
        for weeks in 4..=6 {
            for agenda in 1..=4 {
                for room in [380.0, 415.0, 488.0, 516.0, 600.0, 696.0, 840.0, 1056.0] {
                    let h = Home { weeks, agenda, ..all }.fit(room);
                    assert!(h.height() <= room + 0.01 && h.week >= 22.0 && h.agenda >= 1, "{room}: {h:?}");
                }
            }
        }
        // A long day comes back once something else has left.
        assert!(Home { agenda: 3, ..all }.fit(700.0).agenda > 1);
    }
    #[test]
    fn neighbours_wait_for_the_pointer() {
        let c = [20.0, 60.0, 100.0, 140.0];
        assert_eq!(drop_index(&c, 1, 95.0), 1);
        assert_eq!(drop_index(&c, 1, 101.0), 2);
        assert_eq!(drop_index(&c, 1, 500.0), 3);
        assert_eq!(drop_index(&c, 3, 19.0), 0);
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 0, 2);
        assert_eq!(v, [2, 3, 1, 4]);
    }
    #[test]
    fn a_wide_panel_is_known_before_it_opens() {
        let r = row(&[Item { kind: 'a', w: 200.0 }, Item { kind: 'b', w: 250.0 }, Item { kind: 'c', w: 200.0 }], 1280.0, 8.0);
        assert!(!pushes_out(&r, 'b', 456.0, 0.5, 1280.0, 8.0, 8.0));
        assert!(pushes_out(&r, 'b', 900.0, 0.5, 1280.0, 8.0, 8.0));
    }
    #[test]
    fn input_bounds_tightly_wraps_active_regions() {
        assert_eq!(input_bounds(&[], 1920, 1080), (0, 0, 1, 1));
        assert_eq!(input_bounds(&[(500, 500, 500, 520, 0), (-50, -50, -10, -10, 0)], 1920, 1080), (0, 0, 1, 1));
        let bar_and_panel = [(400, 1020, 1520, 1080, 20), (760, 420, 1160, 1020, 24)];
        let b = input_bounds(&bar_and_panel, 1920, 1080);
        assert_eq!(b, (400, 420, 1120, 660));
        assert!(b.2 < 1920 && b.3 < 1080);
        assert_eq!(input_bounds(&[(-40, 1030, 2000, 1120, 18)], 1920, 1080), (0, 1030, 1920, 50));
    }
}
