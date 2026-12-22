/// Round times for a time axis, from [`time_ticks`].
#[derive(Debug, Clone, PartialEq)]
pub struct TimeTicks {
    /// The time between two ticks, f. ex. to pick how to write their labels.
    pub step: TimeStep,
    /// The ticks, from the earliest.
    pub ticks: Vec<TimeTick>,
}

/// A round time on a time axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeTick {
    /// Unix time, in seconds.
    pub time: i64,
    /// The same moment as the clock and the calendar on the wall show it.
    pub local: LocalTime,
}

/// The time between two ticks: `count` times the `unit`, f. ex. 15 minutes. A week is 7 days.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeStep {
    pub count: u32,
    pub unit: TimeUnit,
}

/// The unit of a [`TimeStep`], from the shortest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TimeUnit {
    Second,
    Minute,
    Hour,
    Day,
    Month,
    Year,
}

/// A moment as the clock and the calendar on the wall show it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalTime {
    pub year: i32,
    /// From 1 for January to 12.
    pub month: u32,
    /// Day of the month, from 1.
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    /// Day of the week, from 0 for Monday to 6 for Sunday.
    pub weekday: u32,
}

impl LocalTime {
    /// The local time of the Unix time `time`, where the clock is `utc_offset` seconds ahead of
    /// UTC, f. ex. for the readout of a point of a chart.
    ///
    /// ```
    /// use vertigo_graphs::LocalTime;
    ///
    /// // 2026-12-22 18:30:00 UTC in Poland
    /// let local = LocalTime::new(1_797_964_200, 3600);
    /// assert_eq!((local.year, local.month, local.day), (2026, 12, 22));
    /// assert_eq!((local.hour, local.minute, local.second), (19, 30, 0));
    /// assert_eq!(local.weekday, 1); // Tuesday
    /// ```
    pub fn new(time: i64, utc_offset: i32) -> Self {
        let local = time.clamp(-MAX_TIME, MAX_TIME) + i64::from(utc_offset);
        let days = local.div_euclid(DAY);
        let seconds = local.rem_euclid(DAY) as u32;
        let (year, month, day) = civil_from_days(days);
        Self {
            year,
            month,
            day,
            hour: seconds / 3600,
            minute: seconds / 60 % 60,
            second: seconds % 60,
            weekday: (days + EPOCH_WEEKDAY).rem_euclid(7) as u32,
        }
    }
}

const MINUTE: i64 = 60;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// The days of an average month and year of the Gregorian calendar, in seconds.
const MONTH: i64 = YEAR / 12;
const YEAR: i64 = 31_556_952;

/// 1970-01-01 was a Thursday, 3 days after a Monday.
const EPOCH_WEEKDAY: i64 = 3;

/// The latest time a `Date` of JavaScript holds, in seconds, in the year 275 760.
const MAX_TIME: i64 = 8_640_000_000_000;

/// More divisions than any axis has room for.
const MAX_TARGET: usize = 1000;

/// The steps shorter than a year, from the shortest. Each length up to 12 hours divides a day, so
/// the ticks are at the same hours every day.
const STEPS: [(u32, TimeUnit); 24] = [
    (1, TimeUnit::Second),
    (2, TimeUnit::Second),
    (5, TimeUnit::Second),
    (10, TimeUnit::Second),
    (15, TimeUnit::Second),
    (30, TimeUnit::Second),
    (1, TimeUnit::Minute),
    (2, TimeUnit::Minute),
    (5, TimeUnit::Minute),
    (10, TimeUnit::Minute),
    (15, TimeUnit::Minute),
    (30, TimeUnit::Minute),
    (1, TimeUnit::Hour),
    (2, TimeUnit::Hour),
    (3, TimeUnit::Hour),
    (6, TimeUnit::Hour),
    (12, TimeUnit::Hour),
    (1, TimeUnit::Day),
    (2, TimeUnit::Day),
    (7, TimeUnit::Day),
    (1, TimeUnit::Month),
    (2, TimeUnit::Month),
    (3, TimeUnit::Month),
    (6, TimeUnit::Month),
];

