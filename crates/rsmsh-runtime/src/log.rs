//! A run records its timings, statistics and events on the calling thread.
//! Each timed stage also opens a scope in the current rsprobe context.

use rsprobe::Instant;
use std::cell::RefCell;

#[doc(hidden)]
pub use rsprobe;

/// Severity of a log event, ordered `Debug < Info < Warn < Error` so a single
/// threshold filters the live output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Fine-grained detail (per-pass counts, inner-loop traces).
    Debug,
    /// Normal progress (stages, metrics).
    Info,
    /// Something unexpected but recovered (divergence backstop, budget cap).
    Warn,
    /// A failure (recorded before a panic, so the log explains the abort).
    Error,
}

impl Level {
    /// Uppercase tag for the live console line.
    pub fn tag(self) -> &'static str {
        match self {
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        }
    }

    /// Lowercase tag for the Python API.
    pub fn lower(self) -> &'static str {
        match self {
            Level::Debug => "debug",
            Level::Info => "info",
            Level::Warn => "warn",
            Level::Error => "error",
        }
    }

    /// Parses a level name (case-insensitive). `1`/`true`/`on` map to `Info`.
    pub fn parse(s: &str) -> Option<Level> {
        match s.trim().to_ascii_lowercase().as_str() {
            "debug" | "trace" => Some(Level::Debug),
            "info" | "1" | "true" | "on" | "yes" => Some(Level::Info),
            "warn" | "warning" => Some(Level::Warn),
            "error" => Some(Level::Error),
            _ => None,
        }
    }
}

/// One leveled log event: severity, stage, message, and seconds since the run
/// started.
#[derive(Debug, Clone)]
pub struct Event {
    /// Severity.
    pub level: Level,
    /// Stage / subsystem the event belongs to (e.g. "mesh.faces").
    pub stage: String,
    /// Human-readable message.
    pub message: String,
    /// Seconds since the start of the run.
    pub at: f64,
}

/// The record of one meshing run.
#[derive(Clone, Debug, Default)]
pub struct Run {
    /// Wall clock of the whole call.
    pub millis: u64,
    /// Seconds per stage, in pipeline order (`assemble.*`, `mesh.*`).
    pub timings: Vec<(String, f64)>,
    /// Named statistics (predicate calls, counts, quality).
    pub metrics: Vec<(String, f64)>,
    /// The events of the run, in order.
    pub log: Vec<Event>,
}

impl Run {
    /// The warnings and errors of the run.
    pub fn warnings(&self) -> impl Iterator<Item = &Event> {
        self.log
            .iter()
            .filter(|e| matches!(e.level, Level::Warn | Level::Error))
    }

    /// The log, one event per line.
    pub fn log_text(&self) -> String {
        let lines: Vec<String> = self
            .log
            .iter()
            .map(|e| {
                format!(
                    "[{:8.3}s {:>5} {}] {}",
                    e.at,
                    e.level.lower(),
                    e.stage,
                    e.message
                )
            })
            .collect();
        lines.join("\n")
    }
}

struct Active {
    start: Instant,
    run: Run,
}

thread_local! {
    static CURRENT: RefCell<Option<Active>> = const { RefCell::new(None) };
}

/// A recording belongs to the calling thread. Leaving the scope restores
/// the enclosing run even when assembly fails or the mesher unwinds.
#[must_use]
pub struct Recording {
    previous: Option<Active>,
    thread: std::marker::PhantomData<*const ()>,
}

impl Recording {
    pub fn start() -> Self {
        if let Some(v) = std::env::var_os("RSMSH_LOG") {
            set_level(Level::parse(&v.to_string_lossy()));
        }
        let previous = CURRENT.replace(Some(Active {
            start: Instant::now(),
            run: Run::default(),
        }));
        Self {
            previous,
            thread: std::marker::PhantomData,
        }
    }

    pub fn finish(self) -> Run {
        let Active { start, mut run } = CURRENT.take().expect("active meshing run");
        run.millis = start.elapsed().as_millis() as u64;
        run
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        CURRENT.set(self.previous.take());
    }
}

fn update(f: impl FnOnce(&mut Run)) {
    CURRENT.with_borrow_mut(|current| {
        if let Some(active) = current {
            f(&mut active.run);
        }
    });
}

/// Minimum level to print live, for the whole process (the worker threads
/// of a mesh print too): 0 silent, else the level's rank plus one. The
/// records stay per thread.
static THRESHOLD: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Sets the live-print threshold: `Some(level)` prints events at or above
/// `level`; `None` is silent.
pub fn set_level(level: Option<Level>) {
    let rank = level.map_or(0, |l| l as u8 + 1);
    THRESHOLD.store(rank, std::sync::atomic::Ordering::Relaxed);
}

/// The current live-print threshold (`None` = silent).
pub fn level() -> Option<Level> {
    match THRESHOLD.load(std::sync::atomic::Ordering::Relaxed) {
        1 => Some(Level::Debug),
        2 => Some(Level::Info),
        3 => Some(Level::Warn),
        4 => Some(Level::Error),
        _ => None,
    }
}

fn elapsed() -> f64 {
    CURRENT.with_borrow(|s| s.as_ref().map_or(0.0, |a| a.start.elapsed().as_secs_f64()))
}

/// Records a leveled event (and prints it live when at/above the threshold)
/// and passes it on as a message to the current rsprobe scope.
pub fn event(level: Level, stage: &str, message: impl Into<String>) {
    let message = message.into();
    match level {
        Level::Debug => rsprobe::debug!("{stage}: {message}"),
        Level::Info => rsprobe::info!("{stage}: {message}"),
        Level::Warn => rsprobe::warn!("{stage}: {message}"),
        Level::Error => rsprobe::error!("{stage}: {message}"),
    }
    keep(level, stage, message);
}

