//! The refused calls' journal lines (owner, 2026-12-04; Phase 12 plan D14, Q5; security review
//! SEC-08; `docs/spec/dbus.md`, Who may call): the first refusal of each caller is written, then
//! at most one line a minute for that caller, which counts the refusals left out and gives the
//! last one's own line, so the journal still says why. Any account may call the service and be
//! refused, and journald limits the lines of a whole service, not of each caller
//! (journald.conf(5), `RateLimitIntervalSec=` and `RateLimitBurst=`: 10 000 lines in 30 s by
//! default, "applied per-service"), so without this an account refused on purpose could use up
//! the service's share and push its other lines out.
//!
//! A caller is the Unix user the bus gives for the call's connection, not the connection, so an
//! account that opens a new connection for each call still gets one line a minute; the callers
//! whose user the bus doesn't give count as one. At most [`CALLERS`] callers are kept apart, and
//! every caller past them counts with the others, so the table stays small however many users
//! call: an account with subordinate IDs can call as each of them (subuid(5); the IDs a socket
//! passes are translated into the reader's namespace, user_namespaces(7)). A caller with no
//! refusal left out in the minute after its last line is forgotten, and its next refusal is a
//! first again.

use std::collections::HashMap;
use std::fmt;
use std::time::{Duration, Instant};

use crate::log::Priority;

/// The least time between two lines for one caller.
pub const MINUTE: Duration = Duration::from_secs(60);

/// The most callers kept apart; every caller past them counts with the others. A PC has a few
/// accounts, so a refused call from each of 64 users in the same minute means one account calls
/// as many.
pub const CALLERS: usize = 64;

/// Whose refusals count together.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Caller {
    /// The Unix user the bus gives for the caller's connection.
    User(u32),
    /// The callers whose user the bus doesn't give, such as one that left the bus at once.
    Unknown,
    /// Every caller past the [`CALLERS`] kept apart.
    Others,
}

impl Caller {
    /// The caller the bus gave `user` for, if it gave one.
    pub fn of(user: Option<u32>) -> Caller {
        user.map_or(Caller::Unknown, Caller::User)
    }
}

impl fmt::Display for Caller {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Caller::User(user) => write!(f, "user {user}"),
            Caller::Unknown => f.write_str("callers whose user is unknown"),
            Caller::Others => write!(f, "other users (past the {CALLERS} counted apart)"),
        }
    }
}

/// The refusals of a caller left out since its last line: how many, the most severe of their
/// priorities, which their line takes, and the line the last of them would have had.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    pub caller: Caller,
    pub count: u64,
    pub priority: Priority,
    pub last: String,
}

impl fmt::Display for LeftOut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let calls = if self.count == 1 { "call" } else { "calls" };
        write!(
            f,
            "{}: {} more {calls} refused in the last minute, not written one by one; the last: {}",
            self.caller, self.count, self.last
        )
    }
}

/// The more severe of two priorities: the lower number (`sd-daemon(3)`).
fn more_severe(a: Priority, b: Priority) -> Priority {
    if (a as u8) <= (b as u8) { a } else { b }
}

/// The refusals of a caller left out so far: how many, the most severe priority, and the last
/// one's line.
#[derive(Debug)]
struct Counted {
    count: u64,
    priority: Priority,
    last: String,
}

/// A caller's record.
#[derive(Debug)]
struct Entry {
    /// When its last line was written.
    written: Instant,
    /// The refusals left out since, if any.
    left_out: Option<Counted>,
}

/// The callers refused lately, each with its last line's time.
#[derive(Debug, Default)]
pub struct Refusals {
    callers: HashMap<Caller, Entry>,
}