impl TimeStep {
    /// The shortest step that divides `span` seconds into no more than `target` parts, or a hair
    /// more, so that the 366 days of a leap year have a tick each month with a `target` of 12.
    fn for_span(span: i64, target: usize) -> Self {
        let shortest = span as f64 / (target as f64 * 1.05);
        let years =
            (0..=6).flat_map(|exp| [1, 2, 5].map(|count| (count * 10u32.pow(exp), TimeUnit::Year)));
        STEPS
            .into_iter()
            .chain(years)
            .map(|(count, unit)| Self { count, unit })
            .find(|step| step.average_seconds() >= shortest)
            // The whole range of times is shorter than the longest step
            .unwrap_or(Self {
                count: 5_000_000,
                unit: TimeUnit::Year,
            })
    }

    fn average_seconds(&self) -> f64 {
        let unit = match self.unit {
            TimeUnit::Second => 1,
            TimeUnit::Minute => MINUTE,
            TimeUnit::Hour => HOUR,
            TimeUnit::Day => DAY,
            TimeUnit::Month => MONTH,
            TimeUnit::Year => YEAR,
        };
        f64::from(self.count) * unit as f64
    }

    /// The first round local time not before `local`, both in seconds since 1970-01-01 00:00 on
    /// the local clock.
    fn round_up(&self, local: i64) -> i64 {
        let count = i64::from(self.count);
        // The first midnight not before `local`, in days since 1970-01-01
        let midnight = -(-local).div_euclid(DAY);
        match self.unit {
            TimeUnit::Second => round_up(local, count),
            TimeUnit::Minute => round_up(local, count * MINUTE),
            TimeUnit::Hour => round_up(local, count * HOUR),
            // Counted from a Monday, so that a week starts on one
            TimeUnit::Day => (round_up(midnight + EPOCH_WEEKDAY, count) - EPOCH_WEEKDAY) * DAY,
            TimeUnit::Month => round_up_months(midnight, count) * DAY,
            TimeUnit::Year => round_up_months(midnight, count * 12) * DAY,
        }
    }

    /// The first moment not before `time` with a round local time.
    fn next_round(&self, mut time: i64, offset: &impl Fn(i64) -> i64) -> i64 {
        // Few steps have more than one change of the clock on the way. The bound is for a clock
        // that would change all the time.
        for _ in 0..10 {
            let local = time + offset(time);
            let round = self.round_up(local);
            let next = time + round - local;
            if offset(next) == offset(time) {
                return next;
            }
            // The clock changes on the way, so the time on the new one counts from there
            let change = first_change(time, next, offset);
            let skipped = change + offset(time)..change + offset(change);
            if self.unit >= TimeUnit::Day && skipped.contains(&round) {
                // The clock skips midnight, so the day begins at the change
                return change;
            }
            time = change;
        }
        time
    }
}

