//! CSV schedule import: Blueprint example, BOM, delimiter rules, and per-line errors.

use chrono::{NaiveDate, NaiveTime, Weekday};
use core::{import_csv, DayEntry, Days, TaskKind};

const HEADER: &str = "title,category,type,target,unit,due_time,weight,days";

const BLUEPRINT: &str = "title,category,type,target,unit,due_time,weight,days
Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun
Baca jurnal,Akademik,count,10,halaman,19:30,3,mon-sun
Rapikan meja,Rumah,check,,,21:00,1,mon-sun
Kerjakan tugas,Akademik,duration,45,menit,13:45,3,mon;thu";

fn time(h: u32, m: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).expect("valid time")
}

fn weekdays(days: &Days) -> Vec<Weekday> {
    days.0
        .iter()
        .filter_map(|entry| match entry {
            DayEntry::Weekday(day) => Some(*day),
            DayEntry::Date(_) => None,
        })
        .collect()
}

#[test]
fn blueprint_example_reads_four_rows() {
    let outcome = import_csv(BLUEPRINT);

    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
    assert_eq!(outcome.rows.len(), 4);

    let sport = &outcome.rows[0];
    assert_eq!(sport.title, "Olahraga");
    assert_eq!(sport.category, "Fisik");
    assert_eq!(sport.kind, TaskKind::Duration);
    assert_eq!(sport.target, 20);
    assert_eq!(sport.unit.as_deref(), Some("menit"));
    assert_eq!(sport.due_time, Some(time(6, 50)));
    assert_eq!(sport.weight, 2);

    let journal = &outcome.rows[1];
    assert_eq!(journal.title, "Baca jurnal");
    assert_eq!(journal.kind, TaskKind::Count);
    assert_eq!(journal.target, 10);
    assert_eq!(journal.unit.as_deref(), Some("halaman"));
    assert_eq!(journal.due_time, Some(time(19, 30)));
    assert_eq!(journal.weight, 3);

    let desk = &outcome.rows[2];
    assert_eq!(desk.title, "Rapikan meja");
    assert_eq!(desk.kind, TaskKind::Check);
    assert_eq!(desk.target, 0);
    assert_eq!(desk.unit, None);
    assert_eq!(desk.due_time, Some(time(21, 0)));
    assert_eq!(desk.weight, 1);

    let homework = &outcome.rows[3];
    assert_eq!(homework.title, "Kerjakan tugas");
    assert_eq!(homework.kind, TaskKind::Duration);
    assert_eq!(homework.target, 45);
    assert_eq!(homework.weight, 3);

    let week = homework.days.as_ref().expect("days present");
    assert_eq!(
        week.0,
        vec![
            DayEntry::Weekday(Weekday::Mon),
            DayEntry::Weekday(Weekday::Thu)
        ],
        "mon;thu stays two entries"
    );

    let every_day = sport.days.as_ref().expect("days present");
    assert_eq!(
        weekdays(every_day),
        vec![
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
            Weekday::Sat,
            Weekday::Sun,
        ],
        "mon-sun expands to a full week in order"
    );
}

#[test]
fn bom_and_crlf_do_not_break_the_header() {
    let with_bom = format!("\u{feff}{BLUEPRINT}");
    let crlf = BLUEPRINT.replace('\n', "\r\n");

    let bom_outcome = import_csv(&with_bom);
    let crlf_outcome = import_csv(&crlf);

    assert!(
        bom_outcome.errors.is_empty(),
        "BOM must not turn `title` into `\\u{{feff}}title`; errors: {:?}",
        bom_outcome.errors
    );
    assert_eq!(bom_outcome.rows, import_csv(BLUEPRINT).rows);
    assert!(
        crlf_outcome.errors.is_empty(),
        "errors: {:?}",
        crlf_outcome.errors
    );
    assert_eq!(crlf_outcome.rows, import_csv(BLUEPRINT).rows);
}

#[test]
fn semicolon_separated_file_is_a_file_error_on_line_one() {
    let text = "title;category;type;target;unit;due_time;weight;days\n\
                Olahraga;Fisik;duration;20;menit;06:50;2;mon-sun";

    let outcome = import_csv(text);

    assert!(outcome.rows.is_empty(), "rows: {:?}", outcome.rows);
    assert_eq!(outcome.errors.len(), 1);
    assert_eq!(outcome.errors[0].line, 1);
}

#[test]
fn quoted_comma_stays_one_value() {
    let text = format!("{HEADER}\n\"Baca, jurnal\",Akademik,count,10,halaman,19:30,3,mon;thu");

    let outcome = import_csv(&text);

    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
    assert_eq!(outcome.rows.len(), 1);
    assert_eq!(outcome.rows[0].title, "Baca, jurnal");
    let days = outcome.rows[0].days.as_ref().expect("days present");
    assert_eq!(days.0.len(), 2);
}

