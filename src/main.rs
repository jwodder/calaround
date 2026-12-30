mod week;
use crate::week::{DateExt, Week, WeekdayExt};
use anstyle::Style;
use clap::Parser;
use jiff::{
    ZonedDateTime,
    civil::{Date, Weekday, Weekday::*},
};
use std::collections::VecDeque;
use std::io::Write;
use std::process::ExitCode;

static HEADER: &str = "Su Mo Tu We Th Fr Sa";

/// Number of columns on the left side of the calendar, used as the margin in
/// which the year is written
const LEFT_MARGIN: usize = 6;

/// Columns between the right edge of the calendar and the start of the month
/// name
const MONTH_GUTTER: usize = 2;

/// Number of columns per day of week, not counting the separator column
/// occupied by either VBAR or a space
const DAY_WIDTH: usize = 2;

const HBAR: char = '─';
const VBAR: char = '│';
const TEE: char = '┬';
const UL_CORNER: char = '┌';
const LR_CORNER: char = '┘';

/// Print the calendar around a given date
///
/// Visit <https://github.com/jwodder/calaround> for more information.
#[derive(Copy, Clone, Debug, Eq, Parser, PartialEq)]
struct Arguments {
    /// Show INT weeks after the given date
    #[arg(short = 'A', long, value_name = "INT")]
    after: Option<usize>,

    /// Show INT weeks before the given date
    #[arg(short = 'B', long, value_name = "INT")]
    before: Option<usize>,

    /// Show INT weeks before & after the given date
    #[arg(short = 'C', long, default_value_t = 3, value_name = "INT")]
    context: usize,

    /// A date in YYYY-MM-DD format.
    ///
    /// The year portion uses astronomical year numbering, and any negative
    /// year values must be written with six digits (so 2 BC is -000001).
    ///
    /// Only dates from 10,000 BC (-9999 in astronomical year numbering)
    /// through 9,999 AD are supported.
    date: Option<Date>,
}

fn main() -> ExitCode {
    let args = Arguments::parse();
    let date = args.date.unwrap_or_else(|| ZonedDateTime::now().date());
    let mut weeks = VecDeque::new();
    let this_week = Week::around(date);
    weeks.push_back(this_week);
    for w in std::iter::successors(Some(this_week), Week::prev_week)
        .skip(1)
        .take(args.before.unwrap_or(args.context))
    {
        weeks.push_front(w);
    }
    for w in std::iter::successors(Some(this_week), Week::next_week)
        .skip(1)
        .take(args.after.unwrap_or(args.context))
    {
        weeks.push_back(w);
    }
    match print(date, weeks) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(std::io::stderr(), "calaround: {e}");
            ExitCode::FAILURE
        }
    }
}

fn print(date: Date, weeks: VecDeque<Week>) -> std::io::Result<()> {
    let mut out = anstream::stdout().lock();
    let bold = Style::new().bold();
    let mut year = None;
    let mut month = None;
    let mut prev_mstart: Option<Weekday> = None;
    let e = "";
    writeln!(&mut out, "{e:LEFT_MARGIN$}{bold}{HEADER}{bold:#}")?;

    for (i, w) in weeks.into_iter().enumerate() {
        let mstart = w.month_start_wd();

        write!(&mut out, "{e:LEFT_MARGIN$}")?;
        for wd in Weekday::iter() {
            if wd != Sunday {
                write!(
                    &mut out,
                    "{}",
                    if i == 0 {
                        if mstart == Some(wd) { TEE } else { HBAR }
                    } else if prev_mstart.is_some_and(|wd1| wd1.index0() > wd.index0())
                        || mstart.is_some_and(|wd1| wd1.index0() < wd.index0())
                    {
                        HBAR
                    } else if prev_mstart == Some(wd) {
                        LR_CORNER
                    } else if mstart == Some(wd) {
                        UL_CORNER
                    } else {
                        ' '
                    }
                )?;
            }
            let ch = if i == 0
                || mstart.is_some_and(|wd1| wd1.index0() <= wd.index0())
                || prev_mstart.is_some_and(|wd1| wd1.index0() > wd.index0())
            {
                HBAR
            } else {
                ' '
            };
            for _ in 0..DAY_WIDTH {
                write!(&mut out, "{ch}")?;
            }
        }
        writeln!(&mut out)?;
        prev_mstart = mstart;

        let y = w.first_ym().map_or_else(|| Date::MIN.year(), |(y, _)| y);
        if year != Some(y) {
            write!(&mut out, "{bold}{y:<LEFT_MARGIN$}{bold:#}")?;
            year = Some(y);
        } else {
            write!(&mut out, "{e:LEFT_MARGIN$}")?;
        }

        let mut seen_some = false;
        let mut seen_none = false;
        for wd in Weekday::iter() {
            if let Some(d) = w.get(wd) {
                seen_some = true;
                if wd != Sunday {
                    write!(&mut out, "{}", if d.day() == 1 { VBAR } else { ' ' })?;
                }
                let style = if d == date {
                    Style::new().invert()
                } else {
                    Style::new()
                };
                write!(&mut out, "{style}{:2}{style:#}", d.day())?;
            } else {
                if wd != Sunday {
                    write!(
                        &mut out,
                        "{}",
                        if seen_some && !seen_none { VBAR } else { ' ' }
                    )?;
                }
                seen_none = true;
                write!(&mut out, "  ")?;
            }
        }

        let m = w
            .last_ym()
            .map_or_else(|| Date::MAX.month_enum(), |(_, m)| m);
        if month != Some(m) {
            write!(&mut out, "{e:MONTH_GUTTER$}{bold}{}{bold:#}", m.name())?;
            month = Some(m);
        }
        writeln!(&mut out)?;
    }
    Ok(())
}
