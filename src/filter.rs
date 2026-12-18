#![forbid(unsafe_code)]

use std::collections::VecDeque;

pub const DEFAULT_LOCK_MS: i32 = 1200;
pub const MIN_ADAPTIVE_MS: i32 = 60;
pub const MAX_ADAPTIVE_MS: i32 = 300;
pub const SUSTAINED_REVERSAL_GAP_MS: i64 = 180;
pub const SUSTAINED_REVERSAL_TICKS: usize = 5;
pub const SWITCH_REVERSAL_TICKS: usize = 3;
pub const POST_PAUSE_REVERSAL_TICKS: usize = 3;
pub const CUMULATIVE_REVERSAL_TICKS: usize = 7;
pub const CONFIDENCE_TICKS: usize = 3;
pub const HOLD_CONFIRM_MS: i64 = 85;
pub const POST_PAUSE_GUARD_MS: i64 = 125;
pub const SWIPE_GAP_MS: i64 = 150;
pub const RESET_ZONE_MS: i64 = 500;
pub const SWIPE_FINISH_MS: i64 = 110;
pub const SWIPE_TARGET_TICKS: usize = 6;
pub const MAX_SWIPE_TOPUP_TICKS: usize = 3;
pub const HISTORY_CAPACITY: usize = 100;
pub const BOUNCE_SAMPLE_CAPACITY: usize = 32;

#[derive(Clone, Debug)]
pub struct WheelEvent {
    pub sequence: u64,
    pub time_ms: i64,
    pub direction: i32,
    pub delta: i32,
    pub since_prev_raw_ms: i64,
    pub opposition_gap_ms: i32,
    pub lock_ms: i32,
    pub outcome: String,
    pub confirmed_bounce: bool,
    pub instant_converted: bool,
}

#[derive(Clone, Debug)]
struct PendingItem {
    history_seq: u64,
    delta: i32,
    opposition_gap_ms: i32,
    instant_converted: bool,
}

pub struct ScrollFilter {
    pub adaptive_mode: bool,
    pub forward_convert_mode: bool,
    pub swipe_fill_mode: bool,
    pub manual_lock_ms: i32,
    pub adaptive_lock_ms: i32,
    last_accepted_dir: i32,
    last_accepted_at: i64,
    dir_confidence_ticks: usize,
    cumulative_opposite_ticks: usize,
    same_dir_streak: usize,
    swipe_ticks: usize,
    swipe_real_ticks: usize,
    swipe_had_glitch: bool,
    swipe_last_at: i64,
    swipe_last_abs_delta: i32,
    last_raw_at: i64,
    pending: Vec<PendingItem>,
    pending_dir: i32,
    pending_at: i64,
    pending_after_pause: bool,
    pending_first_gap_ms: i64,
    injections: VecDeque<i32>,
    history: VecDeque<WheelEvent>,
    bounce_samples: VecDeque<i32>,
    event_seq: u64,
    pub total_events: u64,
    pub total_blocked: u64,
    pub total_converted: u64,
    pub total_confirmed_bounces: u64,
    pub total_sustained_reversals: u64,
}

impl ScrollFilter {
    pub fn new(adaptive_mode: bool, manual_lock_ms: i32, forward_convert_mode: bool) -> Self {
        Self {
            adaptive_mode,
            forward_convert_mode,
            swipe_fill_mode: false,
            manual_lock_ms,
            adaptive_lock_ms: 250,
            last_accepted_dir: 0,
            last_accepted_at: 0,
            dir_confidence_ticks: 0,
            cumulative_opposite_ticks: 0,
            same_dir_streak: 0,
            swipe_ticks: 0,
            swipe_real_ticks: 0,
            swipe_had_glitch: false,
            swipe_last_at: 0,
            swipe_last_abs_delta: 120,
            last_raw_at: 0,
            pending: Vec::with_capacity(4),
            pending_dir: 0,
            pending_at: 0,
            pending_after_pause: false,
            pending_first_gap_ms: 0,
            injections: VecDeque::with_capacity(16),
            history: VecDeque::with_capacity(HISTORY_CAPACITY),
            bounce_samples: VecDeque::with_capacity(BOUNCE_SAMPLE_CAPACITY),
            event_seq: 0,
            total_events: 0,
            total_blocked: 0,
            total_converted: 0,
            total_confirmed_bounces: 0,
            total_sustained_reversals: 0,
        }
    }

