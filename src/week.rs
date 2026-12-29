use jiff::civil::{Date, Weekday, Weekday::*};
use thiserror::Error;

const DAYS_IN_WEEK: usize = 7;

pub(super) type YearInt = i16;

#[derive(Clone, Copy, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Month {
    January = 1,
    February = 2,
    March = 3,
    April = 4,
    May = 5,
    June = 6,
    July = 7,
    August = 8,
    September = 9,
    October = 10,
    November = 11,
    December = 12,
}

impl Month {
    pub(super) const fn name(&self) -> &'static str {
        use Month::*;
        match self {
            January => "January",
            February => "February",
            March => "March",
            April => "April",
            May => "May",
            June => "June",
            July => "July",
            August => "August",
            September => "September",
            October => "October",
            November => "November",
            December => "December",
        }
    }
}

impl TryFrom<i8> for Month {
    type Error = TryIntoMonthError;

    /// Convert a month number to the corresponding month.
    ///
    /// # Errors
    ///
    /// Returns [`TryIntoMonthError`] if the given number is less than
    /// one or greater than twelve.
    fn try_from(value: i8) -> Result<Month, TryIntoMonthError> {
        use Month::*;
        match value {
            1 => Ok(January),
            2 => Ok(February),
            3 => Ok(March),
            4 => Ok(April),
            5 => Ok(May),
            6 => Ok(June),
            7 => Ok(July),
            8 => Ok(August),
            9 => Ok(September),
            10 => Ok(October),
            11 => Ok(November),
            12 => Ok(December),
            _ => Err(TryIntoMonthError),
        }
    }
}

/// Error returned when converting a number to a month fails
#[derive(Clone, Copy, Debug, Default, Error, Hash, Eq, Ord, PartialEq, PartialOrd)]
#[error("value out of range for month number; must be from 1 through 12")]
pub(super) struct TryIntoMonthError;

pub(super) trait WeekdayExt: Sized {
    fn iter() -> impl Iterator<Item = Self>;
    fn index0(&self) -> usize;
}

impl WeekdayExt for Weekday {
    fn iter() -> impl Iterator<Item = Self> {
        Sunday.cycle_forward().take(7)
    }

    fn index0(&self) -> usize {
        self.to_sunday_zero_offset()
            .try_into()
            .expect("to_sunday_zero_offset should be nonnegative")
    }
}

pub(super) trait DateExt {
    fn month_enum(&self) -> Month;
}

impl DateExt for Date {
    fn month_enum(&self) -> Month {
        self.month()
            .try_into()
            .expect("Date.month() should be a valid month number")
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
// Invariant: At least one element of the array is Some
pub(super) struct Week([Option<Date>; DAYS_IN_WEEK]);

impl Week {
    pub(super) fn around(date: Date) -> Week {
        let i = date.weekday().index0();
        let mut days = [None; 7];
        for d in iter_days_before(date).take(i) {
            days[d.weekday().index0()] = Some(d);
        }
        days[date.weekday().index0()] = Some(date);
        for d in iter_days_after(date).take(DAYS_IN_WEEK - i - 1) {
            days[d.weekday().index0()] = Some(d);
        }
        Week(days)
    }

    pub(super) fn prev_week(&self) -> Option<Week> {
        self.get(Sunday)
            .and_then(|d| d.yesterday().ok())
            .map(Week::around)
    }

    pub(super) fn next_week(&self) -> Option<Week> {
        self.get(Saturday)
            .and_then(|d| d.tomorrow().ok())
            .map(Week::around)
    }

    pub(super) fn enumerate(&self) -> EnumerateWeek<'_> {
        EnumerateWeek::new(self)
    }

    pub(super) fn get(&self, wd: Weekday) -> Option<Date> {
        self.0[wd.index0()]
    }

    pub(super) fn month_start_wd(&self) -> Option<Weekday> {
        self.0
            .iter()
            .flatten()
            .find_map(|d| (d.day() == 1).then(|| d.weekday()))
    }

    pub(super) fn first_ym(&self) -> (YearInt, Month) {
        self.0
            .iter()
            .flatten()
            .map(|d| (d.year(), d.month_enum()))
            .next()
            .expect("Week should contain at least one Some")
    }

    pub(super) fn last_ym(&self) -> (YearInt, Month) {
        self.0
            .iter()
            .flatten()
            .map(|d| (d.year(), d.month_enum()))
            .next_back()
            .expect("Week should contain at least one Some")
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct EnumerateWeek<'a> {
    week: &'a Week,
    next_weekday: Option<Weekday>,
}

impl<'a> EnumerateWeek<'a> {
    fn new(week: &'a Week) -> Self {
        EnumerateWeek {
            week,
            next_weekday: Some(Sunday),
        }
    }
}

impl Iterator for EnumerateWeek<'_> {
    type Item = (Weekday, Date);

    fn next(&mut self) -> Option<(Weekday, Date)> {
        loop {
            let wd = self.next_weekday?;
            self.next_weekday = match wd.next() {
                Sunday => None,
                wd2 => Some(wd2),
            };
            if let Some(date) = self.week.get(wd) {
                return Some((wd, date));
            }
        }
    }
}

fn iter_days_after(date: Date) -> impl Iterator<Item = Date> {
    date.series(jiff::Span::new().days(1)).skip(1)
}

fn iter_days_before(date: Date) -> impl Iterator<Item = Date> {
    date.series(jiff::Span::new().days(-1)).skip(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn around() {
        let week = Week::around(date(2023, 11, 16));
        let mut iter = week.enumerate();
        assert_eq!(iter.next(), Some((Sunday, date(2023, 11, 12))));
        assert_eq!(iter.next(), Some((Monday, date(2023, 11, 13))));
        assert_eq!(iter.next(), Some((Tuesday, date(2023, 11, 14))));
        assert_eq!(iter.next(), Some((Wednesday, date(2023, 11, 15))));
        assert_eq!(iter.next(), Some((Thursday, date(2023, 11, 16))));
        assert_eq!(iter.next(), Some((Friday, date(2023, 11, 17))));
        assert_eq!(iter.next(), Some((Saturday, date(2023, 11, 18))));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn around_sunday() {
        let week = Week::around(date(2023, 11, 12));
        let mut iter = week.enumerate();
        assert_eq!(iter.next(), Some((Sunday, date(2023, 11, 12))));
        assert_eq!(iter.next(), Some((Monday, date(2023, 11, 13))));
        assert_eq!(iter.next(), Some((Tuesday, date(2023, 11, 14))));
        assert_eq!(iter.next(), Some((Wednesday, date(2023, 11, 15))));
        assert_eq!(iter.next(), Some((Thursday, date(2023, 11, 16))));
        assert_eq!(iter.next(), Some((Friday, date(2023, 11, 17))));
        assert_eq!(iter.next(), Some((Saturday, date(2023, 11, 18))));
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn around_saturday() {
        let week = Week::around(date(2023, 11, 18));
        let mut iter = week.enumerate();
        assert_eq!(iter.next(), Some((Sunday, date(2023, 11, 12))));
        assert_eq!(iter.next(), Some((Monday, date(2023, 11, 13))));
        assert_eq!(iter.next(), Some((Tuesday, date(2023, 11, 14))));
        assert_eq!(iter.next(), Some((Wednesday, date(2023, 11, 15))));
        assert_eq!(iter.next(), Some((Thursday, date(2023, 11, 16))));
        assert_eq!(iter.next(), Some((Friday, date(2023, 11, 17))));
        assert_eq!(iter.next(), Some((Saturday, date(2023, 11, 18))));
        assert_eq!(iter.next(), None);
    }
}