/// Picks round local times for the ticks of a time axis from `from` to `to` (Unix time, in
/// seconds), with no more than about `target` divisions.
///
/// The step is 1, 2, 5, 10, 15 or 30 seconds or minutes, 1, 2, 3, 6 or 12 hours, 1, 2 or 7 days,
/// 1, 2, 3 or 6 months, or 1, 2 or 5 × 10ⁿ years. The ticks don't depend on where the axis starts,
/// so they move together with the data when the axis does: every 6 hours is at 0:00, 6:00, 12:00
/// and 18:00, a week starts on Monday, a month and a year on their first day.
///
/// `utc_offset` tells how many seconds the local clock is ahead of UTC at a given Unix time, so
/// the times stay round also where the clock is put forward or back between `from` and `to`. An
/// hour the clock skips has no tick, and one it shows twice has two, unless the step is longer
/// than what the clock was put back by.
///
/// The application writes the labels, in its own language, from the [`LocalTime`] of each tick.
///
/// There are no ticks when `to` is not after `from`. A `target` of 0 counts as 1, and one above
/// 1000 as 1000. Times after the year 275 760, or as long before 1970, count as the last ones.
///
/// ```
/// use vertigo_graphs::{Tick, TimeStep, TimeUnit, time_ticks};
///
/// // The 24 hours up to 2026-12-22 18:30:00 UTC, on an axis 800 wide, in Poland (UTC+1 in winter)
/// let to = 1_797_964_200;
/// let from = to - 24 * 3600;
/// let axis = time_ticks(from, to, 8, |_| 3600);
/// assert_eq!(axis.step, TimeStep { count: 3, unit: TimeUnit::Hour });
///
/// let ticks: Vec<Tick> = axis
///     .ticks
///     .iter()
///     .map(|tick| Tick {
///         position: (tick.time - from) as f64 / (to - from) as f64 * 800.0,
///         label: format!("{}:{:02}", tick.local.hour, tick.local.minute),
///     })
///     .collect();
/// let labels: Vec<&str> = ticks.iter().map(|tick| tick.label.as_str()).collect();
/// assert_eq!(labels, ["21:00", "0:00", "3:00", "6:00", "9:00", "12:00", "15:00", "18:00"]);
/// ```
pub fn time_ticks(from: i64, to: i64, target: usize, utc_offset: impl Fn(i64) -> i32) -> TimeTicks {
    let from = from.clamp(-MAX_TIME, MAX_TIME);
    let to = to.clamp(-MAX_TIME, MAX_TIME);
    let target = target.clamp(1, MAX_TARGET);
    let step = TimeStep::for_span(to - from, target);
    let mut ticks: Vec<TimeTick> = Vec::new();
    if to <= from {
        return TimeTicks { step, ticks };
    }

    let offset = |time: i64| i64::from(utc_offset(time));
    let mut time = step.next_round(from, &offset);
    // The last tick, in Unix time and on the local clock
    let mut last: Option<(i64, i64)> = None;
    // Twice as many rounds as ticks to expect, again for a clock that would change all the time
    for _ in 0..2 * target + 10 {
        if time > to {
            break;
        }
        let local = time + offset(time);
        // Put back, the clock shows a time again. A step longer than that has it once.
        let again = last.is_some_and(|(last_time, last_local)| {
            local <= last_local && ((time - last_time) as f64) < step.average_seconds()
        });
        if !again {
            ticks.push(TimeTick {
                time,
                local: LocalTime::new(time, utc_offset(time)),
            });
            last = Some((time, local));
        }
        time = step.next_round(time + 1, &offset);
    }
    TimeTicks { step, ticks }
}

/// The first moment after `from`, up to `to`, with another UTC offset than at `from`.
fn first_change(from: i64, to: i64, offset: &impl Fn(i64) -> i64) -> i64 {
    let before = offset(from);
    let (mut same, mut changed) = (from, to);
    while changed - same > 1 {
        let middle = same + (changed - same) / 2;
        if offset(middle) == before {
            same = middle;
        } else {
            changed = middle;
        }
    }
    changed
}

/// The lowest multiple of `step` not below `value`.
fn round_up(value: i64, step: i64) -> i64 {
    -(-value).div_euclid(step) * step
}

/// The first day not before `day` that starts a month, one of each `count` counted from January of
/// the year 0. The days are counted from 1970-01-01.
fn round_up_months(day: i64, count: i64) -> i64 {
    let (year, month, day_of_month) = civil_from_days(day);
    let next = i64::from(day_of_month > 1);
    let month = round_up(i64::from(year) * 12 + i64::from(month) - 1 + next, count);
    days_from_civil(month.div_euclid(12), month.rem_euclid(12) + 1, 1)
}

/// The year, month and day of the day `days` after 1970-01-01 of the Gregorian calendar.
///
/// `civil_from_days` of <https://howardhinnant.github.io/date_algorithms.html>. The year starts in
/// March there, so that the leap day is its last one.
fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year as i32, month as u32, day as u32)
}