    pub fn active_lock_ms(&self) -> i32 {
        if self.adaptive_mode {
            self.adaptive_lock_ms
        } else {
            self.manual_lock_ms
        }
    }

    pub fn reset_direction_state(&mut self) {
        self.last_accepted_dir = 0;
        self.last_accepted_at = 0;
        self.dir_confidence_ticks = 0;
        self.cumulative_opposite_ticks = 0;
        self.same_dir_streak = 0;
        self.reset_swipe_state();
        self.injections.clear();
        self.clear_pending();
    }

    fn reset_swipe_state(&mut self) {
        self.swipe_ticks = 0;
        self.swipe_real_ticks = 0;
        self.swipe_had_glitch = false;
        self.swipe_last_at = 0;
    }

    fn needs_swipe_topup(&self) -> bool {
        self.swipe_fill_mode
            && self.forward_convert_mode
            && self.swipe_had_glitch
            && self.swipe_real_ticks > 0
            && self.last_accepted_dir != 0
            && self.swipe_ticks > 0
            && self.swipe_ticks < SWIPE_TARGET_TICKS
    }

    pub fn reset_diagnostics(&mut self) {
        self.history.clear();
        self.bounce_samples.clear();
        self.total_events = 0;
        self.total_blocked = 0;
        self.total_converted = 0;
        self.total_confirmed_bounces = 0;
        self.total_sustained_reversals = 0;
        self.adaptive_lock_ms = 250;
        self.last_raw_at = 0;
        self.injections.clear();
        self.clear_pending();
    }

    pub fn has_pending_work(&self) -> bool {
        !self.pending.is_empty() || !self.injections.is_empty() || self.needs_swipe_topup()
    }

    pub fn next_hold_wait_ms(&self, now: i64) -> Option<u32> {
        let pending_wait = if self.pending.is_empty() {
            None
        } else {
            let limit = if self.pending_after_pause {
                POST_PAUSE_GUARD_MS
            } else {
                HOLD_CONFIRM_MS
            };
            let rem = limit - (now - self.pending_at);
            Some(if rem <= 0 { 0 } else { rem as u32 })
        };
        let topup_wait = if self.needs_swipe_topup() {
            let rem = SWIPE_FINISH_MS - (now - self.swipe_last_at);
            Some(if rem <= 0 { 0 } else { rem as u32 })
        } else {
            None
        };
        match (pending_wait, topup_wait) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }

    pub fn drain_injections(&mut self) -> Vec<i32> {
        self.injections.drain(..).collect()
    }

    pub fn resolve_expired(&mut self, now: i64) {
        let limit = if self.pending_after_pause {
            POST_PAUSE_GUARD_MS
        } else {
            HOLD_CONFIRM_MS
        };
        if !self.pending.is_empty() && now - self.pending_at >= limit {
            self.flush_pending_on_expiry();
        }
        if self.pending.is_empty()
            && self.needs_swipe_topup()
            && now - self.swipe_last_at >= SWIPE_FINISH_MS
        {
            let missing = (SWIPE_TARGET_TICKS - self.swipe_ticks).min(MAX_SWIPE_TOPUP_TICKS);
            let step = self.last_accepted_dir * self.swipe_last_abs_delta.max(1);
            for _ in 0..missing {
                self.injections.push_back(step);
                self.total_converted += 1;
            }
            self.swipe_ticks += missing;
            self.swipe_had_glitch = false;
        }
    }