impl Refusals {
    /// A refusal of `caller`'s at `now`, at `priority`, whose own line is `line`: whether that
    /// line is written. It is when the caller has no line in the minute before and no refusal
    /// left out; otherwise it is left out, and counted for the caller's next line
    /// ([`Refusals::due`]).
    pub fn refused(
        &mut self,
        caller: Caller,
        priority: Priority,
        line: &str,
        now: Instant,
    ) -> bool {
        let caller = if self.callers.len() >= CALLERS && !self.callers.contains_key(&caller) {
            Caller::Others
        } else {
            caller
        };
        let Some(entry) = self.callers.get_mut(&caller) else {
            self.callers.insert(
                caller,
                Entry {
                    written: now,
                    left_out: None,
                },
            );
            return true;
        };
        match &mut entry.left_out {
            None if now.saturating_duration_since(entry.written) >= MINUTE => {
                entry.written = now;
                true
            }
            None => {
                entry.left_out = Some(Counted {
                    count: 1,
                    priority,
                    last: line.to_owned(),
                });
                false
            }
            Some(counted) => {
                counted.count = counted.count.saturating_add(1);
                counted.priority = more_severe(counted.priority, priority);
                line.clone_into(&mut counted.last);
                false
            }
        }
    }

    /// The lines due at `now`, in the order of their callers: one for each caller whose last
    /// line is a minute old and who has refusals left out since, which starts that caller's
    /// next minute. A caller with none left out is forgotten.
    pub fn due(&mut self, now: Instant) -> Vec<LeftOut> {
        let mut due = Vec::new();
        self.callers.retain(|&caller, entry| {
            if now.saturating_duration_since(entry.written) < MINUTE {
                return true;
            }
            let Some(Counted {
                count,
                priority,
                last,
            }) = entry.left_out.take()
            else {
                return false;
            };
            due.push(LeftOut {
                caller,
                count,
                priority,
                last,
            });
            entry.written = now;
            true
        });
        due.sort_by_key(|line| line.caller);
        due
    }

