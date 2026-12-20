//! Pacing a backend for services that limit requests or tokens per minute.

use crate::model::{ChatModel, Delta, Stop, TurnRequest, TurnResult};
use craft_anything_evidence::ToolError;
use craft_anything_platform::sync::Mutex;
use std::collections::BTreeMap;
use std::sync::PoisonError;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

/// When each backend may send its next request. One table for the whole process, so every
/// conversation on a backend (a crew's workers, a build and a chat) stays inside its limit together.
static NEXT: Mutex<BTreeMap<String, Instant>> = Mutex::new(BTreeMap::new());

/// Outstanding estimates stay reserved until their requests complete. Completed usage stays in
/// the rolling window for a minute, conservatively accounting for long streams.
struct TokenUse {
    id: u64,
    tokens: u64,
    completed: Option<Instant>,
}

static TOKEN_USES: Mutex<BTreeMap<String, Vec<TokenUse>>> = Mutex::new(BTreeMap::new());
static TOKEN_ID: AtomicU64 = AtomicU64::new(0);
const TOKEN_WINDOW: Duration = Duration::from_secs(60);

/// Release an unused reservation or retain its estimate when a sent turn unwinds.
struct Reservation<'a> {
    backend: &'a str,
    id: Option<u64>,
    sent: bool,
}

impl Reservation<'_> {
    fn finish(mut self, result: Option<&TurnResult>) {
        if let Some(id) = self.id.take() {
            finish_tokens(self.backend, id, result, self.sent);
        }
    }
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.id.take() {
            finish_tokens(self.backend, id, None, self.sent);
        }
    }
}

