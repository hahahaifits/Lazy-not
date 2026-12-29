//! Canonical `days` text: the single spelling the database keeps for a parsed `Days`.

use chrono::{NaiveDate, Weekday};
use core::{import_csv, DayEntry, Days};

const HEADER: &str = "title,category,type,target,unit,due_time,weight,days";

fn weekdays(days: &[Weekday]) -> Days {
    Days(days.iter().copied().map(DayEntry::Weekday).collect())
}

fn date_days(year: i32, month: u32, day: u32) -> Days {
    Days(vec![DayEntry::Date(
        NaiveDate::from_ymd_opt(year, month, day).expect("fixture date is valid"),
    )])
}

/// Parses one row whose `days` cell is `text`.
fn parse_days_cell(text: &str) -> Option<Days> {
    let csv = format!("{HEADER}\nBaca jurnal,Akademik,check,,,,1,{text}");
    let outcome = import_csv(&csv);
    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
    assert_eq!(outcome.rows.len(), 1, "one row for `{text}`");
    outcome.rows[0].days.clone()
}

#[test]
fn a_week_renders_as_three_letter_lowercase_days() {
    let week = weekdays(&[
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ]);

    assert_eq!(week.to_string(), "mon;tue;wed;thu;fri;sat;sun");
}

#[test]
fn a_single_date_renders_as_iso_text() {
    assert_eq!(date_days(2026, 12, 29).to_string(), "2026-12-29");
}

#[test]
fn a_mixed_list_renders_in_order_joined_by_semicolons() {
    let mixed = Days(vec![
        DayEntry::Weekday(Weekday::Mon),
        DayEntry::Weekday(Weekday::Thu),
        DayEntry::Date(NaiveDate::from_ymd_opt(2027, 1, 2).expect("fixture date is valid")),
    ]);

    assert_eq!(mixed.to_string(), "mon;thu;2027-01-02");
}

#[test]
fn rendered_text_parses_back_to_the_same_days() {
    for days in [
        weekdays(&[
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
            Weekday::Sat,
            Weekday::Sun,
        ]),
        weekdays(&[Weekday::Mon, Weekday::Thu]),
        date_days(2026, 12, 29),
    ] {
        let text = days.to_string();
        assert_eq!(parse_days_cell(&text), Some(days), "text was `{text}`");
    }
}

#[test]
fn a_name_is_parsed_from_the_same_vocabulary_it_is_rendered_with() {
    for weekday in [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ] {
        let text = weekdays(&[weekday]).to_string();
        assert_eq!(
            parse_days_cell(&text),
            Some(weekdays(&[weekday])),
            "text was `{text}`"
        );
    }
}

#[test]
fn a_range_and_the_list_it_expands_to_render_the_same_text() {
    let range = parse_days_cell("mon-sun").expect("a range parses");
    let list = parse_days_cell("mon;tue;wed;thu;fri;sat;sun").expect("a list parses");

    assert_eq!(range.to_string(), list.to_string());
}

#[test]
fn an_empty_days_value_renders_as_the_empty_string() {
    assert_eq!(Days(Vec::new()).to_string(), "");

    // The database stores that empty text for a row without `days`, and reading it back gives
    // `None` again: the empty spelling is not a value of its own.
    assert_eq!(parse_days_cell(""), None);
}