#[test]
fn unterminated_quote_reports_its_physical_line() {
    for terminator in ["\n", "\r\n"] {
        let text = format!(
            "{HEADER}{t}\
             \"Baca jurnal,Akademik,count,10,halaman,19:30,3,mon;thu{t}",
            t = terminator
        );

        let outcome = import_csv(&text);

        assert!(outcome.rows.is_empty(), "rows: {:?}", outcome.rows);
        let lines: Vec<u32> = outcome.errors.iter().map(|error| error.line).collect();
        assert_eq!(
            lines,
            vec![2],
            "terminator {terminator:?}: {:?}",
            outcome.errors
        );
    }
}

#[test]
fn every_bad_row_is_reported_with_its_physical_line() {
    let text = format!(
        "{HEADER}\n\
         Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun\n\
         Terlalu pendek,Rumah,check\n\
         X,Rumah,sprint,5,,,1,mon-sun\n\
         Y,Rumah,count,,,,1,mon-sun\n\
         Z,Rumah,check,,,21:00,0,mon-sun\n\
         W,Rumah,check,,,25:99,1,mon-sun\n\
         V,Rumah,count,sepuluh,halaman,19:30,1,mon-sun\n\
         U,Rumah,check,,,21:00,1,funday\n\
         ,Rumah,check,,,21:00,1,mon-sun\n\
         T,Rumah,check,,,21:00,dua,mon-sun"
    );

    let outcome = import_csv(&text);

    assert_eq!(outcome.rows.len(), 1, "only line 2 is valid");
    let lines: Vec<u32> = outcome.errors.iter().map(|error| error.line).collect();
    assert_eq!(
        lines,
        vec![3, 4, 5, 6, 7, 8, 9, 10, 11],
        "errors: {:?}",
        outcome.errors
    );
    assert!(outcome.errors.iter().all(|error| !error.message.is_empty()));
}

#[test]
fn empty_input_is_a_file_error() {
    for text in ["", "\u{feff}", "\n\n"] {
        let outcome = import_csv(text);
        assert!(outcome.rows.is_empty());
        assert_eq!(outcome.errors.len(), 1, "input {:?}", text);
        assert_eq!(outcome.errors[0].line, 1);
    }
}

#[test]
fn missing_required_column_is_a_file_error() {
    let text = "title,category,type,unit,due_time,weight,days\n\
                Olahraga,Fisik,duration,menit,06:50,2,mon-sun";

    let outcome = import_csv(text);

    assert!(outcome.rows.is_empty());
    assert_eq!(outcome.errors.len(), 1);
    assert_eq!(outcome.errors[0].line, 1);
}

#[test]
fn duplicate_header_column_is_a_file_error() {
    let text = "title,category,type,target,weight,weight,days\n\
                Olahraga,Fisik,duration,20,2,3,mon-sun";

    let outcome = import_csv(text);

    assert!(outcome.rows.is_empty());
    assert_eq!(outcome.errors.len(), 1);
    assert_eq!(outcome.errors[0].line, 1);
}

#[test]
fn header_is_case_and_space_tolerant_and_ignores_unknown_columns() {
    let text = " Title ,CATEGORY,Type,target,unit,due_time,weight,days,notes\n\
                Baca jurnal,Akademik,Count,10,halaman,19:30,3,mon;thu,catatan bebas";

    let outcome = import_csv(text);

    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
    assert_eq!(outcome.rows.len(), 1);
    assert_eq!(outcome.rows[0].title, "Baca jurnal");
    assert_eq!(outcome.rows[0].unit.as_deref(), Some("halaman"));
    let days = outcome.rows[0].days.as_ref().expect("days present");
    assert_eq!(days.0.len(), 2);
}

#[test]
fn days_accepts_range_single_date_mixed_list_and_empty() {
    let text = "title,category,type,target,days\n\
                A,Kategori,check,,2026-01-05\n\
                B,Kategori,check,,mon-fri\n\
                C,Kategori,check,,mon;2026-01-05\n\
                D,Kategori,check,,\n\
                E,Kategori,check,,2026-01-05;thu";

    let outcome = import_csv(text);

    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
    assert_eq!(outcome.rows.len(), 5);

    assert_eq!(
        outcome.rows[0].days.as_ref().expect("days").0,
        vec![DayEntry::Date(
            NaiveDate::from_ymd_opt(2026, 1, 5).expect("date")
        )]
    );
    assert_eq!(
        weekdays(outcome.rows[1].days.as_ref().expect("days")),
        vec![
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri
        ]
    );
    assert_eq!(
        outcome.rows[2].days.as_ref().expect("days").0,
        vec![
            DayEntry::Weekday(Weekday::Mon),
            DayEntry::Date(NaiveDate::from_ymd_opt(2026, 1, 5).expect("date")),
        ]
    );
    assert_eq!(outcome.rows[3].days, None);
    assert_eq!(
        outcome.rows[4].days.as_ref().expect("days").0,
        vec![
            DayEntry::Date(NaiveDate::from_ymd_opt(2026, 1, 5).expect("date")),
            DayEntry::Weekday(Weekday::Thu),
        ]
    );
}

