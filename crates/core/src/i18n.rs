//! English is the source language; the key is the English text itself.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// Which language the interface speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spoken {
    En,
    Pl,
    Zh,
}

static SPOKEN: AtomicU8 = AtomicU8::new(0);

pub fn set_spoken(s: Spoken) {
    SPOKEN.store(
        match s {
            Spoken::En => 0,
            Spoken::Pl => 1,
            Spoken::Zh => 2,
        },
        Ordering::Relaxed,
    );
}
pub fn spoken() -> Spoken {
    match SPOKEN.load(Ordering::Relaxed) {
        1 => Spoken::Pl,
        2 => Spoken::Zh,
        _ => Spoken::En,
    }
}
pub fn set_polish(on: bool) {
    set_spoken(if on { Spoken::Pl } else { Spoken::En });
}
pub fn polish() -> bool {
    spoken() == Spoken::Pl
}
pub fn chinese() -> bool {
    spoken() == Spoken::Zh
}

fn table() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("pl.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}
fn table_zh() -> &'static HashMap<&'static str, &'static str> {
    static T: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    T.get_or_init(|| include_str!("zh.txt").lines().filter_map(|l| l.split_once(" = ")).collect())
}

pub fn tr(en: &'static str) -> &'static str {
    match spoken() {
        Spoken::En => en,
        Spoken::Pl => table().get(en).copied().unwrap_or(en),
        Spoken::Zh => table_zh().get(en).copied().unwrap_or(en),
    }
}
pub fn known(en: &str) -> bool {
    table().contains_key(en) || table_zh().contains_key(en)
}

/// `5 min` → `in 5 min` / `5 分钟后`.
pub fn in_minutes(min: i64) -> String {
    if chinese() {
        format!("{min} 分钟后")
    } else {
        format!("{} {min} min", tr("in"))
    }
}
/// `2h` → `resets in 2h` / `2h 后重置`.
pub fn resets_in(left: i64) -> String {
    if chinese() {
        format!("{} 后重置", crate::date::span(left))
    } else {
        format!("{} {}", tr("resets in"), crate::date::span(left))
    }
}
/// `2h` → `2h left` / `可用 2h`.
pub fn time_left(secs: i64) -> String {
    if chinese() {
        format!("可用 {}", crate::date::span(secs))
    } else {
        format!("{} {}", crate::date::span(secs), tr("left"))
    }
}

/// `n` of something, with Polish plural forms: `plural(5, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"])`.
/// Chinese has no plural forms: the word comes from the Chinese table under `one`.
pub fn plural(n: u64, one: &str, many: &str, pl: [&str; 3]) -> String {
    if chinese() {
        let word = table_zh().get(one).copied().unwrap_or(one);
        return format!("{n} {word}");
    }
    let word = if polish() {
        match (n, n % 10, n % 100) {
            (1, ..) => pl[0],
            (_, 2..=4, t) if !(12..=14).contains(&t) => pl[1],
            _ => pl[2],
        }
    } else if n == 1 {
        one
    } else {
        many
    };
    format!("{n} {word}")
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const MONTHS_PL: [&str; 12] = ["stycznia", "lutego", "marca", "kwietnia", "maja", "czerwca", "lipca", "sierpnia", "września", "października", "listopada", "grudnia"];
const MONTHS_PL_NOM: [&str; 12] = ["Styczeń", "Luty", "Marzec", "Kwiecień", "Maj", "Czerwiec", "Lipiec", "Sierpień", "Wrzesień", "Październik", "Listopad", "Grudzień"];
const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const DAYS_PL: [&str; 7] = ["poniedziałek", "wtorek", "środa", "czwartek", "piątek", "sobota", "niedziela"];
const SHORT_PL: [&str; 7] = ["pon.", "wt.", "śr.", "czw.", "pt.", "sob.", "niedz."];
const MONTHS_ZH: [&str; 12] = ["1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月"];
const DAYS_ZH: [&str; 7] = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];
const SHORT_ZH: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];

pub fn weekday(w: usize) -> &'static str {
    if chinese() {
        DAYS_ZH[w % 7]
    } else if polish() {
        DAYS_PL[w % 7]
    } else {
        DAYS[w % 7]
    }
}
pub fn weekday_short(w: usize) -> &'static str {
    if chinese() {
        SHORT_ZH[w % 7]
    } else if polish() {
        SHORT_PL[w % 7]
    } else {
        &DAYS[w % 7][..3]
    }
}
pub fn month(m: u8) -> &'static str {
    let i = (m.max(1) as usize - 1) % 12;
    if chinese() {
        MONTHS_ZH[i]
    } else if polish() {
        MONTHS_PL_NOM[i]
    } else {
        MONTHS[i]
    }
}
/// Polish names of days are written small, but not at the beginning of a line.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}
/// `Thursday, December 24` / `czwartek, 24 grudnia` / `12月24日 星期四`.
pub fn long_date(d: crate::date::Date) -> String {
    let i = (d.m.max(1) as usize - 1) % 12;
    if chinese() {
        format!("{} {}日 {}", MONTHS_ZH[i], d.d, weekday(d.weekday()))
    } else if polish() {
        format!("{}, {} {}", weekday(d.weekday()), d.d, MONTHS_PL[i])
    } else {
        format!("{}, {} {}", weekday(d.weekday()), MONTHS[i], d.d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plurals_and_dates() {
        let p = ["plik", "pliki", "plików"];
        let f = |n| plural(n, "file", "files", p);
        assert_eq!((f(1), f(2)), ("1 file".into(), "2 files".into()));
        set_polish(true);
        assert_eq!((0..7).map(|d| capital(weekday(d))).collect::<String>(), "PoniedziałekWtorekŚrodaCzwartekPiątekSobotaNiedziela");
        assert_eq!([f(1), f(3), f(5), f(12), f(22)], ["1 plik", "3 pliki", "5 plików", "12 plików", "22 pliki"].map(String::from));
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "czwartek, 24 grudnia");
        set_polish(false);
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "Thursday, December 24");
        set_spoken(Spoken::Zh);
        assert_eq!(tr("Settings"), "设置");
        assert_eq!(plural(3, "file", "files", ["plik", "pliki", "plików"]), "3 个文件");
        assert_eq!(weekday(3), "星期四");
        assert_eq!(weekday_short(3), "周四");
        assert_eq!(month(12), "12月");
        assert_eq!(long_date(crate::date::Date::new(2026, 12, 24)), "12月 24日 星期四");
        set_spoken(Spoken::En);
    }
}