    /// Returns `true` if the raw wheel event should be suppressed from passing directly.
    pub fn process_wheel(&mut self, delta: i32, now: i64) -> bool {
        let direction = delta.signum();
        if direction == 0 {
            return false;
        }

        self.resolve_expired(now);
        let since_prev_raw = if self.last_raw_at == 0 {
            0
        } else {
            now - self.last_raw_at
        };
        let is_new_swipe = self.swipe_last_at == 0 || now - self.swipe_last_at >= SWIPE_GAP_MS;
        if is_new_swipe {
            self.swipe_ticks = 0;
            self.swipe_real_ticks = 0;
            self.swipe_had_glitch = false;
        }
        self.swipe_last_at = now;
        self.swipe_last_abs_delta = delta.abs();
        let active_lock = self.active_lock_ms();
        self.event_seq += 1;
        let seq = self.event_seq;
        self.last_raw_at = now;
        self.total_events += 1;

        let mut ev = WheelEvent {
            sequence: seq,
            time_ms: now,
            direction,
            delta,
            since_prev_raw_ms: since_prev_raw,
            opposition_gap_ms: 0,
            lock_ms: active_lock,
            outcome: String::new(),
            confirmed_bounce: false,
            instant_converted: false,
        };

        let mut block = false;

        if self.last_accepted_dir == 0 {
            ev.outcome = "accepted: initial".to_string();
            self.accept_direction(direction, now, 1, true);
            self.swipe_ticks += 1;
            self.swipe_real_ticks += 1;
        } else if direction == self.last_accepted_dir {
            if !self.pending.is_empty() {
                self.flush_pending_as_glitch(true);
            }
            ev.outcome = "accepted: continuing".to_string();
            self.accept_direction(direction, now, 1, false);
            self.swipe_ticks += 1;
            self.swipe_real_ticks += 1;
        } else {
            self.same_dir_streak = 0;
            let since_accepted = now - self.last_accepted_at;
            ev.opposition_gap_ms = since_accepted.clamp(0, i32::MAX as i64) as i32;

            // If the previous direction was never confirmed (e.g. a lone post-pause tick),
            // never trap the user by flipping opposite ticks backwards — let them switch freely.
            if self.dir_confidence_ticks < CONFIDENCE_TICKS && since_accepted >= HOLD_CONFIRM_MS {
                self.clear_pending();
                ev.outcome = "accepted: unconfirmed direction override".to_string();
                self.accept_direction(direction, now, 1, true);
                self.swipe_ticks = 1;
                self.swipe_real_ticks = 1;
                self.swipe_had_glitch = false;
            } else if since_accepted >= active_lock as i64 && self.pending.is_empty() {
                self.pending.push(PendingItem {
                    history_seq: seq,
                    delta,
                    opposition_gap_ms: ev.opposition_gap_ms,
                    instant_converted: false,
                });
                self.pending_dir = direction;
                self.pending_at = now;
                self.pending_after_pause = true;
                self.pending_first_gap_ms = since_accepted;
                ev.outcome = "HELD: post-pause guard".to_string();
                self.total_blocked += 1;
                block = true;
            } else {
                if !self.pending.is_empty()
                    && (self.pending_dir != direction
                        || now - self.pending_at > SUSTAINED_REVERSAL_GAP_MS)
                {
                    self.flush_pending_on_expiry();
                }
                if self.pending.is_empty() {
                    self.pending_first_gap_ms = since_prev_raw;
                }

                self.cumulative_opposite_ticks += 1;
                let required_ticks = if self.pending_after_pause {
                    POST_PAUSE_REVERSAL_TICKS
                } else if self.pending_first_gap_ms >= RESET_ZONE_MS {
                    SWITCH_REVERSAL_TICKS
                } else {
                    SUSTAINED_REVERSAL_TICKS
                };
                let new_count = self.pending.len() + 1;
                let break_by_cumulative =
                    !self.pending_after_pause && self.cumulative_opposite_ticks >= CUMULATIVE_REVERSAL_TICKS;

                if new_count >= required_ticks || break_by_cumulative {
                    self.injections.clear();
                    let held_items: Vec<PendingItem> = self.pending.drain(..).collect();
                    let held_len = held_items.len();
                    for item in held_items {
                        self.update_history_outcome(item.history_seq, "REPLAYED: reversal lead-in", false);
                        self.injections.push_back(item.delta);
                    }
                    let was_after_pause = self.pending_after_pause;
                    self.clear_pending();
                    ev.outcome = if was_after_pause {
                        "accepted: reversal after pause".to_string()
                    } else if break_by_cumulative && new_count < required_ticks {
                        "accepted: multi-swipe reversal".to_string()
                    } else {
                        "accepted: sustained reversal".to_string()
                    };
                    self.total_sustained_reversals += 1;
                    // Post-pause reversal starts at held+1 ticks (needs 3 total for full lock confidence)
                    let seed_ticks = if was_after_pause { held_len + 1 } else { CONFIDENCE_TICKS };
                    self.accept_direction(direction, now, seed_ticks, true);
                    self.swipe_ticks = held_len + 1;
                    self.swipe_real_ticks = held_len + 1;
                    self.swipe_had_glitch = false;
                } else if !self.pending_after_pause
                    && new_count == 1
                    && self.swipe_real_ticks >= 2
                    && self.cumulative_opposite_ticks < 3
                    && self.forward_convert_mode
                    && self.last_accepted_dir != 0
                {
                    self.injections
                        .push_back(self.last_accepted_dir * delta.abs());
                    ev.instant_converted = true;
                    self.total_converted += 1;
                    self.swipe_ticks += 1;
                    self.swipe_had_glitch = true;
                    ev.outcome = format!("CONVERTED: instant forward (1/{})", required_ticks);
                    self.total_blocked += 1;
                    block = true;
                    self.pending.push(PendingItem {
                        history_seq: seq,
                        delta,
                        opposition_gap_ms: ev.opposition_gap_ms,
                        instant_converted: true,
                    });
                    self.pending_dir = direction;
                    self.pending_at = now;
                } else {
                    ev.outcome = format!("HELD: pending ({}/{})", new_count, required_ticks);
                    self.total_blocked += 1;
                    block = true;
                    self.pending.push(PendingItem {
                        history_seq: seq,
                        delta,
                        opposition_gap_ms: ev.opposition_gap_ms,
                        instant_converted: false,
                    });
                    self.pending_dir = direction;
                    self.pending_at = now;
                }
            }
        }

        if self.history.len() == HISTORY_CAPACITY {
            self.history.pop_front();
        }
        self.history.push_back(ev);
        block
    }

