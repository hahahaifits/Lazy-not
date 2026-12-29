//! CSV schedule import: parse Blueprint-style schedule text into typed rows.
//!
//! The parser accepts text only: no file I/O, no clock, no database. The column delimiter is
//! always `,`; a `;` only separates entries inside one value (e.g. `days` = `mon;thu`). A UTF-8
//! BOM is dropped here because the `csv` crate keeps it in the first header name.

use chrono::{Datelike, NaiveDate, NaiveTime, Weekday};

use crate::TaskKind;

/// One entry of the `days` column: a weekday or a single date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DayEntry {
    Weekday(Weekday),
    Date(NaiveDate),
}

/// The parsed `days` column: a range expanded in order, a single date, or a `;` list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Days(pub Vec<DayEntry>);

impl Days {
    /// True when a template with this schedule appears on `date`.
    ///
    /// An empty schedule matches every date (P-DAYS-A, 2026-12-29): a template imported without a
    /// `days` column is a routine that shows up every Hari.
    pub fn includes(&self, date: NaiveDate) -> bool {
        self.0.is_empty()
            || self.0.iter().any(|entry| match entry {
                DayEntry::Weekday(day) => *day == date.weekday(),
                DayEntry::Date(when) => *when == date,
            })
    }
}

/// Why the `days` text stored in `template.days` could not be read back into a schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaysTextError {
    /// The parser's own sentence, naming the part it could not read.
    pub message: String,
}

impl std::fmt::Display for DaysTextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "jadwal `days` tidak terbaca: {}", self.message)
    }
}

impl std::error::Error for DaysTextError {}

/// Reads the `days` text stored in `template.days` back into a schedule.
///
/// Empty text is the empty schedule, which [`Days::includes`] matches on every date (P-DAYS-A).
/// Text the CSV parser would reject is refused here instead of being read as "never matches", so a
/// broken schedule stays visible.
pub fn parse_days_text(text: &str) -> Result<Days, DaysTextError> {
    match parse_days(text) {
        Ok(Some(days)) => Ok(days),
        Ok(None) => Ok(Days(Vec::new())),
        Err(message) => Err(DaysTextError { message }),
    }
}

impl std::fmt::Display for Days {
    /// The canonical text for `template.days`: entries joined by `;`.
    ///
    /// Each weekday is spelled with the same three lowercase letters the parser reads, and each
    /// date as `%Y-%m-%d`, so parsing this text again gives the same entries. An empty list
    /// renders as the empty string, which the parser reads back as `None`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, entry) in self.0.iter().enumerate() {
            if index > 0 {
                f.write_str(";")?;
            }
            match entry {
                DayEntry::Weekday(day) => f.write_str(weekday_text(*day))?,
                DayEntry::Date(date) => write!(f, "{}", date.format("%Y-%m-%d"))?,
            }
        }
        Ok(())
    }
}

/// One valid CSV row, ready for the importer's preview list.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportRow {
    pub title: String,
    pub category: String,
    pub kind: TaskKind,
    /// Target amount: pages for `Count`, minutes for `Duration`, `0` when a `Check` leaves it empty.
    pub target: u32,
    /// Unit shown next to the target, e.g. "menit" or "halaman".
    pub unit: Option<String>,
    /// Latest sensible finish time; `None` when the column is empty.
    pub due_time: Option<NaiveTime>,
    /// Weight in the Progres and Pace sums; defaults to 1.
    pub weight: u32,
    /// Recurrence from the `days` column; `None` when the column is missing or empty.
    pub days: Option<Days>,
}

/// One rejected row (or the whole file) with its physical line number; the header is line 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportError {
    pub line: u32,
    pub message: String,
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "baris {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ImportError {}

/// Result of one import pass: the valid rows plus every error found, in file order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImportOutcome {
    pub rows: Vec<ImportRow>,
    pub errors: Vec<ImportError>,
}

/// Parse schedule CSV text. Bad rows are collected, never fatal; a bad header rejects the file.
pub fn import_csv(text: &str) -> ImportOutcome {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b',')
        .flexible(false)
        .has_headers(true)
        .from_reader(text.as_bytes());

    let headers = match reader.headers() {
        Ok(headers) => headers.clone(),
        Err(error) => {
            return ImportOutcome {
                rows: Vec::new(),
                errors: vec![file_error(crate_error_message(&error))],
            }
        }
    };

    let columns = match Columns::from_headers(&headers) {
        Ok(columns) => columns,
        Err(message) => {
            return ImportOutcome {
                rows: Vec::new(),
                errors: vec![file_error(message)],
            }
        }
    };

    let mut outcome = ImportOutcome::default();
    let mut last_line = 1;
    for result in reader.records() {
        match result {
            Ok(record) => {
                let line = record
                    .position()
                    .and_then(|position| physical_line(text, position.byte()))
                    .unwrap_or(last_line);
                last_line = line;
                match parse_row(&record, &columns) {
                    Ok(row) => outcome.rows.push(row),
                    Err(message) => outcome.errors.push(ImportError { line, message }),
                }
            }
            Err(error) => {
                let line = error
                    .position()
                    .and_then(|position| physical_line(text, position.byte()));
                outcome.errors.push(match line {
                    Some(line) => {
                        last_line = line;
                        ImportError {
                            line,
                            message: crate_error_message(&error),
                        }
                    }
                    // Never claim line 1: that would point at the header instead of the bad row.
                    None => ImportError {
                        line: last_line,
                        message: format!(
                            "{} (posisi baris tidak diketahui)",
                            crate_error_message(&error)
                        ),
                    },
                });
            }
        }
    }
    outcome
}