/// How many days after 1970-01-01 the given day of the Gregorian calendar is: `days_from_civil` of
/// <https://howardhinnant.github.io/date_algorithms.html>.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year.rem_euclid(400);
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unix(year: i64, month: i64, day: i64, hour: i64, minute: i64) -> i64 {
        days_from_civil(year, month, day) * DAY + hour * HOUR + minute * MINUTE
    }

    /// Poland: UTC+1, and UTC+2 from the last Sunday of March to the last Sunday of October. The
    /// clock changes at 1:00 UTC.
    fn poland(time: i64) -> i32 {
        let year = i64::from(LocalTime::new(time, 0).year);
        let change = |month| {
            let day = days_from_civil(year, month, 31);
            (day - (day + EPOCH_WEEKDAY + 1).rem_euclid(7)) * DAY + HOUR
        };
        if (change(3)..change(10)).contains(&time) {
            7200
        } else {
            3600
        }
    }

    fn step(count: u32, unit: TimeUnit) -> TimeStep {
        TimeStep { count, unit }
    }

    fn clock(ticks: &TimeTicks) -> Vec<String> {
        ticks
            .ticks
            .iter()
            .map(|tick| format!("{}:{:02}", tick.local.hour, tick.local.minute))
            .collect()
    }

    fn dates(ticks: &TimeTicks) -> Vec<String> {
        ticks
            .ticks
            .iter()
            .map(|TimeTick { local, .. }| {
                assert_eq!((local.hour, local.minute, local.second), (0, 0, 0));
                format!("{}-{:02}-{:02}", local.year, local.month, local.day)
            })
            .collect()
    }

    fn hours_between(ticks: &TimeTicks) -> Vec<f64> {
        ticks
            .ticks
            .windows(2)
            .map(|pair| (pair[1].time - pair[0].time) as f64 / HOUR as f64)
            .collect()
    }

    #[test]
    fn step_fits_the_span() {
        use TimeUnit::*;
        for (span, expected) in [
            (8, step(1, Second)),
            (MINUTE, step(10, Second)),
            (10 * MINUTE, step(2, Minute)),
            (HOUR, step(10, Minute)),
            (6 * HOUR, step(1, Hour)),
            (DAY, step(3, Hour)),
            (3 * DAY, step(12, Hour)),
            (7 * DAY, step(1, Day)),
            (14 * DAY, step(2, Day)),
            (31 * DAY, step(7, Day)),
            (366 * DAY, step(2, Month)),
            (3 * 366 * DAY, step(6, Month)),
            (8 * 365 * DAY, step(1, Year)),
            (3653 * DAY, step(2, Year)),
            (100 * 365 * DAY, step(20, Year)),
        ] {
            let from = unix(2026, 1, 7, 13, 21);
            let ticks = time_ticks(from, from + span, 8, |_| 0);
            assert_eq!(ticks.step, expected, "{span}");
            assert!((3..=9).contains(&ticks.ticks.len()), "{span}: {ticks:?}");
        }
        // 366 days are a bit over 12 average months
        let from = unix(2026, 1, 7, 13, 21);
        let year = time_ticks(from, from + 366 * DAY, 12, |_| 0);
        assert_eq!(year.step, step(1, Month));
    }

    #[test]
    fn hours_stay_round_when_the_clock_is_put_forward() {
        // 2026-03-29, 2:00 is 3:00
        let from = unix(2026, 3, 28, 22, 30);
        let hourly = time_ticks(from, from + 5 * HOUR, 5, poland);
        assert_eq!(hourly.step, step(1, TimeUnit::Hour));
        assert_eq!(clock(&hourly), ["0:00", "1:00", "3:00", "4:00", "5:00"]);
        assert_eq!(hours_between(&hourly), [1.0; 4]);

        let from = unix(2026, 3, 28, 17, 0);
        let every_two = time_ticks(from, from + 14 * HOUR, 7, poland);
        assert_eq!(every_two.step, step(2, TimeUnit::Hour));
        assert_eq!(
            clock(&every_two),
            ["18:00", "20:00", "22:00", "0:00", "4:00", "6:00", "8:00"]
        );

        let every_three = time_ticks(from, from + 24 * HOUR, 8, poland);
        assert_eq!(every_three.step, step(3, TimeUnit::Hour));
        assert_eq!(
            clock(&every_three),
            [
                "18:00", "21:00", "0:00", "3:00", "6:00", "9:00", "12:00", "15:00", "18:00"
            ]
        );
        assert_eq!(every_three.ticks[3].time, unix(2026, 3, 29, 1, 0));
    }

    #[test]
    fn hours_stay_round_when_the_clock_is_put_back() {
        // 2026-10-25, 3:00 is 2:00 again
        let from = unix(2026, 10, 24, 21, 30);
        let hourly = time_ticks(from, from + 5 * HOUR, 5, poland);
        assert_eq!(hourly.step, step(1, TimeUnit::Hour));
        assert_eq!(clock(&hourly), ["0:00", "1:00", "2:00", "2:00", "3:00"]);
        assert_eq!(hours_between(&hourly), [1.0; 4]);

        let half_hourly = time_ticks(
            unix(2026, 10, 25, 0, 0),
            unix(2026, 10, 25, 2, 0),
            4,
            poland,
        );
        assert_eq!(half_hourly.step, step(30, TimeUnit::Minute));
        assert_eq!(
            clock(&half_hourly),
            ["2:00", "2:30", "2:00", "2:30", "3:00"]
        );

        // Longer than the hour shown twice, so 2:00 comes once
        let from = unix(2026, 10, 24, 17, 0);
        let every_two = time_ticks(from, from + 14 * HOUR, 7, poland);
        assert_eq!(every_two.step, step(2, TimeUnit::Hour));
        assert_eq!(
            clock(&every_two),
            ["20:00", "22:00", "0:00", "2:00", "4:00", "6:00", "8:00"]
        );
        assert_eq!(hours_between(&every_two), [2.0, 2.0, 2.0, 3.0, 2.0, 2.0]);

        let every_three = time_ticks(from, from + 24 * HOUR, 8, poland);
        assert_eq!(
            clock(&every_three),
            [
                "21:00", "0:00", "3:00", "6:00", "9:00", "12:00", "15:00", "18:00"
            ]
        );
    }

    #[test]
    fn days_start_at_local_midnight_also_across_a_change_of_the_clock() {
        let march = time_ticks(
            unix(2026, 3, 27, 12, 0),
            unix(2026, 3, 31, 12, 0),
            4,
            poland,
        );
        assert_eq!(
            dates(&march),
            ["2026-03-28", "2026-03-29", "2026-03-30", "2026-03-31"]
        );
        assert_eq!(hours_between(&march), [24.0, 23.0, 24.0]);

        let october = time_ticks(
            unix(2026, 10, 23, 12, 0),
            unix(2026, 10, 27, 12, 0),
            4,
            poland,
        );
        assert_eq!(
            dates(&october),
            ["2026-10-24", "2026-10-25", "2026-10-26", "2026-10-27"]
        );
        assert_eq!(hours_between(&october), [24.0, 25.0, 24.0]);
    }

    #[test]
    fn day_begins_after_a_skipped_midnight() {
        // The clock goes from 0:00 to 1:00 of 2026-04-10, as in a few places of the world
        let change = unix(2026, 4, 10, 0, 0);
        let clock_change = |time| if time < change { 0 } else { 3600 };
        let days = time_ticks(change - 2 * DAY, change + 2 * DAY, 4, clock_change);
        let ticks: Vec<_> = days
            .ticks
            .iter()
            .map(|tick| (tick.local.day, tick.local.hour))
            .collect();
        assert_eq!(ticks, [(8, 0), (9, 0), (10, 1), (11, 0), (12, 0)]);
        assert_eq!(days.ticks[2].time, change);
    }

    #[test]
    fn weeks_months_and_years_start_on_their_first_day() {
        let weeks = time_ticks(unix(2026, 12, 1, 9, 0), unix(2027, 1, 1, 9, 0), 6, poland);
        assert_eq!(weeks.step, step(7, TimeUnit::Day));
        assert_eq!(
            dates(&weeks),
            ["2026-12-07", "2026-12-14", "2026-12-21", "2026-12-28"]
        );
        assert!(weeks.ticks.iter().all(|tick| tick.local.weekday == 0));

        let months = time_ticks(unix(2026, 9, 2, 0, 0), unix(2027, 2, 2, 0, 0), 6, poland);
        assert_eq!(months.step, step(1, TimeUnit::Month));
        assert_eq!(
            dates(&months),
            [
                "2026-10-01",
                "2026-11-01",
                "2026-12-01",
                "2027-01-01",
                "2027-02-01"
            ]
        );

        let quarters = time_ticks(
            unix(2025, 12, 31, 23, 0),
            unix(2026, 12, 22, 0, 0),
            4,
            poland,
        );
        assert_eq!(quarters.step, step(3, TimeUnit::Month));
        assert_eq!(
            dates(&quarters),
            ["2026-01-01", "2026-04-01", "2026-07-01", "2026-10-01"]
        );

        let years = time_ticks(
            unix(2016, 12, 22, 0, 0),
            unix(2026, 12, 22, 0, 0),
            6,
            poland,
        );
        assert_eq!(years.step, step(2, TimeUnit::Year));
        assert_eq!(
            dates(&years),
            [
                "2018-01-01",
                "2020-01-01",
                "2022-01-01",
                "2024-01-01",
                "2026-01-01"
            ]
        );
    }

    #[test]
    fn ticks_keep_their_times_when_the_axis_moves() {
        let from = unix(2026, 10, 20, 7, 11);
        for (span, moved_by) in [(HOUR, 10), (DAY, 300), (31 * DAY, 6 * HOUR)] {
            let ticks = |from| time_ticks(from, from + span, 8, poland).ticks;
            let (before, after) = (ticks(from), ticks(from + moved_by));
            let common = |ticks: &[TimeTick]| -> Vec<TimeTick> {
                ticks
                    .iter()
                    .filter(|tick| (from + moved_by..=from + span).contains(&tick.time))
                    .copied()
                    .collect()
            };
            assert!(!common(&before).is_empty());
            assert_eq!(common(&before), common(&after), "{span}");
        }
    }

    /// Every tick of a step up to 12 hours, against a search minute by minute.
    #[test]
    fn hours_and_minutes_are_all_the_round_ones() {
        for around in [unix(2026, 3, 29, 1, 0), unix(2026, 10, 25, 1, 0)] {
            for (span, target) in [
                (40, 40),
                (3 * 60, 12),
                (10 * 60, 10),
                (30 * 60, 10),
                (72 * 60, 6),
            ] {
                for shift in [-7, 0, 13, 60] {
                    let from = around - span / 2 * MINUTE + shift * MINUTE;
                    let to = from + span * MINUTE;
                    let ticks = time_ticks(from, to, target, poland);
                    let length = ticks.step.average_seconds() as i64;

                    let mut expected: Vec<(i64, i64)> = Vec::new();
                    for time in (from..=to).step_by(MINUTE as usize) {
                        let local = time + i64::from(poland(time));
                        let again = expected.last().is_some_and(|&(last, last_local)| {
                            local <= last_local && time - last < length
                        });
                        if local % length == 0 && !again {
                            expected.push((time, local));
                        }
                    }
                    let times: Vec<i64> = ticks.ticks.iter().map(|tick| tick.time).collect();
                    let expected: Vec<i64> = expected.into_iter().map(|(time, _)| time).collect();
                    assert_eq!(times, expected, "{span} minutes, {:?}", ticks.step);
                }
            }
        }
    }

    #[test]
    fn silly_input_gives_few_ticks_or_none() {
        let now = unix(2026, 12, 22, 0, 0);
        assert!(time_ticks(now, now, 8, |_| 0).ticks.is_empty());
        assert!(time_ticks(now, now - DAY, 8, |_| 0).ticks.is_empty());
        assert!(time_ticks(i64::MAX, i64::MIN, 8, |_| 0).ticks.is_empty());

        assert!(time_ticks(now, now + DAY, 0, |_| 0).ticks.len() <= 2);
        assert!(time_ticks(i64::MIN, i64::MAX, 8, |_| 0).ticks.len() <= 10);
        assert!(time_ticks(0, i64::MAX, usize::MAX, |_| 0).ticks.len() <= 1100);

        // A clock that makes no sense still comes to an end
        for offset in [(|time| (time % 7) as i32) as fn(i64) -> i32, |time| {
            if time % 2 == 0 { i32::MAX } else { i32::MIN }
        }] {
            let ticks = time_ticks(now, now + 3653 * DAY, 8, offset).ticks;
            assert!(ticks.len() <= 30, "{}", ticks.len());
        }
    }

    #[test]
    fn local_time_is_the_date_of_the_gregorian_calendar() {
        let date = |days: i64| {
            let local = LocalTime::new(days * DAY, 0);
            (local.year, local.month, local.day, local.weekday)
        };
        assert_eq!(date(0), (1970, 1, 1, 3));
        assert_eq!(date(-1), (1969, 12, 31, 2));
        assert_eq!(date(11_016), (2000, 2, 29, 1));
        assert_eq!(date(20_809), (2026, 12, 22, 1));
        // 1900 had no leap day
        assert_eq!(date(-25_509), (1900, 2, 28, 2));
        assert_eq!(date(-25_508), (1900, 3, 1, 3));

        let local = LocalTime::new(-1, 0);
        assert_eq!((local.hour, local.minute, local.second), (23, 59, 59));

        for days in (-1_000_000..1_000_000).step_by(37) {
            let (year, month, day) = civil_from_days(days);
            assert_eq!(days_from_civil(year.into(), month.into(), day.into()), days);
        }
    }
}