    pub fn build_diagnostics_report(&mut self, now: i64, hook_recoveries: u64) -> String {
        self.resolve_expired(now);
        let active_lock = self.active_lock_ms();
        let mut events_in_last_sec = 0usize;
        let mut recent_confirmed = 0usize;
        let mut recent_caught = 0usize;

        for item in &self.history {
            if now - item.time_ms <= 1000 {
                events_in_last_sec += 1;
            }
            if item.confirmed_bounce {
                recent_confirmed += 1;
            }
            if item.outcome.starts_with("BLOCKED") || item.outcome.starts_with("CONVERTED") {
                recent_caught += 1;
            }
        }

        let (median_bounce, worst_bounce) = if self.bounce_samples.is_empty() {
            (None, None)
        } else {
            let mut s: Vec<i32> = self.bounce_samples.iter().copied().collect();
            s.sort_unstable();
            (Some(s[s.len() / 2]), Some(s[s.len() - 1]))
        };

        let hist_len = self.history.len();
        let jank_pct = if hist_len == 0 {
            0.0
        } else {
            recent_confirmed as f64 * 100.0 / hist_len as f64
        };

        let mut out = String::with_capacity(8192);
        out.push_str("TRUE MOUSE SCROLL - LIVE SCROLL LOG\r\n");
        out.push_str("=====================================\r\n");
        out.push_str(&format!(
            "Mode:                 {}{}\r\n",
            if self.adaptive_mode { "Auto-adjust" } else { "Fixed wait" },
            if self.forward_convert_mode { " + Auto-fix wrong ticks" } else { " (Block only)" }
        ));
        out.push_str(&format!(
            "Wait time:            {:.1} sec ({} ms)\r\n",
            active_lock as f64 / 1000.0,
            active_lock
        ));
        out.push_str(&format!(
            "Bounce samples:       {} (5 needed for auto-adjust)\r\n",
            self.bounce_samples.len()
        ));
        out.push_str(&format!(
            "Median bounce timing: {}\r\n",
            median_bounce.map_or_else(|| "n/a".to_string(), |v| format!("{} ms", v))
        ));
        out.push_str(&format!(
            "Worst bounce timing:  {}\r\n",
            worst_bounce.map_or_else(|| "n/a".to_string(), |v| format!("{} ms", v))
        ));
        out.push_str(&format!("Current raw rate:     {} events/second\r\n", events_in_last_sec));
        out.push_str(&format!("Events since reset:   {}\r\n", self.total_events));
        out.push_str(&format!("Glitches caught:      {}\r\n", self.total_blocked));
        out.push_str(&format!("Auto-fixed forward:   {}\r\n", self.total_converted));
        out.push_str(&format!("Confirmed bounces:    {}\r\n", self.total_confirmed_bounces));
        out.push_str(&format!("Fast reversals:       {}\r\n", self.total_sustained_reversals));
        out.push_str(&format!("Hook recoveries:      {}\r\n", hook_recoveries));
        out.push_str(&format!(
            "Recent glitch rate:   {:.1}% (confirmed bounces / last {})\r\n",
            jank_pct, hist_len
        ));
        out.push_str(&format!("Recent caught:        {} / {}\r\n\r\n", recent_caught, hist_len));
        out.push_str("The newest event is shown first. History exists only in memory.\r\n");
        out.push_str("SEQ     AGE      DIR   DELTA  GAP    WAIT   RESULT\r\n");
        out.push_str("---------------------------------------------------------------\r\n");

        for item in self.history.iter().rev() {
            let age = format_age(now - item.time_ms);
            let dir = if item.direction > 0 { "UP" } else { "DOWN" };
            let gap = format!("{}ms", item.since_prev_raw_ms);
            let wait = format!("{}ms", item.lock_ms);
            out.push_str(&format!(
                "{:>6}  {:>7}  {:<4}  {:>5}  {:>6}  {:>6}  {}\r\n",
                item.sequence, age, dir, item.delta, gap, wait, item.outcome
            ));
        }

        out
    }