/// Wait for a token budget shared by all models using the backend name. The estimate is reserved
/// before releasing the lock, so two conversations cannot spend the same remaining budget.
fn reserve_tokens<'a>(backend: &'a str, estimate: u64, limit: u64, on_delta: &mut dyn FnMut(Delta), stop: &Stop) -> Result<Reservation<'a>, ToolError> {
    let mut held = None;
    loop {
        if stop.is_stopped() {
            return Err(ToolError::cancelled());
        }
        {
            let mut table = TOKEN_USES.lock().unwrap_or_else(PoisonError::into_inner);
            let now = Instant::now();
            let uses = table.entry(backend.to_string()).or_default();
            uses.retain(|entry| entry.completed.is_none_or(|at| now.duration_since(at) < TOKEN_WINDOW));
            let used = uses.iter().fold(0u64, |total, entry| total.saturating_add(entry.tokens));
            if used.saturating_add(estimate) <= limit {
                let id = TOKEN_ID.fetch_add(1, Ordering::Relaxed);
                uses.push(TokenUse { id, tokens: estimate, completed: None });
                return Ok(Reservation { backend, id: Some(id), sent: false });
            }
        }
        if held.is_none() {
            held = Some(crate::requests::held(backend));
            on_delta(Delta::Status(format!("Waiting for {backend}'s tokens-per-minute budget…")));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn finish_tokens(backend: &str, id: u64, result: Option<&TurnResult>, sent: bool) {
    let mut table = TOKEN_USES.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(uses) = table.get_mut(backend) else { return };
    if !sent {
        uses.retain(|entry| entry.id != id);
    } else if let Some(entry) = uses.iter_mut().find(|entry| entry.id == id) {
        if let Some(result) = result {
            let usage = result.usage;
            let reported =
                usage.input_tokens.saturating_add(usage.output_tokens).saturating_add(usage.cache_read_tokens).saturating_add(usage.cache_write_tokens);
            if reported > 0 {
                entry.tokens = reported;
            }
        }
        entry.completed = Some(Instant::now());
    }
}

/// The wait between requests for a `requests_per_minute` setting; none when it's unset or zero.
pub(crate) fn gap(requests_per_minute: Option<u32>) -> Option<Duration> {
    requests_per_minute.filter(|n| *n > 0).map(|n| Duration::from_secs(60) / n)
}

/// Waits shorter than this pass without a word in the feed.
const SAY_WAIT: Duration = Duration::from_secs(2);

/// What the feed says while a request waits for its backend's rate limit.
fn waiting(backend: &str, wait: Duration) -> String {
    format!("Waiting {} s before the next request to {backend}, to stay within its requests-per-minute limit…", wait.as_secs_f64().ceil() as u64)
}

/// A model whose requests start at least `gap` apart.
pub(crate) struct Paced {
    pub inner: Box<dyn ChatModel>,
    pub backend: String,
    pub gap: Duration,
    pub tokens_per_minute: Option<u64>,
}

impl ChatModel for Paced {
    fn turn(&mut self, req: &TurnRequest<'_>, on_delta: &mut dyn FnMut(Delta), stop: &Stop) -> Result<TurnResult, ToolError> {
        let began = Instant::now();
        // Reserve tokens before booking the request's start. Otherwise requests held by the token
        // budget can run together after their previously booked request slots have passed.
        let reservation = if let Some(limit) = self.tokens_per_minute {
            let input = crate::context::estimate_tokens(req.messages).saturating_add(crate::context::estimate_overhead(req.system, req.tools));
            if input > limit {
                return Err(ToolError::invalid(format!(
                    "The estimated input uses {input} tokens, above {}'s tokens-per-minute budget of {limit}.",
                    self.backend
                )));
            }
            // The requested output ceiling can exceed the minute's budget. Reserve the entire
            // window in that case, then account for actual usage without changing the request.
            let estimate = input.saturating_add(u64::from(req.max_tokens)).max(1).min(limit);
            Some(reserve_tokens(&self.backend, estimate, limit, on_delta, stop)?)
        } else {
            None
        };
        // Take the next free time and book the one after it, so requests waiting together queue up.
        let at = {
            let mut next = NEXT.lock().unwrap_or_else(PoisonError::into_inner);
            let now = Instant::now();
            let at = next.get(&self.backend).map_or(now, |t| (*t).max(now));
            next.insert(self.backend.clone(), at + self.gap);
            at
        };
        // A wait the person would notice is said in the feed, so a paced build doesn't look stuck (#668).
        let wait = at.saturating_duration_since(Instant::now());
        if wait >= SAY_WAIT {
            on_delta(Delta::Status(waiting(&self.backend, wait)));
        }
        // A stop ends the wait; the model itself then answers it as it does any stopped turn.
        let shown = (!wait.is_zero()).then(|| crate::requests::held(&self.backend));
        while !stop.is_stopped()
            && let Some(left) = at.checked_duration_since(Instant::now()).filter(|d| !d.is_zero())
        {
            std::thread::sleep(left.min(Duration::from_millis(100)));
        }
        drop(shown);
        let Some(mut reservation) = reservation else {
            if wait.is_zero() {
                return self.inner.turn(req, on_delta, stop);
            }
            return self.inner.turn(&TurnRequest { tag: req.tag.held_for(began.elapsed()), ..req.clone() }, on_delta, stop);
        };
        if stop.is_stopped() {
            return Err(ToolError::cancelled());
        }
        reservation.sent = true;
        let result = self.inner.turn(&TurnRequest { tag: req.tag.held_for(began.elapsed()), ..req.clone() }, on_delta, stop);
        reservation.finish(result.as_ref().ok());
        result
    }

    fn model(&self) -> String {
        self.inner.model()
    }

    fn context_window(&self, tag: &crate::requests::Tag) -> Option<crate::window::Window> {
        self.inner.context_window(tag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Effort;

    struct Refuses;

    impl ChatModel for Refuses {
        fn turn(&mut self, _: &TurnRequest<'_>, _: &mut dyn FnMut(Delta), _: &Stop) -> Result<TurnResult, ToolError> {
            Err(ToolError::internal("asked"))
        }

        fn model(&self) -> String {
            "m".into()
        }

        fn context_window(&self, _: &crate::requests::Tag) -> Option<crate::window::Window> {
            Some(crate::window::Window { tokens: 32_768, source: "test" })
        }
    }

    #[test]
    fn token_pacing_honours_tokens_per_minute_after_unwinding() {
        use std::panic::{AssertUnwindSafe, catch_unwind};

        struct Panics;
        impl ChatModel for Panics {
            fn turn(&mut self, _: &TurnRequest<'_>, _: &mut dyn FnMut(Delta), _: &Stop) -> Result<TurnResult, ToolError> {
                panic!("abandoned model turn");
            }
            fn model(&self) -> String {
                "m".into()
            }
        }

        let req = TurnRequest { system: "", messages: &[], tools: &[], effort: Effort::Low, max_tokens: 4, tag: Default::default() };
        let backend = "pace-token-abandoned-before-send";
        NEXT.lock().unwrap_or_else(PoisonError::into_inner).insert(backend.into(), Instant::now() + Duration::from_secs(60));
        let mut before = Paced { inner: Box::new(Refuses), backend: backend.into(), gap: Duration::from_secs(60), tokens_per_minute: Some(10) };
        assert!(catch_unwind(AssertUnwindSafe(|| before.turn(&req, &mut |_| panic!("abandoned before sending"), &Stop::default()))).is_err());
        assert!(TOKEN_USES.lock().unwrap_or_else(PoisonError::into_inner).get(backend).is_none_or(Vec::is_empty));

        let backend = "pace-token-abandoned-after-send";
        let mut after = Paced { inner: Box::new(Panics), backend: backend.into(), gap: Duration::ZERO, tokens_per_minute: Some(10) };
        assert!(catch_unwind(AssertUnwindSafe(|| after.turn(&req, &mut |_| {}, &Stop::default()))).is_err());
        let table = TOKEN_USES.lock().unwrap_or_else(PoisonError::into_inner);
        let uses = &table[backend];
        assert_eq!(uses.len(), 1);
        assert!(uses[0].completed.is_some(), "an abandoned send must expire from the rolling window");
        assert_eq!(uses[0].tokens, 4, "a sent request keeps its estimate when real usage is unknown");
    }

    #[test]
    fn token_pacing_honours_tokens_per_minute_after_expiring_usage() {
        let backend = "pace-token-expired-usage";
        let now = Instant::now();
        TOKEN_USES
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(backend.into(), vec![TokenUse { id: TOKEN_ID.fetch_add(1, Ordering::Relaxed), tokens: 128, completed: Some(now) }]);
        let stop = Stop::default();
        let held = reserve_tokens(backend, 1, 127, &mut |_| stop.stop(), &stop);
        assert!(held.is_err(), "usage above the budget must hold even a tiny request");

        // Age the measured usage out of the rolling window without sleeping for a minute.
        let expired = now - TOKEN_WINDOW;
        TOKEN_USES.lock().unwrap_or_else(PoisonError::into_inner).get_mut(backend).unwrap()[0].completed = Some(expired);
        let stop = Stop::default();
        let next = reserve_tokens(backend, 1, 127, &mut |_| stop.stop(), &stop);
        assert!(next.is_ok(), "the budget becomes available when the usage expires");
    }

    /// Send one request; what it said in the feed while it waited.
    fn ask(backend: &str, gap: Duration, stop: &Stop) -> Vec<String> {
        let mut paced = Paced { inner: Box::new(Refuses), backend: backend.into(), gap, tokens_per_minute: None };
        assert_eq!(paced.model(), "m");
        let req = TurnRequest { system: "", messages: &[], tools: &[], effort: Effort::Low, max_tokens: 1, tag: Default::default() };
        let mut said = Vec::new();
        let mut on_delta = |d| {
            if let Delta::Status(text) = d {
                said.push(text);
            }
        };
        assert_eq!(paced.turn(&req, &mut on_delta, stop).unwrap_err().message, "asked", "the request is still sent");
        said
    }

    /// #668: a request held back for its rate limit says so in the feed; one sent at once says nothing.
    #[test]
    fn a_wait_for_the_limit_is_said() {
        assert!(ask("pace-test-said", Duration::from_secs(60), &Stop::default()).is_empty(), "the first goes at once");
        let stop = Stop::default();
        stop.stop();
        assert_eq!(
            ask("pace-test-said", Duration::from_secs(60), &stop),
            ["Waiting 60 s before the next request to pace-test-said, to stay within its requests-per-minute limit…"]
        );
        assert!(ask("pace-test-short", Duration::from_millis(500), &Stop::default()).is_empty());
        assert!(ask("pace-test-short", Duration::from_millis(500), &Stop::default()).is_empty(), "half a second isn't worth a line");
    }

    #[test]
    fn the_servers_window_is_still_read_through_the_pacing() {
        let paced = Paced { inner: Box::new(Refuses), backend: "window".into(), gap: Duration::from_secs(60), tokens_per_minute: None };
        assert_eq!(paced.context_window(&Default::default()).map(|w| w.tokens), Some(32_768));
    }

    #[test]
    fn a_rate_becomes_a_gap() {
        assert_eq!(gap(None), None);
        assert_eq!(gap(Some(0)), None);
        assert_eq!(gap(Some(120)), Some(Duration::from_millis(500)));
        assert_eq!(gap(Some(1)), Some(Duration::from_secs(60)));
    }

    #[test]
    fn requests_to_one_backend_start_a_gap_apart() {
        let gap = Duration::from_millis(150);
        let start = Instant::now();
        // Separate conversations build separate models: the backend's name is what they share.
        for _ in 0..3 {
            ask("pace-test-spaced", gap, &Stop::default());
        }
        assert!(start.elapsed() >= gap * 2, "three requests took {:?}", start.elapsed());
        let other = Instant::now();
        ask("pace-test-other", gap, &Stop::default());
        assert!(other.elapsed() < gap, "another backend doesn't wait");
    }

    #[test]
    fn a_stop_ends_the_wait() {
        let stop = Stop::default();
        ask("pace-test-stopped", Duration::from_secs(60), &stop);
        stop.stop();
        let start = Instant::now();
        ask("pace-test-stopped", Duration::from_secs(60), &stop);
        assert!(start.elapsed() < Duration::from_secs(5));
    }
}