/// Records an event in this log only (and prints it live when at/above the
/// threshold).
fn keep(level: Level, stage: &str, message: String) {
    let at = elapsed();
    if self::level().is_some_and(|thr| level >= thr) {
        eprintln!("[{at:8.3}s {:>5} {stage}] {message}", level.tag());
    }
    update(|run| {
        run.log.push(Event {
            level,
            stage: stage.to_string(),
            message,
            at,
        })
    });
}

/// Debug-level event (fine detail; shown only at the `debug` threshold).
pub fn debug(stage: &str, message: impl Into<String>) {
    event(Level::Debug, stage, message);
}

/// Info-level event.
pub fn info(stage: &str, message: impl Into<String>) {
    event(Level::Info, stage, message);
}

/// Warning-level event.
pub fn warn(stage: &str, message: impl Into<String>) {
    event(Level::Warn, stage, message);
}

fn accumulate(items: &mut Vec<(String, f64)>, key: &str, value: f64, combine: fn(f64, f64) -> f64) {
    match items.iter_mut().find(|(name, _)| name == key) {
        Some((_, current)) => *current = combine(*current, value),
        None => items.push((key.to_owned(), value)),
    }
}

fn timing(name: &str, seconds: f64) {
    update(|run| {
        accumulate(&mut run.timings, name, seconds, std::ops::Add::add);
        if let Some(peak) = crate::mem::take_peak() {
            accumulate(
                &mut run.metrics,
                &format!("mem.{name}"),
                peak as f64 / (1 << 20) as f64,
                f64::max,
            );
        }
        if let Some(calls) = crate::mem::take_calls() {
            accumulate(
                &mut run.metrics,
                &format!("allocs.{name}"),
                calls as f64,
                std::ops::Add::add,
            );
        }
    });
    keep(Level::Info, name, format!("{seconds:.3}s"));
}

/// Where the heap is counted (see [`crate::mem`]), records the heap in use
/// now as `heap.<name>` (MB): what a stage leaves behind.
pub fn heap(name: &str) {
    if let Some(used) = crate::mem::used() {
        stat(&format!("heap.{name}"), used as f64 / (1 << 20) as f64);
    }
}

/// Records a named statistic (count, size, etc.), in call order.
pub fn stat(name: &str, value: f64) {
    update(|run| run.metrics.push((name.to_owned(), value)));
}

/// The guard records the duration on exit, including early returns.
#[must_use = "the stage ends when its guard drops"]
pub struct Stage<G> {
    name: &'static str,
    start: Instant,
    _scope: G,
}

impl<G> Stage<G> {
    #[doc(hidden)]
    pub fn new(name: &'static str, scope: G) -> Stage<G> {
        Stage {
            name,
            start: Instant::now(),
            _scope: scope,
        }
    }
}

impl<G> Drop for Stage<G> {
    fn drop(&mut self) {
        timing(self.name, self.start.elapsed().as_secs_f64());
    }
}

/// Each stage contributes to the run timings and opens a scope in rsprobe.
#[macro_export]
macro_rules! stage {
    ($name:literal) => {
        $crate::log::Stage::new($name, $crate::log::rsprobe::scope!(DEBUG, $name))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_order_and_parse() {
        assert!(Level::Debug < Level::Info);
        assert!(Level::Info < Level::Warn);
        assert!(Level::Warn < Level::Error);
        assert_eq!(Level::parse("debug"), Some(Level::Debug));
        assert_eq!(Level::parse("1"), Some(Level::Info));
        assert_eq!(Level::parse("WARN"), Some(Level::Warn));
        assert_eq!(Level::parse("off"), None);
        assert_eq!(Level::Warn.tag(), "WARN");
        assert_eq!(Level::Warn.lower(), "warn");
    }

    #[test]
    fn an_aborted_call_restores_the_parent_recording() {
        let outer = Recording::start();
        stat("before", 1.0);
        {
            let _inner = Recording::start();
            stat("discarded", 2.0);
        }
        stat("after", 3.0);
        assert_eq!(
            outer.finish().metrics,
            [("before".to_owned(), 1.0), ("after".to_owned(), 3.0)]
        );
    }

    #[test]
    fn collects_and_filters() {
        let run = Recording::start();
        set_level(Some(Level::Warn));
        timing("mesh.x", 0.5);
        timing("mesh.y", 0.25);
        timing("mesh.x", 0.25);
        warn("metrics", "a sliver survived");
        let Run {
            timings,
            metrics: stats,
            log: events,
            ..
        } = run.finish();
        assert_eq!(
            timings,
            vec![("mesh.x".to_string(), 0.75), ("mesh.y".to_string(), 0.25)]
        );
        assert!(stats.is_empty());
        // All events are collected regardless of the print threshold.
        assert_eq!(events.len(), 4);
        assert_eq!(events[3].level, Level::Warn);
    }

    #[test]
    fn a_stage_guard_adds_to_the_timings() {
        let run = Recording::start();
        {
            let _s = crate::stage!("mesh.z");
        }
        timing("mesh.z", 0.5);
        let Run {
            timings,
            log: events,
            ..
        } = run.finish();
        assert_eq!(timings.len(), 1);
        assert_eq!(timings[0].0, "mesh.z");
        assert!(timings[0].1 >= 0.5);
        assert_eq!(events.len(), 2);
    }
}