    /// How many callers it keeps: at most [`CALLERS`], and the others.
    #[cfg(test)]
    fn len(&self) -> usize {
        self.callers.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE: Caller = Caller::User(1000);

    const TWO: Caller = Caller::User(1001);

    fn seconds(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    fn left_out(caller: Caller, count: u64, priority: Priority, last: &str) -> LeftOut {
        LeftOut {
            caller,
            count,
            priority,
            last: last.to_owned(),
        }
    }

    // The first refusal of each caller is written; every further one within the minute is left
    // out and counted, and the count's line comes once the minute is over, at the most severe
    // priority of the refusals it counts, with the last one's line.
    #[test]
    fn the_first_refusal_is_written_and_the_rest_of_the_minute_counted() {
        let start = Instant::now();
        let mut r = Refusals::default();
        assert!(r.refused(ONE, Priority::Notice, "a", start), "the first");
        assert!(
            r.refused(TWO, Priority::Notice, "b", start),
            "another user's first"
        );
        assert!(
            r.refused(Caller::Unknown, Priority::Notice, "c", start),
            "unknown's first"
        );
        assert!(!r.refused(ONE, Priority::Notice, "d", start + seconds(1)));
        assert!(!r.refused(ONE, Priority::Warning, "e", start + seconds(30)));
        assert!(!r.refused(ONE, Priority::Notice, "f", start + seconds(59)));
        assert!(!r.refused(Caller::Unknown, Priority::Notice, "g", start + seconds(2)));
        assert_eq!(r.due(start + seconds(59)), [], "the minute isn't over");
        assert_eq!(
            r.due(start + MINUTE),
            [
                left_out(ONE, 3, Priority::Warning, "f"),
                left_out(Caller::Unknown, 1, Priority::Notice, "g"),
            ],
            "user 1001 had none left out"
        );
        assert_eq!(r.len(), 2, "user 1001 is forgotten");
        assert_eq!(r.due(start + MINUTE + seconds(1)), [], "once a minute");
    }

    // After a count's line, the caller's next minute counts again: a caller refused all the time
    // gets one line a minute. One with nothing left out in a whole minute is forgotten, and its
    // next refusal is written as a first.
    #[test]
    fn a_caller_refused_all_the_time_gets_one_line_a_minute() {
        let start = Instant::now();
        let mut r = Refusals::default();
        assert!(r.refused(ONE, Priority::Notice, "a", start));
        let mut written = 1;
        let mut counted = 0;
        for second in 1..=600 {
            let now = start + seconds(second);
            if r.refused(ONE, Priority::Notice, "a", now) {
                written += 1;
            }
            let due = r.due(now);
            counted += due.iter().map(|line| line.count).sum::<u64>();
            written += due.len();
        }
        assert_eq!(written, 11, "the first, then one a minute for ten minutes");
        assert_eq!(counted, 600, "every refusal after the first is counted");
        let quiet = start + seconds(600) + MINUTE;
        assert_eq!(r.due(quiet), [], "nothing left out in that last minute");
        assert_eq!(r.len(), 0, "forgotten");
        assert!(
            r.refused(ONE, Priority::Notice, "a", quiet),
            "a first again"
        );
    }

    // A refusal after a quiet minute, before the minute's lines are taken, is written as it is:
    // it is the caller's one line in that minute.
    #[test]
    fn a_refusal_after_a_quiet_minute_is_written() {
        let start = Instant::now();
        let mut r = Refusals::default();
        assert!(r.refused(ONE, Priority::Notice, "a", start));
        assert!(r.refused(ONE, Priority::Notice, "b", start + MINUTE));
        assert!(!r.refused(ONE, Priority::Notice, "c", start + MINUTE + seconds(1)));
        assert_eq!(r.due(start + MINUTE + seconds(59)), []);
        assert_eq!(
            r.due(start + MINUTE + MINUTE),
            [left_out(ONE, 1, Priority::Notice, "c")]
        );
    }

    // The table keeps at most `CALLERS` callers apart: every further one counts with the others,
    // whose first refusal is written once, so a flood of users neither grows the table nor the
    // journal.
    #[test]
    fn callers_past_the_limit_count_together() {
        let start = Instant::now();
        let mut r = Refusals::default();
        for user in 0..u32::try_from(CALLERS).expect("a small number") {
            assert!(r.refused(Caller::User(user), Priority::Notice, "a", start));
        }
        let mut written = 0;
        for user in 100_000..101_000 {
            if r.refused(
                Caller::User(user),
                Priority::Notice,
                &user.to_string(),
                start,
            ) {
                written += 1;
            }
        }
        assert_eq!(written, 1, "the others' first");
        assert_eq!(r.len(), CALLERS + 1, "the others count as one");
        assert!(
            !r.refused(Caller::User(0), Priority::Notice, "b", start),
            "a user kept apart is still counted on its own"
        );
        let due = r.due(start + MINUTE);
        assert_eq!(
            due,
            [
                left_out(Caller::User(0), 1, Priority::Notice, "b"),
                left_out(Caller::Others, 999, Priority::Notice, "100999"),
            ]
        );
        assert_eq!(
            r.len(),
            2,
            "the callers with nothing left out are forgotten"
        );
    }

    // A clock that goes back, as a test's might, counts as no time passed rather than a panic.
    #[test]
    fn a_time_before_the_last_line_is_within_its_minute() {
        let start = Instant::now() + MINUTE;
        let mut r = Refusals::default();
        assert!(r.refused(ONE, Priority::Notice, "a", start));
        assert!(!r.refused(ONE, Priority::Notice, "b", start - seconds(30)));
        assert_eq!(r.due(start - seconds(30)), []);
    }

    // The lines a reader sees: the caller first, then the count, that they weren't written one by
    // one, and the last one's own line.
    #[test]
    fn the_count_s_line_names_its_caller_and_the_last_refusal() {
        let last = "SetMode(3) from :1.9 (user 1000) refused: polkit doesn't allow it";
        let line = |caller, count| left_out(caller, count, Priority::Notice, last).to_string();
        assert_eq!(
            line(ONE, 7),
            "user 1000: 7 more calls refused in the last minute, not written one by one; the \
             last: SetMode(3) from :1.9 (user 1000) refused: polkit doesn't allow it"
        );
        assert_eq!(
            line(ONE, 1),
            "user 1000: 1 more call refused in the last minute, not written one by one; the last: \
             SetMode(3) from :1.9 (user 1000) refused: polkit doesn't allow it"
        );
        assert!(
            line(Caller::Unknown, 7).starts_with(
                "callers whose user is unknown: 7 more calls refused in the last minute"
            )
        );
        assert!(line(Caller::Others, 7).starts_with(
            "other users (past the 64 counted apart): 7 more calls refused in the last minute"
        ));
    }
}
