//! Placeholder filling for Templates and patterns (Obsidian core "Templates" syntax).
//!
//! Supported placeholders:
//! - `{{date}}` → `YYYY-MM-DD`, `{{time}}` → `HH:mm`
//! - `{{date:FORMAT}}`, `{{time:FORMAT}}` → Moment.js-style FORMAT (see [`format_moment`])
//! - `{{title}}` → stem of the note being created (Templates only)
//! - `{{capture}}` → the Capture text (Templates only; substituted LAST so placeholders typed
//!   inside the Capture are never expanded)
//!
//! Unknown placeholders (e.g. Templater `<% %>` or `{{foo}}`) are left untouched.
//! Placeholder names are case-insensitive and may contain surrounding whitespace (`{{ date }}`).

use chrono::{Datelike, NaiveDateTime, Timelike};

pub struct RenderContext<'a> {
    pub now: NaiveDateTime,
    /// Note stem used for `{{title}}`.
    pub title: &'a str,
    /// Text for `{{capture}}`; `None` leaves `{{capture}}` untouched.
    pub capture: Option<&'a str>,
}

/// Fills a Template.
pub fn render(template: &str, ctx: &RenderContext) -> String {
    // A single left-to-right pass whose output is never rescanned: text inserted for
    // `{{capture}}` (or `{{title}}`) can't be expanded again, which is what "substituted last"
    // guarantees.
    fill(template, |p| match p {
        Placeholder::Title => Some(ctx.title.to_string()),
        Placeholder::Capture => ctx.capture.map(str::to_string),
        other => fill_date_time(other, ctx.now),
    })
}

/// Fills a Path Pattern / filename pattern / condition value: only date/time placeholders.
pub fn render_pattern(pattern: &str, now: NaiveDateTime) -> String {
    fill(pattern, |p| fill_date_time(p, now))
}

/// True if the Template contains a `{{capture}}` placeholder.
pub fn has_capture_placeholder(template: &str) -> bool {
    let mut found = false;
    fill(template, |p| {
        found |= p == Placeholder::Capture;
        None
    });
    found
}

/// Formats `now` with a Moment.js-style format string. Supported tokens:
/// `YYYY YY MMMM MMM MM M DD D Do dddd ddd HH H hh h mm m ss s A a ww w`, and `[literal]`
/// escapes. Everything else is copied verbatim.
///
/// `ww`/`w` are ISO week numbers (Monday-based; week 1 contains the first Thursday).
pub fn format_moment(format: &str, now: NaiveDateTime) -> String {
    // Longest tokens first so e.g. `MMMM` wins over `MM`.
    const TOKENS: [&str; 23] = [
        "YYYY", "YY", "MMMM", "MMM", "MM", "M", "DD", "Do", "D", "dddd", "ddd", "HH", "H", "hh",
        "h", "mm", "m", "ss", "s", "A", "a", "ww", "w",
    ];

    let mut out = String::with_capacity(format.len() + 8);
    let mut rest = format;
    while let Some(c) = rest.chars().next() {
        if c == '['
            && let Some(end) = rest.find(']')
        {
            out.push_str(&rest[1..end]);
            rest = &rest[end + 1..];
            continue;
        }
        if let Some(token) = TOKENS.iter().find(|t| rest.starts_with(**t)) {
            out.push_str(&format_token(token, now));
            rest = &rest[token.len()..];
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

fn format_token(token: &str, now: NaiveDateTime) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    const WEEKDAYS: [&str; 7] = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ];

    let month = MONTHS[now.month0() as usize];
    let weekday = WEEKDAYS[now.weekday().num_days_from_monday() as usize];
    let hour12 = match now.hour() % 12 {
        0 => 12,
        h => h,
    };
    let pm = now.hour() >= 12;

    match token {
        "YYYY" => format!("{:04}", now.year()),
        "YY" => format!("{:02}", now.year().rem_euclid(100)),
        "MMMM" => month.to_string(),
        "MMM" => month[..3].to_string(),
        "MM" => format!("{:02}", now.month()),
        "M" => now.month().to_string(),
        "DD" => format!("{:02}", now.day()),
        "Do" => format!("{}{}", now.day(), ordinal_suffix(now.day())),
        "D" => now.day().to_string(),
        "dddd" => weekday.to_string(),
        "ddd" => weekday[..3].to_string(),
        "HH" => format!("{:02}", now.hour()),
        "H" => now.hour().to_string(),
        "hh" => format!("{hour12:02}"),
        "h" => hour12.to_string(),
        "mm" => format!("{:02}", now.minute()),
        "m" => now.minute().to_string(),
        "ss" => format!("{:02}", now.second()),
        "s" => now.second().to_string(),
        "A" => if pm { "PM" } else { "AM" }.to_string(),
        "a" => if pm { "pm" } else { "am" }.to_string(),
        "ww" => format!("{:02}", now.iso_week().week()),
        "w" => now.iso_week().week().to_string(),
        other => other.to_string(),
    }
}

fn ordinal_suffix(day: u32) -> &'static str {
    match (day % 10, day % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    }
}

const DEFAULT_DATE_FORMAT: &str = "YYYY-MM-DD";
const DEFAULT_TIME_FORMAT: &str = "HH:mm";

/// A recognised placeholder. Anything else (`{{foo}}`, `{{title:x}}`) is unknown.
#[derive(Debug, PartialEq)]
enum Placeholder<'a> {
    Date(Option<&'a str>),
    Time(Option<&'a str>),
    Title,
    Capture,
}

/// An empty format (`{{date:}}`) means the default format.
fn fill_date_time(placeholder: Placeholder, now: NaiveDateTime) -> Option<String> {
    let (format, default) = match placeholder {
        Placeholder::Date(format) => (format, DEFAULT_DATE_FORMAT),
        Placeholder::Time(format) => (format, DEFAULT_TIME_FORMAT),
        Placeholder::Title | Placeholder::Capture => return None,
    };
    let format = format.filter(|f| !f.is_empty()).unwrap_or(default);
    Some(format_moment(format, now))
}

/// Parses the text between `{{` and `}}`.
fn parse_placeholder(inner: &str) -> Option<Placeholder<'_>> {
    let (name, format) = match inner.split_once(':') {
        Some((name, format)) => (name.trim(), Some(format.trim())),
        None => (inner.trim(), None),
    };
    let is = |expected: &str| name.eq_ignore_ascii_case(expected);
    match format {
        _ if is("date") => Some(Placeholder::Date(format)),
        _ if is("time") => Some(Placeholder::Time(format)),
        None if is("title") => Some(Placeholder::Title),
        None if is("capture") => Some(Placeholder::Capture),
        _ => None,
    }
}

/// Scans `text` once for `{{...}}` placeholders and replaces each one for which `replace`
/// returns `Some`. Unknown placeholders, or ones `replace` declines, are copied verbatim.
fn fill(text: &str, mut replace: impl FnMut(Placeholder) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("{{") {
        let Some(close_rel) = rest[open + 2..].find("}}") else {
            break;
        };
        let close = open + 2 + close_rel;
        // With stray braces (`{{ {{date}}`) the placeholder starts at the last `{{`.
        let start = rest[..close].rfind("{{").unwrap_or(open);
        let inner = &rest[start + 2..close];
        out.push_str(&rest[..start]);
        match parse_placeholder(inner).and_then(&mut replace) {
            Some(value) => out.push_str(&value),
            None => out.push_str(&rest[start..close + 2]),
        }
        rest = &rest[close + 2..];
    }
    out.push_str(rest);
    out
}
