//! Placeholder filling for Templates and patterns.

mod common;

use common::{at, now};
use qc_core::template::{
    RenderContext, format_moment, has_capture_placeholder, render, render_pattern,
};

fn ctx<'a>(title: &'a str, capture: Option<&'a str>) -> RenderContext<'a> {
    RenderContext {
        now: now(),
        title,
        capture,
    }
}

// ---- format_moment ---------------------------------------------------------------------

#[test]
fn formats_year_month_day_tokens() {
    assert_eq!(format_moment("YYYY-MM-DD", now()), "2026-11-27");
    assert_eq!(format_moment("YY", now()), "26");
    assert_eq!(format_moment("D.M.YYYY", at(2026, 3, 5, 0, 0)), "5.3.2026");
    assert_eq!(format_moment("DD.MM.", at(2026, 3, 5, 0, 0)), "05.03.");
}

#[test]
fn formats_month_and_weekday_names() {
    assert_eq!(format_moment("MMMM MMM", now()), "November Nov");
    assert_eq!(format_moment("dddd ddd", now()), "Friday Fri");
}

#[test]
fn formats_ordinal_day() {
    let day = |d| format_moment("Do", at(2026, 1, d, 0, 0));
    assert_eq!(day(1), "1st");
    assert_eq!(day(2), "2nd");
    assert_eq!(day(3), "3rd");
    assert_eq!(day(4), "4th");
    assert_eq!(day(11), "11th");
    assert_eq!(day(12), "12th");
    assert_eq!(day(13), "13th");
    assert_eq!(day(21), "21st");
    assert_eq!(day(22), "22nd");
    assert_eq!(day(23), "23rd");
    assert_eq!(day(31), "31st");
}

#[test]
fn formats_time_tokens() {
    assert_eq!(format_moment("HH:mm", now()), "19:12");
    assert_eq!(format_moment("HHmm", now()), "1912");
    assert_eq!(format_moment("hh:mm A", now()), "07:12 PM");
    assert_eq!(format_moment("h:m a", at(2026, 1, 1, 9, 5)), "9:5 am");
    assert_eq!(format_moment("H", at(2026, 1, 1, 9, 5)), "9");
    assert_eq!(format_moment("h a", at(2026, 1, 1, 0, 0)), "12 am");
    assert_eq!(format_moment("h A", at(2026, 1, 1, 12, 0)), "12 PM");
    let with_seconds = chrono::NaiveDate::from_ymd_opt(2026, 1, 1)
        .unwrap()
        .and_hms_opt(9, 5, 7)
        .unwrap();
    assert_eq!(format_moment("ss s", with_seconds), "07 7");
}

#[test]
fn formats_iso_week_tokens() {
    // 2026-11-27 is in ISO week 48; 2026-01-01 (a Thursday) is in ISO week 1.
    assert_eq!(format_moment("ww w", now()), "48 48");
    assert_eq!(format_moment("ww", at(2026, 1, 1, 0, 0)), "01");
    assert_eq!(format_moment("w", at(2026, 1, 1, 0, 0)), "1");
}

#[test]
fn bracketed_text_is_copied_literally() {
    assert_eq!(
        format_moment("[Week] ww [of] YYYY", now()),
        "Week 48 of 2026"
    );
    assert_eq!(format_moment("[YYYY-MM-DD]", now()), "YYYY-MM-DD");
}

#[test]
fn unknown_characters_are_copied_verbatim() {
    assert_eq!(format_moment("YYYY/MM/DD - Q x", now()), "2026/11/27 - Q x");
    assert_eq!(format_moment("YYYY [nTt", now()), "2026 [nTt");
}

// ---- render_pattern --------------------------------------------------------------------

#[test]
fn pattern_fills_date_and_time_defaults() {
    assert_eq!(
        render_pattern("{{date:}} {{time: }}", now()),
        "2026-11-27 19:12"
    );
    assert_eq!(
        render_pattern("Daily/{{date}}.md", now()),
        "Daily/2026-11-27.md"
    );
    assert_eq!(render_pattern("{{time}}", now()), "19:12");
}

#[test]
fn pattern_fills_custom_formats() {
    assert_eq!(
        render_pattern("{{date:YYYY-MM-DD HHmm}}", now()),
        "2026-11-27 1912"
    );
    assert_eq!(render_pattern("{{time:HH-mm}}", now()), "19-12");
    assert_eq!(
        render_pattern("Journal/{{date:YYYY}}/{{date:MM-MMMM}}", now()),
        "Journal/2026/11-November"
    );
}

#[test]
fn placeholders_are_case_insensitive_and_tolerate_whitespace() {
    assert_eq!(render_pattern("{{ date }}", now()), "2026-11-27");
    assert_eq!(render_pattern("{{DATE}}", now()), "2026-11-27");
    assert_eq!(render_pattern("{{ Date : YYYY }}", now()), "2026");
    assert_eq!(render_pattern("{{Time}}", now()), "19:12");
}

#[test]
fn pattern_leaves_title_capture_and_unknown_placeholders_untouched() {
    assert_eq!(
        render_pattern("{{title}} {{capture}} {{foo}} <% tp.date.now() %>", now()),
        "{{title}} {{capture}} {{foo}} <% tp.date.now() %>"
    );
}

#[test]
fn stray_braces_do_not_confuse_the_scanner() {
    assert_eq!(render_pattern("{{ {{date}}", now()), "{{ 2026-11-27");
    assert_eq!(render_pattern("{{date", now()), "{{date");
    assert_eq!(render_pattern("}} {{date}} }}", now()), "}} 2026-11-27 }}");
}

// ---- render ----------------------------------------------------------------------------

#[test]
fn render_fills_title_date_and_capture() {
    let template = "---\ncreated: \"{{date}}\"\n---\n# {{title}}\n\n{{capture}}\n";
    assert_eq!(
        render(template, &ctx("2026-11-27 1912", Some("Hello"))),
        "---\ncreated: \"2026-11-27\"\n---\n# 2026-11-27 1912\n\nHello\n"
    );
}

#[test]
fn render_never_expands_placeholders_typed_in_the_capture() {
    assert_eq!(
        render(
            "{{capture}}",
            &ctx("t", Some("Remind me: {{date}} and {{title}}"))
        ),
        "Remind me: {{date}} and {{title}}"
    );
}

#[test]
fn render_without_capture_leaves_capture_placeholder() {
    assert_eq!(
        render("{{ title }}: {{capture}}", &ctx("Note", None)),
        "Note: {{capture}}"
    );
}

#[test]
fn render_leaves_unknown_placeholders_untouched() {
    assert_eq!(
        render("{{foo}} <% tp.file.title %> {{date}}", &ctx("t", Some("c"))),
        "{{foo}} <% tp.file.title %> 2026-11-27"
    );
}

#[test]
fn render_fills_every_occurrence() {
    assert_eq!(render("{{title}}/{{TITLE}}", &ctx("A", None)), "A/A");
}

// ---- has_capture_placeholder -----------------------------------------------------------

#[test]
fn detects_capture_placeholder() {
    assert!(has_capture_placeholder("---\n---\n{{capture}}\n"));
    assert!(has_capture_placeholder("{{ Capture }}"));
    assert!(!has_capture_placeholder("# {{title}}\n{{date}}"));
    assert!(!has_capture_placeholder("{capture}"));
}
