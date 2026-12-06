//! Verbatim copy of the pure scheduling logic from ../src/lib.rs,
//! for fast verification of the next-occurrence math. No Supabase,
//! no HTTP, no Vercel runtime in this crate.

use time::{format_description::well_known::Rfc3339, Duration, OffsetDateTime};


// ---------------------------------------------------------------------------
// Next-occurrence computation.
//
// A schedule is either an interval ("every 1h", "every 30m", "every 1d")
// or a 5-field cron expression ("30 8 * * *"). Next occurrence is always
// strictly after `from`: a paused schedule never fires immediately on
// re-enable and never backfills missed occurrences.
// ---------------------------------------------------------------------------

/// Compute the next occurrence strictly after `from`.
/// Returns None when the schedule text cannot be parsed, or when a runonce
/// schedule has already fired (it has no next occurrence).
pub fn next_occurrence(schedule: &str, kind: &str, from: OffsetDateTime) -> Option<OffsetDateTime> {
    let text = schedule.trim();
    if let Some(interval) = text.strip_prefix("every ") {
        return next_interval(interval.trim(), from);
    }
    // A runonce schedule is a single ISO timestamp: it fires once, then it
    // is consumed. If that time is in the past, there is no next occurrence.
    if kind == "runonce" || looks_like_timestamp(text) {
        let when = OffsetDateTime::parse(text, &Rfc3339).ok()?;
        return if when > from { Some(when) } else { None };
    }
    next_cron(text, from)
}

fn looks_like_timestamp(text: &str) -> bool {
    text.contains('T') && text.len() >= 20
}

fn next_interval(text: &str, from: OffsetDateTime) -> Option<OffsetDateTime> {
    let (num, unit) = text.split_at(text.len().saturating_sub(1));
    let n: i64 = num.trim().parse().ok()?;
    if n <= 0 {
        return None;
    }
    let delta = match unit {
        "m" => Duration::minutes(n),
        "h" => Duration::hours(n),
        "d" => Duration::days(n),
        "w" => Duration::weeks(n),
        _ => return None,
    };
    Some(from + delta)
}

/// Minimal 5-field cron: minute hour day-of-month month day-of-week.
/// Each field is `*`, a number, a list, a range, or a `*/n` step.
/// Day-of-month and day-of-week both use AND semantics when both are
/// restricted (the simple, documented reading; full cron OR semantics
/// are out of scope for Phase 1).
fn next_cron(expr: &str, from: OffsetDateTime) -> Option<OffsetDateTime> {
    let fields: Vec<&str> = expr.split_whitespace().collect();
    if fields.len() != 5 {
        return None;
    }
    let minutes = parse_field(fields[0], 0, 59)?;
    let hours = parse_field(fields[1], 0, 23)?;
    let dom = parse_field(fields[2], 1, 31)?;
    let months = parse_field(fields[3], 1, 12)?;
    let dow = parse_field(fields[4], 0, 6)?; // 0 = Sunday

    // Search minute by minute, at most one year out. Strictly after `from`.
    let mut t = from + Duration::minutes(1);
    t = t.replace_second(0).ok()?.replace_nanosecond(0).ok()?;
    for _ in 0..527_040 {
        let weekday = t.weekday().number_days_from_sunday();
        if minutes.contains(&(t.minute() as i64))
            && hours.contains(&(t.hour() as i64))
            && dom.contains(&(t.day() as i64))
            && months.contains(&(u8::from(t.month()) as i64))
            && dow.contains(&(weekday as i64))
        {
            return Some(t);
        }
        t += Duration::minutes(1);
    }
    None
}

fn parse_field(field: &str, min: i64, max: i64) -> Option<Vec<i64>> {
    let mut out = Vec::new();
    for part in field.split(',') {
        let (base, step) = match part.split_once('/') {
            Some((b, s)) => (b, s.parse::<i64>().ok()?),
            None => (part, 1),
        };
        if step <= 0 {
            return None;
        }
        let (lo, hi) = if base == "*" {
            (min, max)
        } else if let Some((a, b)) = base.split_once('-') {
            (a.parse().ok()?, b.parse().ok()?)
        } else {
            let v: i64 = base.parse().ok()?;
            (v, v)
        };
        if lo < min || hi > max || lo > hi {
            return None;
        }
        let mut v = lo;
        while v <= hi {
            out.push(v);
            v += step;
        }
    }
    out.sort_unstable();
    out.dedup();
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> OffsetDateTime {
        OffsetDateTime::parse(s, &Rfc3339).unwrap()
    }

    #[test]
    fn interval_next_is_strictly_after() {
        let from = t("2026-12-05T10:00:00Z");
        assert_eq!(
            next_occurrence("every 1h", "cron", from).unwrap(),
            t("2026-12-05T11:00:00Z")
        );
        assert_eq!(
            next_occurrence("every 30m", "cron", from).unwrap(),
            t("2026-12-05T10:30:00Z")
        );
    }

    #[test]
    fn cron_next_is_strictly_after_and_no_backfill() {
        // 08:30 daily, asked at 08:30 exactly: next is tomorrow, never now.
        let from = t("2026-12-05T08:30:00Z");
        assert_eq!(
            next_occurrence("30 8 * * *", "cron", from).unwrap(),
            t("2026-12-06T08:30:00Z")
        );
        // Asked at 08:00 the same day: today at 08:30.
        let from = t("2026-12-05T08:00:00Z");
        assert_eq!(
            next_occurrence("30 8 * * *", "cron", from).unwrap(),
            t("2026-12-05T08:30:00Z")
        );
    }

    #[test]
    fn cron_step_and_weekday() {
        let from = t("2026-12-05T10:00:00Z"); // a Saturday
        // Every 15 minutes.
        assert_eq!(
            next_occurrence("*/15 * * * *", "cron", from).unwrap(),
            t("2026-12-05T10:15:00Z")
        );
        // Mondays at 09:00: next Monday is Dec 7.
        assert_eq!(
            next_occurrence("0 9 * * 1", "cron", from).unwrap(),
            t("2026-12-07T09:00:00Z")
        );
    }

    #[test]
    fn runonce_consumed_has_no_next() {
        let from = t("2026-12-05T10:00:00Z");
        assert_eq!(
            next_occurrence("2026-12-05T09:00:00Z", "runonce", from),
            None
        );
        assert_eq!(
            next_occurrence("2026-12-05T11:00:00Z", "runonce", from).unwrap(),
            t("2026-12-05T11:00:00Z")
        );
    }

    #[test]
    fn bad_schedule_text_has_no_next() {
        let from = t("2026-12-05T10:00:00Z");
        assert_eq!(next_occurrence("sometime soon", "cron", from), None);
        assert_eq!(next_occurrence("every 0h", "cron", from), None);
        assert_eq!(next_occurrence("61 25 * * *", "cron", from), None);
    }
}