    fn accept_direction(&mut self, direction: i32, now: i64, ticks: usize, reset_cumulative: bool) {
        if self.last_accepted_dir == direction {
            self.dir_confidence_ticks = self.dir_confidence_ticks.saturating_add(ticks);
            self.same_dir_streak = self.same_dir_streak.saturating_add(ticks);
            if reset_cumulative || self.same_dir_streak >= 2 {
                self.cumulative_opposite_ticks = 0;
            } else {
                self.cumulative_opposite_ticks = self.cumulative_opposite_ticks.saturating_sub(1);
            }
        } else {
            self.last_accepted_dir = direction;
            self.dir_confidence_ticks = ticks;
            self.same_dir_streak = ticks;
            self.cumulative_opposite_ticks = 0;
        }
        self.last_accepted_at = now;
    }

    fn clear_pending(&mut self) {
        self.pending.clear();
        self.pending_dir = 0;
        self.pending_at = 0;
        self.pending_after_pause = false;
        self.pending_first_gap_ms = 0;
    }

    fn flush_pending_on_expiry(&mut self) {
        if self.pending_after_pause {
            let items: Vec<PendingItem> = self.pending.drain(..).collect();
            let count = items.len();
            let new_dir = self.pending_dir;
            let new_at = self.pending_at;
            for item in items {
                self.injections.push_back(item.delta);
                self.update_history_outcome(item.history_seq, "RELEASED: reversal after pause", false);
            }
            self.accept_direction(new_dir, new_at, count, true);
            self.swipe_ticks = count;
            self.swipe_real_ticks = count;
            self.swipe_had_glitch = false;
            self.clear_pending();
        } else {
            self.flush_pending_as_glitch(false);
        }
    }

    fn flush_pending_as_glitch(&mut self, confirmed_by_return: bool) {
        let items: Vec<PendingItem> = self.pending.drain(..).collect();
        let first_gap = self.pending_first_gap_ms;
        let item_count = items.len();
        for item in items {
            if self.forward_convert_mode && self.last_accepted_dir != 0 {
                if !item.instant_converted {
                    if confirmed_by_return
                        || (first_gap < RESET_ZONE_MS && self.cumulative_opposite_ticks <= 4)
                        || (item_count <= 2 && self.swipe_real_ticks > 0)
                    {
                        self.injections
                            .push_back(self.last_accepted_dir * item.delta.abs());
                        self.total_converted += 1;
                        self.swipe_ticks += 1;
                    }
                }
                self.swipe_had_glitch = true;
                let text = if confirmed_by_return {
                    "CONVERTED: confirmed bounce"
                } else {
                    "CONVERTED: glitch forward"
                };
                self.update_history_outcome(item.history_seq, text, confirmed_by_return);
            } else {
                let text = if confirmed_by_return {
                    "BLOCKED: confirmed bounce"
                } else {
                    "BLOCKED: unconfirmed reversal"
                };
                self.update_history_outcome(item.history_seq, text, confirmed_by_return);
            }

            if confirmed_by_return {
                self.total_confirmed_bounces += 1;
                self.add_bounce_sample(item.opposition_gap_ms);
            }
        }
        self.clear_pending();
    }

