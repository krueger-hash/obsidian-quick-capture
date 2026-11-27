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

use chrono::NaiveDateTime;

pub struct RenderContext<'a> {
    pub now: NaiveDateTime,
    /// Note stem used for `{{title}}`.
    pub title: &'a str,
    /// Text for `{{capture}}`; `None` leaves `{{capture}}` untouched.
    pub capture: Option<&'a str>,
}

/// Fills a Template.
pub fn render(template: &str, ctx: &RenderContext) -> String {
    let _ = (template, ctx);
    todo!()
}

/// Fills a Path Pattern / filename pattern / condition value: only date/time placeholders.
pub fn render_pattern(pattern: &str, now: NaiveDateTime) -> String {
    let _ = (pattern, now);
    todo!()
}

/// True if the Template contains a `{{capture}}` placeholder.
pub fn has_capture_placeholder(template: &str) -> bool {
    let _ = template;
    todo!()
}

/// Formats `now` with a Moment.js-style format string. Supported tokens:
/// `YYYY YY MMMM MMM MM M DD D Do dddd ddd HH H hh h mm m ss s A a ww w`, and `[literal]`
/// escapes. Everything else is copied verbatim.
pub fn format_moment(format: &str, now: NaiveDateTime) -> String {
    let _ = (format, now);
    todo!()
}