fn file_error(message: impl Into<String>) -> ImportError {
    ImportError {
        line: 1,
        message: message.into(),
    }
}

/// Byte offsets of the known columns in the header; unknown columns are ignored.
struct Columns {
    title: usize,
    category: usize,
    kind: usize,
    target: usize,
    unit: Option<usize>,
    due_time: Option<usize>,
    weight: Option<usize>,
    days: Option<usize>,
}

const REQUIRED: [&str; 4] = ["title", "category", "type", "target"];
const OPTIONAL: [&str; 4] = ["unit", "due_time", "weight", "days"];

impl Columns {
    fn from_headers(headers: &csv::StringRecord) -> Result<Self, String> {
        let mut indexes: [Option<usize>; 8] = [None; 8];
        let names = REQUIRED
            .iter()
            .chain(OPTIONAL.iter())
            .copied()
            .collect::<Vec<_>>();

        for (index, cell) in headers.iter().enumerate() {
            let name = cell.trim().to_ascii_lowercase();
            let Some(position) = names.iter().position(|known| *known == name) else {
                continue;
            };
            if indexes[position].replace(index).is_some() {
                return Err(format!("kolom `{name}` muncul lebih dari sekali"));
            }
        }

        let missing: Vec<&str> = names
            .iter()
            .zip(indexes.iter())
            .take(REQUIRED.len())
            .filter(|(_, index)| index.is_none())
            .map(|(name, _)| *name)
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "header tidak memuat kolom wajib: {}",
                missing.join(", ")
            ));
        }

        Ok(Self {
            title: indexes[0].expect("required column checked"),
            category: indexes[1].expect("required column checked"),
            kind: indexes[2].expect("required column checked"),
            target: indexes[3].expect("required column checked"),
            unit: indexes[4],
            due_time: indexes[5],
            weight: indexes[6],
            days: indexes[7],
        })
    }
}

fn parse_row(record: &csv::StringRecord, columns: &Columns) -> Result<ImportRow, String> {
    let title = value(record, columns.title).trim();
    if title.is_empty() {
        return Err("`title` kosong".to_string());
    }

    let category = value(record, columns.category).trim().to_string();

    let kind_text = value(record, columns.kind).trim().to_ascii_lowercase();
    let kind = match kind_text.as_str() {
        "check" => TaskKind::Check,
        "count" => TaskKind::Count,
        "duration" => TaskKind::Duration,
        _ => return Err(format!("`type` tidak dikenal: `{kind_text}`")),
    };

    let target_text = value(record, columns.target).trim();
    let target = if target_text.is_empty() {
        if kind != TaskKind::Check {
            return Err("`target` wajib diisi untuk `count`/`duration`".to_string());
        }
        0
    } else {
        parse_amount(target_text, "target")?
    };
    if kind != TaskKind::Check && target < 1 {
        return Err("`target` minimal 1".to_string());
    }

    let unit = columns
        .unit
        .map(|index| value(record, index).trim())
        .filter(|text| !text.is_empty())
        .map(str::to_string);

    let due_time = match columns.due_time.map(|index| value(record, index).trim()) {
        None | Some("") => None,
        Some(text) => Some(parse_clock(text)?),
    };

    let weight_text = columns
        .weight
        .map(|index| value(record, index).trim())
        .unwrap_or("");
    let weight = if weight_text.is_empty() {
        1
    } else {
        parse_amount(weight_text, "weight")?
    };
    if weight < 1 {
        return Err("`weight` minimal 1".to_string());
    }

    let days = match columns.days.map(|index| value(record, index).trim()) {
        None => None,
        Some(text) => parse_days(text)?,
    };

    Ok(ImportRow {
        title: title.to_string(),
        category,
        kind,
        target,
        unit,
        due_time,
        weight,
        days,
    })
}

fn value(record: &csv::StringRecord, index: usize) -> &str {
    record.get(index).unwrap_or("")
}

fn parse_amount(text: &str, field: &str) -> Result<u32, String> {
    text.parse::<u32>()
        .map_err(|_| format!("`{field}` bukan angka: `{text}`"))
}