#[test]
fn missing_days_column_is_not_an_error() {
    let text = "title,category,type,target\nF,Kategori,check,";

    let outcome = import_csv(text);

    assert!(outcome.errors.is_empty(), "errors: {:?}", outcome.errors);
    assert_eq!(outcome.rows.len(), 1);
    assert_eq!(outcome.rows[0].days, None);
    assert_eq!(outcome.rows[0].weight, 1);
}

#[test]
fn garbage_input_never_panics() {
    for text in [
        "title",
        "\"\"\"\"",
        ",,,\n,,,",
        "title,category,type,target,\nOlahraga,Fisik,duration,20,",
        "a,b\n\"unclosed",
        "\u{feff}\u{feff}title,category,type,target",
    ] {
        let outcome = import_csv(text);
        // The only contract here: it returns instead of panicking.
        let _ = outcome.rows.len() + outcome.errors.len();
    }
}

#[test]
fn crlf_bad_row_reports_its_physical_line() {
    let text = format!(
        "{HEADER}\r\n\
         Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun\r\n\
         X,Rumah,sprint,5,,,1,mon-sun\r\n"
    );

    let outcome = import_csv(&text);

    assert_eq!(outcome.rows.len(), 1, "only line 2 is valid");
    let lines: Vec<u32> = outcome.errors.iter().map(|error| error.line).collect();
    assert_eq!(lines, vec![3], "errors: {:?}", outcome.errors);
}

#[test]
fn blank_lines_before_a_bad_row_are_counted() {
    // Header = 1, valid row = 2, two blank lines = 3 and 4, bad row = 5.
    for terminator in ["\n", "\r\n"] {
        let text = format!(
            "{HEADER}{t}\
             Olahraga,Fisik,duration,20,menit,06:50,2,mon-sun{t}\
             {t}\
             {t}\
             X,Rumah,sprint,5,,,1,mon-sun{t}",
            t = terminator
        );

        let outcome = import_csv(&text);

        assert_eq!(outcome.rows.len(), 1, "terminator {terminator:?}");
        let lines: Vec<u32> = outcome.errors.iter().map(|error| error.line).collect();
        assert_eq!(
            lines,
            vec![5],
            "terminator {terminator:?}: {:?}",
            outcome.errors
        );
    }
}

#[test]
fn blueprint_crlf_with_a_bad_last_row_reports_line_six() {
    let text = format!(
        "{}\r\nX,Rumah,sprint,5,,,1,mon-sun\r\n",
        BLUEPRINT.replace('\n', "\r\n")
    );

    let outcome = import_csv(&text);

    assert_eq!(outcome.rows.len(), 4, "errors: {:?}", outcome.errors);
    let lines: Vec<u32> = outcome.errors.iter().map(|error| error.line).collect();
    assert_eq!(lines, vec![6], "errors: {:?}", outcome.errors);
}

#[test]
fn bad_row_after_a_multiline_quoted_value_keeps_the_physical_line() {
    // Header = 1, the quoted value spans lines 2-3, so the bad row is line 4.
    let text = format!(
        "{HEADER}\r\n\
         \"Baca\r\njurnal\",Akademik,count,10,halaman,19:30,3,mon;thu\r\n\
         X,Rumah,sprint,5,,,1,mon-sun\r\n"
    );

    let outcome = import_csv(&text);

    assert_eq!(outcome.rows.len(), 1, "errors: {:?}", outcome.errors);
    assert_eq!(outcome.rows[0].title, "Baca\r\njurnal");
    let lines: Vec<u32> = outcome.errors.iter().map(|error| error.line).collect();
    assert_eq!(lines, vec![4], "errors: {:?}", outcome.errors);
}

#[test]
fn duration_target_must_be_filled_and_positive() {
    let text = format!(
        "{HEADER}\n\
         A,Rumah,duration,,,,1,mon-sun\n\
         B,Rumah,duration,0,menit,,1,mon-sun\n"
    );

    let outcome = import_csv(&text);

    assert!(outcome.rows.is_empty(), "rows: {:?}", outcome.rows);
    let lines: Vec<u32> = outcome.errors.iter().map(|error| error.line).collect();
    assert_eq!(lines, vec![2, 3], "errors: {:?}", outcome.errors);
}
