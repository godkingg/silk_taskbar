//! Dates written with numbers or the name of a month: `15/3`, `15/3/2027`, `2027-03-15`, `15 tháng 3 năm 2027`, and only a month
//! or a year: `3/2027`, `March 2027`, `2027`.
use crate::date::Date;

/// What the language says about months.
pub struct Names {
    /// In small letters, with their numbers.
    pub months: Vec<(String, u8)>,
    /// `3/15` rather than `15/3`.
    pub month_first: bool,
}
impl Names {
    pub fn now() -> Names {
        Names { months: crate::i18n::month_names(), month_first: crate::i18n::month_first() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Day(Date),
    Month(i32, u8),
    /// A month of the year that is meant anyway.
    AnyMonth(u8),
    Year(i32),
}

/// Words between the parts of a date.
const BETWEEN: [&str; 4] = ["năm", "of", "de", "del"];

fn number(s: &str, longest: usize) -> Option<i32> {
    (!s.is_empty() && s.len() <= longest && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok())?
}
fn year(s: &str) -> Option<i32> {
    number(s, 4).filter(|y| (1900..2200).contains(y))
}
fn day(y: i32, m: i32, d: i32) -> Option<Date> {
    let t = Date { y, m: u8::try_from(m).ok()?, d: u8::try_from(d).ok()? };
    ((1..=12).contains(&t.m) && t.d >= 1 && t.d <= t.month_len()).then_some(t)
}
/// Without a year it is the next one, today included.
fn next(m: i32, d: i32, today: Date) -> Option<Date> {
    (today.y..today.y + 9).filter_map(|y| day(y, m, d)).find(|t| *t >= today)
}
/// `15`, `15.`, `15th`
fn day_number(s: &str) -> Option<i32> {
    let s = ["st", "nd", "rd", "th", "."].iter().find_map(|e| s.strip_suffix(e)).unwrap_or(s);
    number(s, 2).filter(|d| (1..=31).contains(d))
}

/// Everything in one word.
fn numbers(names: &Names, word: &str, today: Date) -> Option<When> {
    if let Some(y) = year(word) {
        return Some(When::Year(y));
    }
    let plain;
    let word = if word.contains(['年', '月']) {
        // 2027年3月15日
        plain = word.replace(['年', '月'], "/").replace('日', "");
        let t = plain.trim_end_matches('/');
        if let Some(m) = number(t, 2).filter(|m| word.ends_with('月') && (1..=12).contains(m)) {
            return Some(When::AnyMonth(m as u8));
        }
        t
    } else {
        word
    };
    let sep = word.chars().find(|c| matches!(c, '/' | '-' | '.'))?;
    let parts: Vec<&str> = word.split(sep).collect();
    let order = |a: i32, b: i32| if names.month_first { (a, b) } else { (b, a) };
    match parts[..] {
        [y, m, d] if year(y).is_some() => day(year(y)?, number(m, 2)?, number(d, 2)?).map(When::Day),
        [a, b, y] => {
            let y = if y.len() == 2 { 2000 + number(y, 2)? } else { year(y)? };
            let (m, d) = order(number(a, 2)?, number(b, 2)?);
            // Only one order may make sense.
            day(y, m, d).or_else(|| day(y, d, m)).map(When::Day)
        }
        [a, b] => {
            let month = |y: i32, m: &str| Some(When::Month(y, number(m, 2).filter(|m| (1..=12).contains(m))? as u8));
            match (year(a), year(b)) {
                (Some(y), None) => month(y, b),
                (None, Some(y)) => month(y, a),
                // "5-10" is from five to ten, and "12.50" a price.
                (None, None) if sep == '/' => {
                    let (m, d) = order(number(a, 2)?, number(b, 2)?);
                    next(m, d, today).map(When::Day)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// A date that begins at this word, and how many words it takes. The words are in small letters.
pub fn read(names: &Names, low: &[String], at: usize, today: Date) -> Option<(When, usize)> {
    let named = |i: usize| {
        let fits = |n: &str| {
            let len = n.split(' ').count();
            (i + len <= low.len() && n.split(' ').eq(low[i..i + len].iter().map(String::as_str))).then_some(len)
        };
        names.months.iter().filter_map(|(n, m)| Some((*m as i32, fits(n)?))).max_by_key(|x| x.1)
    };
    let word = |i: usize| low.get(i).map(String::as_str);
    let skip = |i: usize| i + word(i).is_some_and(|w| BETWEEN.contains(&w)) as usize;
    // A day in front, a day behind, or none.
    let front = word(at).and_then(day_number).and_then(|d| {
        let i = skip(at + 1);
        named(i).map(|(m, n)| (Some(d), m, i + n))
    });
    let found = front.or_else(|| {
        let (m, n) = named(at)?;
        let i = at + n;
        Some(match word(i).and_then(day_number) {
            Some(d) => (Some(d), m, i + 1),
            None => (None, m, i),
        })
    });
    let Some((d, m, end)) = found else {
        return Some((numbers(names, word(at)?, today)?, 1));
    };
    let y = word(skip(end)).and_then(year);
    let end = if y.is_some() { skip(end) + 1 } else { end };
    let when = match (d, y) {
        (Some(d), Some(y)) => When::Day(day(y, m, d)?),
        (Some(d), None) => When::Day(next(m, d, today)?),
        (None, Some(y)) => When::Month(y, m as u8),
        (None, None) => When::AnyMonth(m as u8),
    };
    Some((when, end - at))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_as_they_are_written() {
        let t = Date::new(2026, 12, 29);
        let months = |all: &str| all.split('|').enumerate().map(|(i, n)| (n.to_string(), i as u8 + 1)).collect::<Vec<_>>();
        let vi = (1..=12).map(|m| (format!("tháng {m}"), m)).collect();
        let vi = Names { months: vi, month_first: false };
        let en = Names { months: months("january|february|march|april|may|june|july|august|september|october|november|december"), month_first: true };
        let p = |n: &Names, s: &str| {
            let low: Vec<String> = s.split(' ').map(String::from).collect();
            read(n, &low, 0, t).filter(|r| r.1 == low.len()).map(|r| r.0)
        };
        let day = |y, m, d| Some(When::Day(Date::new(y, m, d)));
        for s in ["15/3/2027", "15/3/27", "15-3-2027", "15.03.2027", "2027-03-15", "2027/3/15", "15/3", "15 tháng 3", "15 tháng 3 2027", "15 tháng 3 năm 2027", "2027年3月15日", "3/15/2027"] {
            assert_eq!(p(&vi, s), day(2027, 3, 15), "{s}");
        }
        for s in ["3/15", "3/15/2027", "15/3/2027", "march 15", "15 march 2027", "march 15th 2027", "15 of march"] {
            assert_eq!(p(&en, s), day(2027, 3, 15), "{s}");
        }
        assert_eq!(p(&vi, "29/12"), day(2026, 12, 29), "today is not over");
        assert_eq!(p(&vi, "29/2"), day(2028, 2, 29), "the next year that has one");
        for s in ["3/2027", "2027-3", "03.2027", "tháng 3 2027", "tháng 3 năm 2027"] {
            assert_eq!(p(&vi, s), Some(When::Month(2027, 3)), "{s}");
        }
        assert_eq!(p(&vi, "tháng 11"), Some(When::AnyMonth(11)));
        assert_eq!(p(&vi, "2030"), Some(When::Year(2030)));
        for s in ["31/2/2027", "13/2027", "12.50", "5-10", "24/7/365", "15", "9999", "1/2/3/4", "/", "a/b", "0/0", ""] {
            assert_eq!(p(&vi, s), None, "{s}");
        }
    }
}