/// Strict `HH:MM`, as the Blueprint writes it.
fn parse_clock(text: &str) -> Result<NaiveTime, String> {
    let bytes = text.as_bytes();
    let shaped = bytes.len() == 5
        && bytes[2] == b':'
        && bytes[..2].iter().all(|byte| byte.is_ascii_digit())
        && bytes[3..].iter().all(|byte| byte.is_ascii_digit());
    if !shaped {
        return Err(format!("`due_time` harus HH:MM: `{text}`"));
    }
    NaiveTime::parse_from_str(text, "%H:%M")
        .map_err(|_| format!("`due_time` tidak valid: `{text}`"))
}

fn parse_days(text: &str) -> Result<Option<Days>, String> {
    if text.is_empty() {
        return Ok(None);
    }
    let mut entries = Vec::new();
    for part in text.split(';') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        entries.extend(parse_day_part(part)?);
    }
    if entries.is_empty() {
        return Ok(None);
    }
    Ok(Some(Days(entries)))
}

fn parse_day_part(text: &str) -> Result<Vec<DayEntry>, String> {
    if let Ok(date) = NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        return Ok(vec![DayEntry::Date(date)]);
    }
    if let Some(weekday) = weekday_from(text) {
        return Ok(vec![DayEntry::Weekday(weekday)]);
    }
    if let Some((from, to)) = text.split_once('-') {
        let from =
            weekday_from(from.trim()).ok_or_else(|| format!("`days` tidak dikenal: `{text}`"))?;
        let to =
            weekday_from(to.trim()).ok_or_else(|| format!("`days` tidak dikenal: `{text}`"))?;
        return Ok(expand_range(from, to));
    }
    Err(format!("`days` tidak dikenal: `{text}`"))
}

/// Expand `mon-fri` in order; a wrapped range such as `fri-mon` stops after a full week.
fn expand_range(from: Weekday, to: Weekday) -> Vec<DayEntry> {
    let mut entries = Vec::new();
    let mut day = from;
    loop {
        entries.push(DayEntry::Weekday(day));
        if day == to || entries.len() == 7 {
            return entries;
        }
        day = day.succ();
    }
}

fn weekday_from(text: &str) -> Option<Weekday> {
    let lowered = text.to_ascii_lowercase();
    WEEKDAY_TEXT
        .iter()
        .find(|(name, _)| *name == lowered.as_str())
        .map(|(_, day)| *day)
}

/// The one spelling of a weekday: three lowercase letters, read and written from one table.
fn weekday_text(day: Weekday) -> &'static str {
    // The table is ordered Monday first, so the weekday number is the row number.
    WEEKDAY_TEXT
        .get(day.num_days_from_monday() as usize)
        .map_or("", |(name, _)| *name)
}

const WEEKDAY_TEXT: [(&str, Weekday); 7] = [
    ("mon", Weekday::Mon),
    ("tue", Weekday::Tue),
    ("wed", Weekday::Wed),
    ("thu", Weekday::Thu),
    ("fri", Weekday::Fri),
    ("sat", Weekday::Sat),
    ("sun", Weekday::Sun),
];

/// Physical line of the record that starts at `byte`; the header is line 1.
///
/// `csv` reports the byte offset of the last byte consumed before the record. That is the
/// record's first byte for LF and CR endings, but for CRLF it is the `\n` of the previous
/// terminator, and it can also sit on blank lines the reader skipped. So the offset is advanced
/// past terminators first, and `\r\n`, `\n`, and `\r` each count as one line break. Counting here
/// keeps the number physical even when a quoted value spans several lines.
fn physical_line(text: &str, byte: u64) -> Option<u32> {
    let bytes = text.as_bytes();
    let start = usize::try_from(byte).ok()?;
    if start > bytes.len() {
        return None;
    }

    let mut record_start = start;
    while record_start < bytes.len()
        && (bytes[record_start] == b'\r' || bytes[record_start] == b'\n')
    {
        record_start += 1;
    }

    let mut line = 1u32;
    let mut cursor = 0;
    while cursor < record_start {
        match bytes[cursor] {
            b'\r' => {
                cursor += if bytes.get(cursor + 1) == Some(&b'\n') {
                    2
                } else {
                    1
                };
                line = line.saturating_add(1);
            }
            b'\n' => {
                cursor += 1;
                line = line.saturating_add(1);
            }
            _ => cursor += 1,
        }
    }
    Some(line)
}

/// Translate a crate error into one Indonesian sentence; the line number is added by `Display`.
fn crate_error_message(error: &csv::Error) -> String {
    match error.kind() {
        csv::ErrorKind::UnequalLengths {
            expected_len, len, ..
        } => format!("jumlah kolom {len} tidak sama dengan header ({expected_len})"),
        csv::ErrorKind::Utf8 { .. } => "teks bukan UTF-8 yang valid".to_string(),
        csv::ErrorKind::Io(_) => "teks tidak dapat dibaca".to_string(),
        _ => "baris tidak dapat dibaca".to_string(),
    }
}