    fn update_history_outcome(&mut self, seq: u64, outcome: &str, confirmed_bounce: bool) {
        if let Some(ev) = self.history.iter_mut().rev().find(|e| e.sequence == seq) {
            ev.outcome = outcome.to_string();
            if confirmed_bounce {
                ev.confirmed_bounce = true;
            }
        }
    }

    fn add_bounce_sample(&mut self, ms: i32) {
        if !(0..=MAX_ADAPTIVE_MS).contains(&ms) {
            return;
        }
        if self.bounce_samples.len() == BOUNCE_SAMPLE_CAPACITY {
            self.bounce_samples.pop_front();
        }
        self.bounce_samples.push_back(ms);

        if self.bounce_samples.len() >= 5 {
            let mut sorted: Vec<i32> = self.bounce_samples.iter().copied().collect();
            sorted.sort_unstable();
            let pct_idx = ((sorted.len() as f64 * 0.90).ceil() as isize - 1).max(0) as usize;
            let target = sorted[pct_idx] + 25;
            self.adaptive_lock_ms = target.clamp(MIN_ADAPTIVE_MS, MAX_ADAPTIVE_MS);
        }
    }
}

fn format_age(ms: i64) -> String {
    if ms < 1000 {
        format!("{}ms", ms)
    } else if ms < 60_000 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else {
        format!("{:.1}m", ms as f64 / 60_000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_direction_passes_immediately() {
        let mut f = ScrollFilter::new(false, 250, true);
        assert!(!f.process_wheel(-120, 100));
        assert!(!f.process_wheel(-120, 108));
        assert!(f.drain_injections().is_empty());
    }

    #[test]
    fn isolated_reverse_tick_converts_instantly_with_zero_delay() {
        let mut f = ScrollFilter::new(false, 1200, true);
        f.process_wheel(-120, 80);
        f.process_wheel(-120, 100);
        assert!(f.process_wheel(120, 140));
        assert_eq!(f.drain_injections(), vec![-120]);
        assert!(!f.process_wheel(-120, 148));
        assert_eq!(f.total_confirmed_bounces, 1);
        assert!(f.drain_injections().is_empty());
    }

    fn seed_confident_swipe(f: &mut ScrollFilter, delta: i32, end_ms: i64) {
        f.process_wheel(delta, end_ms - 30);
        f.process_wheel(delta, end_ms - 15);
        f.process_wheel(delta, end_ms);
        let _ = f.drain_injections();
    }

    #[test]
    fn double_tick_glitch_converts_1_for_1_without_flipping() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // Mid-swipe glitch (gap 40ms < 150ms): tick 1 converts immediately, tick 2 held until return tick
        assert!(f.process_wheel(-120, 140));
        assert_eq!(f.drain_injections(), vec![120]);
        assert!(f.process_wheel(-120, 165));
        assert!(f.drain_injections().is_empty());
        assert!(!f.process_wheel(120, 200));
        assert_eq!(f.drain_injections(), vec![120]);
    }

    #[test]
    fn sustained_5_tick_reversal_replays_lead_in() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        // New swipe (gap 300ms >= 150ms): holds tick 1 cleanly instead of jerking backwards!
        assert!(f.process_wheel(120, 400));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(120, 420));
        assert!(f.process_wheel(120, 440));
        assert!(f.process_wheel(120, 460));
        assert!(!f.process_wheel(120, 480));
        assert_eq!(f.total_sustained_reversals, 1);
        assert_eq!(f.drain_injections(), vec![120, 120, 120, 120]);
    }

    #[test]
    fn quadruple_tick_glitch_burst_converts_forward_without_freezing() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // Reproduces real 4-tick wrong-way burst inside reset zone (gap 300ms < 500ms)
        assert!(f.process_wheel(-120, 400));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(-120, 410));
        assert!(f.process_wheel(-120, 433));
        assert!(f.process_wheel(-120, 455));
        assert!(f.drain_injections().is_empty());
        // Converts forward instead of freezing, and stays locked UP
        f.resolve_expired(550);
        assert_eq!(f.drain_injections(), vec![120, 120, 120, 120]);
        assert!(!f.process_wheel(120, 750));
    }

    #[test]
    fn slow_reversal_after_pause_releases_cleanly() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        assert!(f.process_wheel(120, 1350));
        f.resolve_expired(1480);
        assert_eq!(f.drain_injections(), vec![120]);
    }

    #[test]
    fn post_pause_96ms_glitch_is_caught_by_125ms_guard() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        assert!(f.process_wheel(120, 1600));
        assert!(!f.process_wheel(-120, 1696));
        assert_eq!(f.drain_injections(), vec![-120]);
    }

    #[test]
    fn swipe_fill_tops_up_short_glitched_swipe_to_target_6() {
        let mut f = ScrollFilter::new(false, 1200, true);
        f.swipe_fill_mode = true;
        seed_confident_swipe(&mut f, -120, 100);
        // Reproduces real Swipe 2: DN(0ms), UP(64ms), UP(96ms) after 800ms pause
        assert!(!f.process_wheel(-120, 900));
        assert!(f.process_wheel(120, 964));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(120, 996));
        assert!(f.drain_injections().is_empty());
        // 85ms later: both UP notches convert forward (total 3 notches so far)
        f.resolve_expired(1085);
        assert_eq!(f.drain_injections(), vec![-120, -120]);
        // 110ms after last tick: swipe finished short with real DN tick -> top up +3 notches
        f.resolve_expired(1110);
        assert_eq!(f.drain_injections(), vec![-120, -120, -120]);
    }

    #[test]
    fn swipe_fill_never_amplifies_pure_opposite_reversal_attempt() {
        let mut f = ScrollFilter::new(false, 1200, true);
        f.swipe_fill_mode = true;
        seed_confident_swipe(&mut f, 120, 100);
        // User pauses >= 500ms (switch zone) and starts scrolling DOWN (3 ticks)
        assert!(f.process_wheel(-120, 650));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(-120, 670));
        assert!(f.drain_injections().is_empty());
        // 3rd tick in switch zone reverses immediately with ZERO backward UP ticks!
        assert!(!f.process_wheel(-120, 690));
        assert_eq!(f.drain_injections(), vec![-120, -120]);
    }

    #[test]
    fn single_stray_glitch_does_not_wipe_reversal_progress() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // 4 DOWN ticks trying to reverse
        assert!(f.process_wheel(-120, 300));
        assert!(f.process_wheel(-120, 320));
        assert!(f.process_wheel(-120, 340));
        assert!(f.process_wheel(-120, 360));
        f.resolve_expired(460);
        let _ = f.drain_injections();
        // 1 stray UP glitch must only decrement cum_opp by 1 (4 -> 3, not 0)
        assert!(!f.process_wheel(120, 520));
        // Next 4 DOWN ticks (3 + 4 = 7) break lock cleanly
        assert!(f.process_wheel(-120, 700));
        assert!(f.process_wheel(-120, 720));
        assert!(f.process_wheel(-120, 740));
        assert!(!f.process_wheel(-120, 760));
    }

    #[test]
    fn swipe_fill_never_touches_clean_short_swipe() {
        let mut f = ScrollFilter::new(false, 1200, true);
        f.swipe_fill_mode = true;
        seed_confident_swipe(&mut f, -120, 100);
        assert!(!f.process_wheel(-120, 900));
        assert!(!f.process_wheel(-120, 920));
        assert!(!f.process_wheel(-120, 940));
        f.resolve_expired(1200);
        assert!(f.drain_injections().is_empty());
    }

    #[test]
    fn unconfirmed_post_pause_glitch_never_traps_next_swipe() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // Pause > 1.2s, broken encoder sends 2 wrong DOWN ticks that expire after 125ms
        assert!(f.process_wheel(-120, 3000));
        assert!(f.process_wheel(-120, 3025));
        f.resolve_expired(3160);
        let _ = f.drain_injections();
        // Next swipe UP must immediately override the unconfirmed DOWN direction (zero trap!)
        assert!(!f.process_wheel(120, 3300));
        assert!(f.drain_injections().is_empty());
    }

    #[test]
    fn multi_swipe_opposite_ticks_break_lock_by_7th_tick() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        // Swipe 1 UP (3 ticks)
        assert!(f.process_wheel(120, 300));
        assert!(f.process_wheel(120, 320));
        assert!(f.process_wheel(120, 340));
        f.resolve_expired(440);
        let _ = f.drain_injections();
        // Swipe 2 UP (3 ticks)
        assert!(f.process_wheel(120, 600));
        assert!(f.process_wheel(120, 620));
        assert!(f.process_wheel(120, 640));
        f.resolve_expired(740);
        let _ = f.drain_injections();
        // Swipe 3 UP: 7th cumulative opposite tick MUST break the DOWN lock immediately!
        assert!(!f.process_wheel(120, 900));
        assert!(!f.process_wheel(120, 920));
    }

    #[test]
    fn post_pause_double_tick_glitch_is_caught_before_real_tick() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // Reproduces real 2-tick post-pause glitch at t=15288ms followed 72ms later by real UP tick
        assert!(f.process_wheel(-120, 3000));
        assert!(f.process_wheel(-120, 3018));
        assert!(!f.process_wheel(120, 3090));
        assert_eq!(f.drain_injections(), vec![120, 120]);
    }

    #[test]
    fn post_pause_triple_tick_reverses_immediately() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        assert!(f.process_wheel(-120, 3000));
        assert!(f.process_wheel(-120, 3020));
        assert!(!f.process_wheel(-120, 3040));
        assert_eq!(f.drain_injections(), vec![-120, -120]);
    }

    #[test]
    fn slow_deliberate_reversal_never_trapped() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        assert!(f.process_wheel(-120, 500));
        f.resolve_expired(600);
        let _ = f.drain_injections();
        assert!(f.process_wheel(-120, 900));
        f.resolve_expired(1000);
        let _ = f.drain_injections();
        assert!(f.process_wheel(-120, 1310));
        f.resolve_expired(1440);
        assert_eq!(f.drain_injections(), vec![-120]);
    }

    #[test]
    fn adaptive_timing_learns_p90_plus_margin() {
        let mut f = ScrollFilter::new(true, 250, true);
        let mut now = 100;
        seed_confident_swipe(&mut f, -120, now);
        for gap in [40, 50, 60, 70, 80] {
            now += gap;
            assert!(f.process_wheel(120, now));
            now += 8;
            f.process_wheel(-120, now);
        }
        f.process_wheel(-120, now + 8);
        assert_eq!(f.active_lock_ms(), 105);
    }

    #[test]
    fn adaptive_timing_respects_bounds() {
        let mut f = ScrollFilter::new(true, 250, true);
        let mut now = 100;
        seed_confident_swipe(&mut f, -120, now);
        for _ in 0..5 {
            now += 8;
            f.process_wheel(120, now);
            now += 8;
            f.process_wheel(-120, now);
        }
        f.process_wheel(-120, now + 8);
        assert_eq!(f.active_lock_ms(), 60);

        let mut f2 = ScrollFilter::new(true, 250, true);
        now = 100;
        seed_confident_swipe(&mut f2, -120, now);
        for gap in [240, 260, 280] {
            for _ in 0..5 {
                now += gap;
                f2.process_wheel(120, now);
                now += 8;
                f2.process_wheel(-120, now);
            }
        }
        f2.process_wheel(-120, now + 8);
        assert_eq!(f2.active_lock_ms(), 300);
    }

    #[test]
    fn history_is_capped_at_100() {
        let mut f = ScrollFilter::new(false, 250, true);
        for i in 0..125 {
            f.process_wheel(-120, 100 + i * 8);
        }
        assert_eq!(f.history.len(), 100);
    }

    #[test]
    fn recorded_faulty_mouse_trace_replays_identically() {
        let csv = include_str!("../tests/traces/faulty-wheel-sample.csv");
        let mut f = ScrollFilter::new(false, 81, false);
        let mut now = 1000i64;
        let mut rows = 0;
        let mut emitted = 0;
        for raw_line in csv.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.to_ascii_lowercase().starts_with("gap_ms") {
                continue;
            }
            let parts: Vec<&str> = line.split(',').collect();
            now += parts[0].parse::<i64>().unwrap();
            let delta = parts[1].parse::<i32>().unwrap();
            let expected_blocked = parts[2].parse::<bool>().unwrap();
            let blocked = f.process_wheel(delta, now);
            if expected_blocked {
                assert!(blocked, "row {} false tick must be blocked", rows + 1);
            }
            if !blocked {
                emitted += 1;
            }
            emitted += f.drain_injections().len();
            rows += 1;
        }
        assert_eq!(rows, 27);
        assert_eq!(emitted, 25);
        f.process_wheel(-120, now + 8);
        assert_eq!(f.total_confirmed_bounces, 2);
    }
}
