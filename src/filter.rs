#![forbid(unsafe_code)]

use std::collections::VecDeque;

pub const DEFAULT_LOCK_MS: i32 = 1200;
pub const MIN_ADAPTIVE_MS: i32 = 60;
pub const MAX_ADAPTIVE_MS: i32 = 300;
pub const SUSTAINED_REVERSAL_GAP_MS: i64 = 180;
pub const SUSTAINED_REVERSAL_TICKS: usize = 4;
pub const RAPID_CADENCE_REVERSAL_TICKS: usize = 5;
pub const FAST_4_REVERSAL_MIN_GAP_MS: i64 = 320;
pub const INSTANT_RAPID_MAX_GAP_MS: i64 = 280;
pub const TOPUP_MAX_GAP_MS: i64 = 450;
pub const TOPUP_MIN_MEDIAN: usize = 4;
pub const TOPUP_SINGLE_SWIPE_MIN: usize = 4;
pub const TOPUP_MAX_TARGET: usize = 6;
pub const TOPUP_IDLE_MS: i64 = 30;
pub const TOPUP_PACE_MS: i64 = 4;
pub const RAPID_1TICK_TOPUP_MIN_WAIT_MS: i64 = 80;
pub const RECENT_SWIPES_CAPACITY: usize = 3;
const WHEEL_DELTA: i32 = 120;
pub const CRISP_INLINE_MIN_GAP_MS: i64 = 350;
pub const CRISP_INLINE_MAX_TICK_MS: i64 = 35;
pub const CRISP_4_INLINE_MIN_GAP_MS: i64 = 300;
pub const CRISP_4_INLINE_MAX_TICK_MS: i64 = 30;
pub const CRISP_3_EXPIRY_MIN_GAP_MS: i64 = 400;
pub const CRISP_TICK_MAX_GAP_MS: i64 = 45;
pub const SWITCH_REVERSAL_TICKS: usize = 3;
pub const TWO_TICK_SWITCH_MAX_GAP_MS: i64 = 120;
pub const POST_PAUSE_REVERSAL_TICKS: usize = 3;
pub const CUMULATIVE_REVERSAL_TICKS: usize = 6;
pub const CUMULATIVE_CRISP_EXPIRY_TICKS: usize = 5;
pub const CUMULATIVE_CRISP_MAX_GAP_MS: i64 = 45;
pub const CUMULATIVE_INLINE_MIN_TICKS: usize = 3;
pub const CONFIDENCE_TICKS: usize = 3;
pub const RAPID_HOLD_CONFIRM_MS: i64 = 45;
pub const RAPID_4TICK_HOLD_CONFIRM_MS: i64 = 65;
pub const HOLD_CONFIRM_MS: i64 = 75;
pub const SWITCH_HOLD_CONFIRM_MS: i64 = 115;
pub const POST_PAUSE_GUARD_MS: i64 = 105;
pub const PROBE_GUARD_MS: i64 = 100;
pub const PROBE_SECOND_TICK_MAX_GAP_MS: i64 = 75;
pub const PROBE_POST_PAUSE_SECOND_TICK_MAX_GAP_MS: i64 = 35;
pub const PROBE_TRIGGER_GAP_MS: i64 = 380;
pub const SLOW_READING_PROBE_GAP_MS: i64 = 700;
pub const SLOW_READING_TICK_MS: i64 = 35;
pub const SLOW_READING_MIN_SAMPLES: usize = 4;
pub const SLOW_READING_MIN_STREAK: usize = 8;
pub const RECENT_TICK_GAPS_CAPACITY: usize = 12;
pub const RWW_SWITCH_MIN_GAP_MS: i64 = 300;
pub const RWW_EXPIRY_MAX_TICK_GAP_MS: i64 = 50;
pub const SWIPE_GAP_MS: i64 = 150;
pub const RESET_ZONE_MS: i64 = 600;
pub const SWITCH_ZONE_MS: i64 = 450;
pub const RECOVERY_AFTER_PAUSE_MS: i64 = 1000;
pub const RECOVERY_MIN_GAP_MS: i64 = 65;
pub const RECOVERY_MAX_GAP_MS: i64 = 120;
pub const TIGHT_SECOND_TICK_MS: i64 = 35;
pub const WWR_CONSEC_MAX_SECOND_TICK_MS: i64 = 65;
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
struct ProbeItem {
    history_seq: u64,
    delta: i32,
    time_ms: i64,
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
    pub consistent_distance_mode: bool,
    pub manual_lock_ms: i32,
    pub adaptive_lock_ms: i32,
    last_accepted_dir: i32,
    last_accepted_at: i64,
    dir_confidence_ticks: usize,
    cumulative_opposite_ticks: usize,
    same_dir_streak: usize,
    swipe_real_ticks: usize,
    swipe_emitted_ticks: usize,
    swipe_had_glitch: bool,
    swipe_topup_done: bool,
    swipe_topup_emitted: bool,
    swipe_topup_credit: usize,
    swipe_second_tick_gap_ms: i64,
    phase_recovery_dir: i32,
    phase_recovery_count: usize,
    phase_recovery_swipe_counted: bool,
    swipe_was_rapid_reversal: bool,
    swipe_opp_ticks: usize,
    swipe_opp_dir: i32,
    swipe_opp_first_gap_ms: i64,
    swipe_rolled_back_cum: usize,
    cum_prior_at_swipe_start: usize,
    swipe_last_at: i64,
    swipe_start_gap_ms: i64,
    last_raw_at: i64,
    recent_clean_swipes: VecDeque<usize>,
    recent_tick_gaps: VecDeque<i64>,
    probe_items: Vec<ProbeItem>,
    probe_recovery_gap_ms: i64,
    pending: Vec<PendingItem>,
    pending_dir: i32,
    pending_at: i64,
    pending_after_pause: bool,
    pending_first_gap_ms: i64,
    pending_max_gap_ms: i64,
    injections: VecDeque<i32>,
    paced_topup: VecDeque<i32>,
    next_topup_at: i64,
    history: VecDeque<WheelEvent>,
    bounce_samples: VecDeque<i32>,
    event_seq: u64,
    pub total_events: u64,
    pub total_blocked: u64,
    pub total_converted: u64,
    pub total_distance_topups: u64,
    pub total_confirmed_bounces: u64,
    pub total_sustained_reversals: u64,
}

impl ScrollFilter {
    pub fn new(adaptive_mode: bool, manual_lock_ms: i32, forward_convert_mode: bool) -> Self {
        Self {
            adaptive_mode,
            forward_convert_mode,
            consistent_distance_mode: true,
            manual_lock_ms,
            adaptive_lock_ms: 250,
            last_accepted_dir: 0,
            last_accepted_at: 0,
            dir_confidence_ticks: 0,
            cumulative_opposite_ticks: 0,
            same_dir_streak: 0,
            swipe_real_ticks: 0,
            swipe_emitted_ticks: 0,
            swipe_had_glitch: false,
            swipe_topup_done: false,
            swipe_topup_emitted: false,
            swipe_topup_credit: 0,
            swipe_second_tick_gap_ms: i64::MAX,
            phase_recovery_dir: 0,
            phase_recovery_count: 0,
            phase_recovery_swipe_counted: false,
            swipe_was_rapid_reversal: false,
            swipe_opp_ticks: 0,
            swipe_opp_dir: 0,
            swipe_opp_first_gap_ms: 0,
            swipe_rolled_back_cum: 0,
            cum_prior_at_swipe_start: 0,
            swipe_last_at: 0,
            swipe_start_gap_ms: 0,
            last_raw_at: 0,
            recent_clean_swipes: VecDeque::with_capacity(RECENT_SWIPES_CAPACITY),
            recent_tick_gaps: VecDeque::with_capacity(RECENT_TICK_GAPS_CAPACITY),
            probe_items: Vec::with_capacity(2),
            probe_recovery_gap_ms: 0,
            pending: Vec::with_capacity(5),
            pending_dir: 0,
            pending_at: 0,
            pending_after_pause: false,
            pending_first_gap_ms: 0,
            pending_max_gap_ms: 0,
            injections: VecDeque::with_capacity(16),
            paced_topup: VecDeque::with_capacity(TOPUP_MAX_TARGET),
            next_topup_at: 0,
            history: VecDeque::with_capacity(HISTORY_CAPACITY),
            bounce_samples: VecDeque::with_capacity(BOUNCE_SAMPLE_CAPACITY),
            event_seq: 0,
            total_events: 0,
            total_blocked: 0,
            total_converted: 0,
            total_distance_topups: 0,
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
        self.swipe_real_ticks = 0;
        self.swipe_emitted_ticks = 0;
        self.swipe_had_glitch = false;
        self.swipe_topup_done = false;
        self.swipe_topup_emitted = false;
        self.swipe_topup_credit = 0;
        self.swipe_second_tick_gap_ms = i64::MAX;
        self.phase_recovery_dir = 0;
        self.phase_recovery_count = 0;
        self.phase_recovery_swipe_counted = false;
        self.swipe_was_rapid_reversal = false;
        self.swipe_opp_ticks = 0;
        self.swipe_opp_dir = 0;
        self.swipe_opp_first_gap_ms = 0;
        self.swipe_rolled_back_cum = 0;
        self.cum_prior_at_swipe_start = 0;
        self.swipe_last_at = 0;
        self.swipe_start_gap_ms = 0;
        self.recent_clean_swipes.clear();
        self.recent_tick_gaps.clear();
        self.clear_probe();
        self.injections.clear();
        self.clear_paced_topup();
        self.clear_pending();
    }

    pub fn reset_diagnostics(&mut self) {
        self.history.clear();
        self.bounce_samples.clear();
        self.total_events = 0;
        self.total_blocked = 0;
        self.total_converted = 0;
        self.total_distance_topups = 0;
        self.total_confirmed_bounces = 0;
        self.total_sustained_reversals = 0;
        self.adaptive_lock_ms = 250;
        self.last_raw_at = 0;
        self.clear_probe();
        self.injections.clear();
        self.clear_paced_topup();
        self.swipe_topup_done = true;
        self.swipe_topup_emitted = false;
        self.swipe_topup_credit = 0;
        self.swipe_second_tick_gap_ms = i64::MAX;
        self.phase_recovery_dir = 0;
        self.phase_recovery_count = 0;
        self.phase_recovery_swipe_counted = false;
        self.clear_pending();
    }

    pub fn topup_target(&self) -> Option<usize> {
        let len = self.recent_clean_swipes.len();
        if len == 0 {
            return None;
        }
        if len == 1 {
            let single = self.recent_clean_swipes[0];
            return if single >= TOPUP_SINGLE_SWIPE_MIN {
                Some(single.min(TOPUP_MAX_TARGET))
            } else {
                None
            };
        }
        let mut sorted: Vec<usize> = self.recent_clean_swipes.iter().copied().collect();
        sorted.sort_unstable();
        let median = sorted[sorted.len() / 2];
        if median < TOPUP_MIN_MEDIAN {
            None
        } else {
            Some(median.min(TOPUP_MAX_TARGET))
        }
    }

    fn swipe_needs_idle_topup_check(&self) -> bool {
        self.consistent_distance_mode
            && self.forward_convert_mode
            && self.swipe_had_glitch
            && !self.swipe_topup_done
            && !(self.swipe_real_ticks == 0
                && !self.swipe_topup_emitted
                && (self.swipe_opp_ticks >= 3 || self.cum_prior_at_swipe_start > 0))
            && self.pending.is_empty()
            && self.probe_items.is_empty()
            && self.swipe_last_at != 0
            && self.last_accepted_dir != 0
            && self.swipe_start_gap_ms < TOPUP_MAX_GAP_MS
            && self.topup_target().is_some_and(|t| self.swipe_emitted_ticks < t)
    }

    pub fn has_immediate_injections(&self) -> bool {
        !self.injections.is_empty()
    }

    pub fn has_pending_work(&self) -> bool {
        !self.probe_items.is_empty()
            || !self.pending.is_empty()
            || !self.injections.is_empty()
            || !self.paced_topup.is_empty()
            || self.swipe_needs_idle_topup_check()
    }

    fn active_hold_limit_ms(&self) -> i64 {
        if self.pending_after_pause {
            POST_PAUSE_GUARD_MS
        } else if self.pending_first_gap_ms >= SWITCH_ZONE_MS {
            SWITCH_HOLD_CONFIRM_MS
        } else if self.pending_first_gap_ms < FAST_4_REVERSAL_MIN_GAP_MS {
            if self.pending.len() >= 4 {
                RAPID_4TICK_HOLD_CONFIRM_MS
            } else {
                RAPID_HOLD_CONFIRM_MS
            }
        } else {
            HOLD_CONFIRM_MS
        }
    }

    pub fn next_hold_wait_ms(&self, now: i64) -> Option<u32> {
        let mut best: Option<u32> = None;
        let mut consider = |rem: i64| {
            let ms = if rem <= 0 { 0 } else { rem as u32 };
            best = Some(best.map_or(ms, |b| b.min(ms)));
        };

        if let Some(last) = self.probe_items.last() {
            if self.pending.is_empty() {
                consider(PROBE_GUARD_MS - (now - last.time_ms));
            }
        }
        if !self.pending.is_empty() {
            consider(self.active_hold_limit_ms() - (now - self.pending_at));
        }
        if self.swipe_needs_idle_topup_check() {
            consider(TOPUP_IDLE_MS - (now - self.swipe_last_at));
        }
        if !self.paced_topup.is_empty() {
            consider(self.next_topup_at - now);
        }
        best
    }

    pub fn drain_injections(&mut self) -> Vec<i32> {
        self.injections.drain(..).collect()
    }

    pub fn resolve_expired(&mut self, now: i64) {
        self.resolve_expired_inner(now, true);
    }

    fn resolve_expired_inner(&mut self, now: i64, allow_same_swipe_topup: bool) {
        if let Some(last) = self.probe_items.last() {
            if self.pending.is_empty() && now - last.time_ms >= PROBE_GUARD_MS {
                self.release_probe();
            }
        }
        let limit = self.active_hold_limit_ms();
        if !self.pending.is_empty() && now - self.pending_at >= limit {
            self.flush_pending_on_expiry();
        }
        let is_same_swipe = self.swipe_last_at != 0 && now - self.swipe_last_at < SWIPE_GAP_MS;
        if (allow_same_swipe_topup || !is_same_swipe)
            && self.swipe_needs_idle_topup_check()
            && now - self.swipe_last_at >= TOPUP_IDLE_MS
        {
            self.maybe_schedule_topup(self.swipe_last_at + TOPUP_IDLE_MS, 0);
        }
        while !self.paced_topup.is_empty() && now >= self.next_topup_at {
            if !allow_same_swipe_topup && is_same_swipe {
                break;
            }
            if let Some(delta) = self.paced_topup.pop_front() {
                self.injections.push_back(delta);
                self.swipe_emitted_ticks += 1;
                self.swipe_topup_credit += 1;
                self.total_distance_topups += 1;
                self.swipe_topup_emitted = true;
                self.next_topup_at += TOPUP_PACE_MS;
            }
        }
    }

    /// Returns `true` if the raw wheel event should be suppressed from passing directly.
    pub fn process_wheel(&mut self, delta: i32, now: i64) -> bool {
        let direction = delta.signum();
        if direction == 0 {
            return false;
        }

        // Cancel any unfinished paced top-up before and after resolving so fresh user input wins immediately
        self.clear_paced_topup();
        self.resolve_expired_inner(now, false);
        self.clear_paced_topup();
        let since_prev_raw = if self.last_raw_at == 0 {
            0
        } else {
            now - self.last_raw_at
        };
        let is_new_swipe = self.swipe_last_at == 0 || now - self.swipe_last_at >= SWIPE_GAP_MS;
        // Learn wheel notch cadence from clean same-direction ticks inside a swipe
        if !is_new_swipe
            && direction == self.last_accepted_dir
            && (4..140).contains(&since_prev_raw)
        {
            if self.recent_tick_gaps.len() == RECENT_TICK_GAPS_CAPACITY {
                self.recent_tick_gaps.pop_front();
            }
            self.recent_tick_gaps.push_back(since_prev_raw);
        }
        if is_new_swipe {
            if self.swipe_last_at != 0 {
                self.finalize_previous_swipe();
                if self.swipe_real_ticks >= 3 && !self.swipe_had_glitch {
                    self.phase_recovery_dir = 0;
                    self.phase_recovery_count = 0;
                }
            }
            self.phase_recovery_swipe_counted = false;
            if since_prev_raw >= self.manual_lock_ms as i64 {
                self.recent_clean_swipes.clear();
            }
            self.swipe_real_ticks = 0;
            self.swipe_emitted_ticks = 0;
            self.swipe_had_glitch = false;
            self.swipe_topup_done = false;
            self.swipe_topup_emitted = false;
            self.swipe_topup_credit = 0;
            self.swipe_second_tick_gap_ms = i64::MAX;
            self.swipe_was_rapid_reversal = false;
            self.swipe_opp_ticks = 0;
            self.swipe_opp_dir = 0;
            self.swipe_opp_first_gap_ms = since_prev_raw;
            self.swipe_rolled_back_cum = 0;
            self.cum_prior_at_swipe_start = self.cumulative_opposite_ticks;
            self.swipe_start_gap_ms = since_prev_raw;
        }
        if self.last_accepted_dir != 0
            && direction != self.last_accepted_dir
            && self.probe_items.is_empty()
            && self.swipe_real_ticks == 0
        {
            if self.swipe_opp_dir != direction {
                self.swipe_opp_ticks = 1;
                self.swipe_opp_dir = direction;
                self.swipe_opp_first_gap_ms = since_prev_raw;
            } else {
                self.swipe_opp_ticks += 1;
            }
            if self.swipe_rolled_back_cum > 0 && self.swipe_opp_ticks >= 3 {
                self.cumulative_opposite_ticks += self.swipe_rolled_back_cum;
                self.swipe_rolled_back_cum = 0;
            }
        } else if direction == self.last_accepted_dir {
            self.swipe_opp_ticks = 0;
            self.swipe_opp_dir = 0;
            self.swipe_rolled_back_cum = 0;
        }
        self.swipe_last_at = now;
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

        // Handle an active swipe-start probe (holds up to 2 same-dir ticks at startup or after >= 420 ms pause)
        if !self.probe_items.is_empty() {
            let probe_dir = self.probe_items[0].delta.signum();
            let last_probe_at = self.probe_items.last().unwrap().time_ms;
            if direction == probe_dir {
                let max_second_gap = if self.last_accepted_dir == 0 {
                    PROBE_SECOND_TICK_MAX_GAP_MS
                } else {
                    PROBE_POST_PAUSE_SECOND_TICK_MAX_GAP_MS
                };
                if self.pending.is_empty()
                    && self.probe_items.len() == 1
                    && now - last_probe_at < max_second_gap
                {
                    self.probe_items.push(ProbeItem {
                        history_seq: seq,
                        delta,
                        time_ms: now,
                    });
                    ev.outcome = "HELD: swipe-start probe (2/2)".to_string();
                    block = true;
                } else {
                    self.release_probe();
                    if !self.pending.is_empty() {
                        self.flush_pending_as_glitch(true);
                    }
                    ev.outcome = "accepted: swipe start confirmed".to_string();
                    self.accept_direction(direction, now, 1, false);
                    self.swipe_real_ticks += 1;
                    self.swipe_emitted_ticks += 1;
                }
            } else if self.last_accepted_dir == 0 {
                // First swipe since startup: distinguish 65-120 ms encoder phase recovery (WR or WWR) from fast mid-swipe bounce
                let gap = now - last_probe_at;
                if self.forward_convert_mode
                    && (RECOVERY_MIN_GAP_MS..=RECOVERY_MAX_GAP_MS).contains(&gap)
                {
                    let p_items: Vec<ProbeItem> = std::mem::take(&mut self.probe_items);
                    let p_len = p_items.len();
                    self.clear_probe();
                    for item in p_items {
                        self.injections.push_back(direction * item.delta.abs());
                        self.total_converted += 1;
                        self.update_history_outcome(
                            item.history_seq,
                            "CONVERTED: startup phase recovery",
                            true,
                        );
                    }
                    ev.outcome = "accepted: startup recovery".to_string();
                    self.accept_direction(direction, now, p_len + 1, true);
                    self.swipe_real_ticks = p_len + 1;
                    self.swipe_emitted_ticks = p_len + 1;
                } else {
                    self.release_probe();
                    self.same_dir_streak = 0;
                    ev.opposition_gap_ms = gap.clamp(0, i32::MAX as i64) as i32;
                    self.pending.push(PendingItem {
                        history_seq: seq,
                        delta,
                        opposition_gap_ms: ev.opposition_gap_ms,
                        instant_converted: false,
                    });
                    self.pending_dir = direction;
                    self.pending_at = now;
                    self.pending_first_gap_ms = gap;
                    self.pending_max_gap_ms = 0;
                    self.cumulative_opposite_ticks += 1;
                    ev.outcome = format!("HELD: pending (1/{})", SUSTAINED_REVERSAL_TICKS);
                    self.total_blocked += 1;
                    block = true;
                }
            } else {
                let gap_from_probe = now - last_probe_at;
                if self.forward_convert_mode
                    && self.probe_items.len() == 2
                    && self.pending.is_empty()
                    && (RECOVERY_MIN_GAP_MS..=RECOVERY_MAX_GAP_MS).contains(&gap_from_probe)
                {
                    // Post-pause W -> W -> [65..120ms] -> R recovery: convert both held leading glitches cleanly
                    let p_items: Vec<ProbeItem> = std::mem::take(&mut self.probe_items);
                    let p_len = p_items.len();
                    self.clear_probe();
                    for item in p_items {
                        self.injections.push_back(direction * item.delta.abs());
                        self.total_converted += 1;
                        self.update_history_outcome(
                            item.history_seq,
                            "CONVERTED: post-pause WWR recovery",
                            true,
                        );
                    }
                    ev.outcome = "accepted: post-pause WWR recovery".to_string();
                    self.total_sustained_reversals += 1;
                    self.accept_direction(direction, now, (p_len + 1).max(CONFIDENCE_TICKS), true);
                    self.swipe_real_ticks = p_len + 1;
                    self.swipe_emitted_ticks = p_len + 1;
                } else {
                    // Opposite tick arrived right after a post-pause same-dir probe.
                    // Hold until either 3 ticks or the W -> [65..120ms] -> R -> [<=35ms] -> R recovery signature fires.
                    if self.pending.is_empty() {
                        self.probe_recovery_gap_ms = gap_from_probe;
                    }
                    let tick_gap = if self.pending.is_empty() {
                        0
                    } else {
                        now - self.pending_at
                    };
                    self.pending.push(PendingItem {
                        history_seq: seq,
                        delta,
                        opposition_gap_ms: gap_from_probe.clamp(0, i32::MAX as i64) as i32,
                        instant_converted: false,
                    });
                    self.pending_dir = direction;
                    self.pending_at = now;
                    self.pending_first_gap_ms = PROBE_TRIGGER_GAP_MS;
                    if tick_gap > self.pending_max_gap_ms {
                        self.pending_max_gap_ms = tick_gap;
                    }
                    self.cumulative_opposite_ticks += 1;

                    let fast_recovery = self.pending.len() == 2
                        && (RECOVERY_MIN_GAP_MS..=RECOVERY_MAX_GAP_MS)
                            .contains(&self.probe_recovery_gap_ms)
                        && tick_gap <= TIGHT_SECOND_TICK_MS;

                    if self.pending.len() >= SWITCH_REVERSAL_TICKS || fast_recovery {
                        let p_items: Vec<ProbeItem> = std::mem::take(&mut self.probe_items);
                        let p_len = p_items.len();
                        self.clear_probe();
                        let held: Vec<PendingItem> = std::mem::take(&mut self.pending);
                        let held_len = held.len();
                        for item in p_items {
                            if self.forward_convert_mode {
                                self.injections.push_back(direction * item.delta.abs());
                                self.total_converted += 1;
                                self.update_history_outcome(
                                    item.history_seq,
                                    "CONVERTED: switch-start glitch",
                                    true,
                                );
                            } else {
                                self.update_history_outcome(
                                    item.history_seq,
                                    "BLOCKED: switch-start glitch",
                                    true,
                                );
                            }
                        }
                        for item in held.iter().take(held_len.saturating_sub(1)) {
                            self.update_history_outcome(
                                item.history_seq,
                                "REPLAYED: reversal lead-in",
                                false,
                            );
                            self.injections.push_back(item.delta);
                        }
                        self.clear_pending();
                        ev.outcome = "accepted: phase-recovery reversal".to_string();
                        self.total_sustained_reversals += 1;
                        self.accept_direction(
                            direction,
                            now,
                            (held_len + p_len).max(CONFIDENCE_TICKS),
                            true,
                        );
                        self.swipe_real_ticks = held_len + p_len;
                        self.swipe_emitted_ticks = held_len + p_len;
                    } else {
                        ev.outcome = format!(
                            "HELD: switch probe ({}/{})",
                            self.pending.len(),
                            SWITCH_REVERSAL_TICKS
                        );
                        self.total_blocked += 1;
                        block = true;
                    }
                }
            }
        } else if (self.last_accepted_dir == 0
            || (direction == self.last_accepted_dir
                && since_prev_raw >= self.active_probe_trigger_gap_ms()))
            && self.pending.is_empty()
            && self.forward_convert_mode
        {
            // Hold up to 2 ticks after >= 420 ms pause or startup to catch WR / WWR phase recoveries
            self.probe_items.push(ProbeItem {
                history_seq: seq,
                delta,
                time_ms: now,
            });
            self.probe_recovery_gap_ms = 0;
            ev.outcome = "HELD: swipe-start probe".to_string();
            block = true;
        } else if self.last_accepted_dir == 0 {
            ev.outcome = "accepted: initial".to_string();
            self.accept_direction(direction, now, 1, true);
            self.swipe_real_ticks += 1;
            self.swipe_emitted_ticks += 1;
        } else if direction == self.last_accepted_dir {
            if !self.pending.is_empty() {
                self.flush_pending_as_glitch(true);
            } else if self.swipe_had_glitch {
                self.cumulative_opposite_ticks = 0;
            }
            if self.swipe_real_ticks == 1 {
                self.swipe_second_tick_gap_ms = since_prev_raw;
            }
            self.accept_direction(direction, now, 1, false);
            self.swipe_real_ticks += 1;
            if self.swipe_topup_credit > 0 {
                self.swipe_topup_credit -= 1;
                ev.outcome = "ABSORBED: covered by distance top-up".to_string();
                block = true;
            } else {
                ev.outcome = "accepted: continuing".to_string();
                self.swipe_emitted_ticks += 1;
            }
        } else if self.pending.is_empty()
            && self.forward_convert_mode
            && (1..=2).contains(&self.swipe_real_ticks)
            && (RECOVERY_MIN_GAP_MS..=RECOVERY_MAX_GAP_MS).contains(&since_prev_raw)
            && ((self.swipe_real_ticks == 2
                && (self.swipe_start_gap_ms >= RECOVERY_AFTER_PAUSE_MS
                    || (self.swipe_start_gap_ms >= FAST_4_REVERSAL_MIN_GAP_MS
                        && self.swipe_second_tick_gap_ms <= TIGHT_SECOND_TICK_MS)))
                || (self.swipe_real_ticks == 1
                    || self.swipe_second_tick_gap_ms <= WWR_CONSEC_MAX_SECOND_TICK_MS)
                    && self.record_and_check_consecutive_phase_recovery(direction))
        {
            // W/WW -> [65..120ms] -> R encoder phase-recovery (single post-pause/crisp WWR or 2 consecutive phase recoveries)
            ev.outcome = "accepted: phase-recovery reversal".to_string();
            self.total_sustained_reversals += 1;
            self.accept_direction(direction, now, CONFIDENCE_TICKS, true);
            self.swipe_real_ticks = 1;
            self.swipe_emitted_ticks = 1;
        } else {
            self.same_dir_streak = 0;
            let since_accepted = now - self.last_accepted_at;
            ev.opposition_gap_ms = since_accepted.clamp(0, i32::MAX as i64) as i32;

            if self.dir_confidence_ticks < CONFIDENCE_TICKS && since_accepted >= RECOVERY_MIN_GAP_MS
            {
                self.clear_pending();
                ev.outcome = "accepted: unconfirmed direction override".to_string();
                self.accept_direction(direction, now, 1, true);
                self.swipe_real_ticks = 1;
                self.swipe_emitted_ticks = 1;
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
                self.pending_first_gap_ms = since_prev_raw;
                self.pending_max_gap_ms = 0;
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
                    self.pending_first_gap_ms = if !is_new_swipe && self.swipe_real_ticks == 0 {
                        since_prev_raw.max(self.swipe_start_gap_ms)
                    } else {
                        since_prev_raw
                    };
                    self.pending_max_gap_ms = 0;
                } else {
                    let tick_gap = now - self.pending_at;
                    if tick_gap > self.pending_max_gap_ms {
                        self.pending_max_gap_ms = tick_gap;
                    }
                }

                self.cumulative_opposite_ticks += 1;
                let required_ticks = if self.pending_after_pause {
                    POST_PAUSE_REVERSAL_TICKS
                } else if self.pending_first_gap_ms >= SWITCH_ZONE_MS {
                    SWITCH_REVERSAL_TICKS
                } else if self.pending_first_gap_ms < FAST_4_REVERSAL_MIN_GAP_MS {
                    RAPID_CADENCE_REVERSAL_TICKS
                } else {
                    SUSTAINED_REVERSAL_TICKS
                };
                let new_count = self.pending.len() + 1;
                let break_by_cumulative = !self.pending_after_pause
                    && new_count >= CUMULATIVE_INLINE_MIN_TICKS
                    && self.cumulative_opposite_ticks >= CUMULATIVE_REVERSAL_TICKS;
                // Inline W -> [65..120ms] -> R -> R -> R switch recovery (flips immediately on 3rd R instead of waiting for expiry)
                let rww_inline_reversal = !self.pending_after_pause
                    && self.forward_convert_mode
                    && new_count >= SWITCH_REVERSAL_TICKS
                    && self.swipe_real_ticks == 1
                    && (RECOVERY_MIN_GAP_MS..=RECOVERY_MAX_GAP_MS).contains(&self.pending_first_gap_ms)
                    && self.swipe_start_gap_ms >= RWW_SWITCH_MIN_GAP_MS;
                // Crisp 3-tick direction switch (>= 350 ms gap, all inter-tick gaps <= 35 ms): flip immediately on tick 3
                let crisp_inline_reversal = !self.pending_after_pause
                    && new_count >= SWITCH_REVERSAL_TICKS
                    && self.swipe_real_ticks == 0
                    && self.pending_first_gap_ms >= CRISP_INLINE_MIN_GAP_MS
                    && self.pending_max_gap_ms <= CRISP_INLINE_MAX_TICK_MS;
                // Crisp 4-tick direction switch (>= 300 ms gap, all inter-tick gaps <= 30 ms): flip immediately on tick 4
                let crisp4_inline_reversal = !self.pending_after_pause
                    && new_count >= SUSTAINED_REVERSAL_TICKS
                    && self.swipe_real_ticks == 0
                    && self.pending_first_gap_ms >= CRISP_4_INLINE_MIN_GAP_MS
                    && self.pending_max_gap_ms <= CRISP_4_INLINE_MAX_TICK_MS;
                // Same-swipe continuity across an early rapid hold expiry (e.g. tick 1 expired at 45 ms, then 4 more arrive at 53 ms)
                let carry_required_ticks = if self.swipe_opp_first_gap_ms >= SWITCH_ZONE_MS {
                    SWITCH_REVERSAL_TICKS
                } else if self.swipe_opp_first_gap_ms < FAST_4_REVERSAL_MIN_GAP_MS {
                    RAPID_CADENCE_REVERSAL_TICKS
                } else {
                    SUSTAINED_REVERSAL_TICKS
                };
                let carry_inline_reversal = !self.pending_after_pause
                    && self.swipe_real_ticks == 0
                    && self.swipe_opp_ticks >= carry_required_ticks;

                if new_count >= required_ticks
                    || break_by_cumulative
                    || rww_inline_reversal
                    || crisp_inline_reversal
                    || crisp4_inline_reversal
                    || carry_inline_reversal
                {
                    self.injections.clear();
                    let held_items: Vec<PendingItem> = std::mem::take(&mut self.pending);
                    let held_len = held_items.len();
                    for item in held_items {
                        self.update_history_outcome(item.history_seq, "REPLAYED: reversal lead-in", false);
                        self.injections.push_back(item.delta);
                    }
                    let was_after_pause = self.pending_after_pause;
                    self.clear_pending();
                    ev.outcome = if was_after_pause {
                        "accepted: reversal after pause".to_string()
                    } else if rww_inline_reversal {
                        "accepted: RWW inline reversal".to_string()
                    } else if crisp_inline_reversal && new_count < required_ticks {
                        "accepted: crisp 3-tick reversal".to_string()
                    } else if crisp4_inline_reversal && new_count < required_ticks {
                        "accepted: crisp 4-tick reversal".to_string()
                    } else if break_by_cumulative && new_count < required_ticks {
                        "accepted: multi-swipe reversal".to_string()
                    } else {
                        "accepted: sustained reversal".to_string()
                    };
                    self.total_sustained_reversals += 1;
                    let seed_ticks = if was_after_pause {
                        held_len + 1
                    } else {
                        CONFIDENCE_TICKS
                    };
                    self.accept_direction(direction, now, seed_ticks, true);
                    self.swipe_real_ticks = held_len + 1;
                    self.swipe_emitted_ticks = held_len + 1;
                    self.swipe_had_glitch = false;
                    self.swipe_opp_ticks = 0;
                    self.swipe_opp_dir = 0;
                } else if !self.pending_after_pause
                    && new_count == 1
                    && ((self.swipe_real_ticks >= 2 && self.cumulative_opposite_ticks < 3)
                        || (self.swipe_real_ticks == 0
                            && self.swipe_opp_ticks <= 1
                            && self.pending_first_gap_ms < INSTANT_RAPID_MAX_GAP_MS
                            && self.dir_confidence_ticks >= CONFIDENCE_TICKS
                            && self.cumulative_opposite_ticks < 2))
                    && self.forward_convert_mode
                    && self.last_accepted_dir != 0
                {
                    if self.swipe_topup_credit > 0 {
                        self.swipe_topup_credit -= 1;
                        ev.outcome = format!("ABSORBED: covered by distance top-up (1/{})", required_ticks);
                    } else {
                        self.injections
                            .push_back(self.last_accepted_dir * delta.abs());
                        self.swipe_emitted_ticks += 1;
                        self.total_converted += 1;
                        ev.outcome = format!("CONVERTED: instant forward (1/{})", required_ticks);
                    }
                    self.swipe_had_glitch = true;
                    ev.instant_converted = true;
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
            "Consistent distance:  {}\r\n",
            if !self.consistent_distance_mode {
                "Off".to_string()
            } else if let Some(target) = self.topup_target() {
                format!("On (recent pace: {} ticks/swipe)", target)
            } else {
                "On (learning pace)".to_string()
            }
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
        out.push_str(&format!("Distance top-ups:     {}\r\n", self.total_distance_topups));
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

    fn clear_paced_topup(&mut self) {
        if !self.paced_topup.is_empty() {
            self.swipe_topup_done = false;
        }
        self.paced_topup.clear();
        self.next_topup_at = 0;
    }

    fn finalize_previous_swipe(&mut self) {
        if self.swipe_was_rapid_reversal {
            return;
        }
        if !self.swipe_had_glitch
            && self.swipe_emitted_ticks >= 1
            && self.last_accepted_dir != 0
        {
            if self.recent_clean_swipes.len() == RECENT_SWIPES_CAPACITY {
                self.recent_clean_swipes.pop_front();
            }
            self.recent_clean_swipes.push_back(self.swipe_emitted_ticks);
        }
    }

    fn maybe_schedule_topup(&mut self, schedule_at: i64, min_start_at: i64) {
        if self.swipe_topup_done {
            return;
        }
        self.swipe_topup_done = true;
        if !self.consistent_distance_mode
            || !self.forward_convert_mode
            || !self.swipe_had_glitch
            || self.last_accepted_dir == 0
            || self.swipe_start_gap_ms >= TOPUP_MAX_GAP_MS
        {
            return;
        }
        let Some(target) = self.topup_target() else {
            return;
        };
        if self.swipe_emitted_ticks >= target {
            return;
        }
        let extra = target - self.swipe_emitted_ticks;
        let delta = self.last_accepted_dir * WHEEL_DELTA;
        for _ in 0..extra {
            self.paced_topup.push_back(delta);
        }
        self.next_topup_at = (schedule_at + TOPUP_PACE_MS).max(min_start_at);
    }

    fn clear_probe(&mut self) {
        self.probe_items.clear();
        self.probe_recovery_gap_ms = 0;
    }

    fn is_slow_reading_cadence(&self) -> bool {
        if self.recent_tick_gaps.len() < SLOW_READING_MIN_SAMPLES {
            return false;
        }
        let mut sorted: Vec<i64> = self.recent_tick_gaps.iter().copied().collect();
        sorted.sort_unstable();
        sorted[sorted.len() / 2] >= SLOW_READING_TICK_MS
    }

    fn active_probe_trigger_gap_ms(&self) -> i64 {
        if self.same_dir_streak >= SLOW_READING_MIN_STREAK && self.is_slow_reading_cadence() {
            SLOW_READING_PROBE_GAP_MS
        } else {
            PROBE_TRIGGER_GAP_MS
        }
    }

    fn release_probe(&mut self) {
        if self.probe_items.is_empty() {
            return;
        }
        let items: Vec<ProbeItem> = std::mem::take(&mut self.probe_items);
        self.clear_probe();
        for item in items {
            let dir = item.delta.signum();
            self.injections.push_back(item.delta);
            self.update_history_outcome(item.history_seq, "RELEASED: swipe start", false);
            let is_initial = self.last_accepted_dir == 0;
            self.accept_direction(dir, item.time_ms, 1, is_initial);
            self.swipe_real_ticks += 1;
            self.swipe_emitted_ticks += 1;
        }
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
            if self.last_accepted_dir != 0 && self.swipe_start_gap_ms < FAST_4_REVERSAL_MIN_GAP_MS {
                self.swipe_was_rapid_reversal = true;
            }
            self.last_accepted_dir = direction;
            self.dir_confidence_ticks = ticks;
            self.same_dir_streak = ticks;
            self.cumulative_opposite_ticks = 0;
            self.swipe_topup_credit = 0;
            self.swipe_second_tick_gap_ms = i64::MAX;
            self.phase_recovery_dir = 0;
            self.phase_recovery_count = 0;
            self.phase_recovery_swipe_counted = false;
            self.recent_clean_swipes.clear();
        }
        self.last_accepted_at = now;
    }

    fn record_and_check_consecutive_phase_recovery(&mut self, direction: i32) -> bool {
        if !self.phase_recovery_swipe_counted {
            self.phase_recovery_swipe_counted = true;
            if self.phase_recovery_dir == direction {
                self.phase_recovery_count += 1;
            } else {
                self.phase_recovery_dir = direction;
                self.phase_recovery_count = 1;
            }
        }
        self.phase_recovery_count >= 2
    }

    fn clear_pending(&mut self) {
        self.pending.clear();
        self.pending_dir = 0;
        self.pending_at = 0;
        self.pending_after_pause = false;
        self.pending_first_gap_ms = 0;
        self.pending_max_gap_ms = 0;
    }

    fn flush_pending_on_expiry(&mut self) {
        if self.pending_after_pause {
            let items: Vec<PendingItem> = std::mem::take(&mut self.pending);
            let count = items.len();
            let new_dir = self.pending_dir;
            let new_at = self.pending_at;
            for item in items {
                self.injections.push_back(item.delta);
                self.update_history_outcome(item.history_seq, "RELEASED: reversal after pause", false);
            }
            self.accept_direction(new_dir, new_at, count, true);
            self.swipe_real_ticks = count;
            self.swipe_emitted_ticks = count;
            self.swipe_had_glitch = false;
            self.clear_pending();
        } else {
            self.flush_pending_as_glitch(false);
        }
    }

    fn flush_pending_as_glitch(&mut self, confirmed_by_return: bool) {
        let items: Vec<PendingItem> = std::mem::take(&mut self.pending);
        let first_gap = self.pending_first_gap_ms;
        let max_gap = self.pending_max_gap_ms;
        let item_count = items.len();
        let had_probe_len = self.probe_items.len();
        let probe_rec_gap = self.probe_recovery_gap_ms;

        if confirmed_by_return {
            if self.phase_recovery_swipe_counted {
                self.phase_recovery_count = self.phase_recovery_count.saturating_sub(1);
                self.phase_recovery_swipe_counted = false;
            }
            if !self.probe_items.is_empty() {
                self.release_probe();
            }
            self.cumulative_opposite_ticks = 0;
        } else {
            // 1) Live-probe R -> [65..120ms] -> W -> W... expiry recovery (only when 2nd tick is crisp <= 50ms)
            if self.forward_convert_mode
                && had_probe_len == 1
                && item_count >= 2
                && max_gap <= RWW_EXPIRY_MAX_TICK_GAP_MS
                && (RECOVERY_MIN_GAP_MS..=RECOVERY_MAX_GAP_MS).contains(&probe_rec_gap)
                && self.swipe_start_gap_ms >= RWW_SWITCH_MIN_GAP_MS
            {
                let new_dir = self.pending_dir;
                let new_at = self.pending_at;
                let p_items: Vec<ProbeItem> = std::mem::take(&mut self.probe_items);
                let p_len = p_items.len();
                self.clear_probe();
                for p in p_items {
                    self.injections.push_back(new_dir * p.delta.abs());
                    self.total_converted += 1;
                    self.update_history_outcome(p.history_seq, "CONVERTED: RWW switch recovery", true);
                }
                for item in items {
                    self.injections.push_back(item.delta);
                    self.update_history_outcome(item.history_seq, "RELEASED: RWW switch recovery", false);
                }
                self.total_sustained_reversals += 1;
                self.accept_direction(new_dir, new_at, item_count + p_len, true);
                self.swipe_real_ticks = item_count + p_len;
                self.swipe_emitted_ticks = item_count + p_len;
                self.swipe_had_glitch = false;
                self.clear_pending();
                return;
            }

            if !self.probe_items.is_empty() {
                let saved_cum = self.cumulative_opposite_ticks;
                self.release_probe();
                // Releasing an expired probe while flushing pending opposite ticks must not wipe their cumulative debt
                self.cumulative_opposite_ticks = saved_cum;
            }

            // 2) Already-released 1-tick R -> [65..120ms] -> W -> W... switch recovery (only when 2nd tick is crisp <= 50ms)
            if self.forward_convert_mode
                && self.swipe_real_ticks == 1
                && item_count >= 2
                && max_gap <= RWW_EXPIRY_MAX_TICK_GAP_MS
                && (RECOVERY_MIN_GAP_MS..=RECOVERY_MAX_GAP_MS).contains(&first_gap)
                && self.swipe_start_gap_ms >= RWW_SWITCH_MIN_GAP_MS
            {
                let new_dir = self.pending_dir;
                let new_at = self.pending_at;
                for item in items {
                    self.injections.push_back(item.delta);
                    self.update_history_outcome(item.history_seq, "RELEASED: RWW switch recovery", false);
                }
                self.total_sustained_reversals += 1;
                self.accept_direction(new_dir, new_at, item_count, true);
                self.swipe_real_ticks = item_count;
                self.swipe_emitted_ticks = item_count;
                self.swipe_had_glitch = false;
                self.clear_pending();
                return;
            }

            // 3) Clean crisp 3-tick sudden reversal on expiry (stopped at 3 crisp ticks after >= 400 ms)
            if item_count == 3
                && self.swipe_real_ticks == 0
                && first_gap >= CRISP_3_EXPIRY_MIN_GAP_MS
                && max_gap <= CRISP_TICK_MAX_GAP_MS
            {
                let new_dir = self.pending_dir;
                let new_at = self.pending_at;
                for item in items {
                    self.injections.push_back(item.delta);
                    self.update_history_outcome(item.history_seq, "RELEASED: crisp 3-tick reversal", false);
                }
                self.total_sustained_reversals += 1;
                self.accept_direction(new_dir, new_at, CONFIDENCE_TICKS, true);
                self.swipe_real_ticks = item_count;
                self.swipe_emitted_ticks = item_count;
                self.swipe_had_glitch = false;
                self.clear_pending();
                return;
            }

            // 3b) Deliberate 2-tick reading reversal on expiry after >= 450 ms pause (seed confidence = 2 so a lone glitch can still be overridden)
            if item_count == 2
                && had_probe_len == 0
                && self.swipe_real_ticks == 0
                && first_gap >= SWITCH_ZONE_MS
                && max_gap <= TWO_TICK_SWITCH_MAX_GAP_MS
            {
                let new_dir = self.pending_dir;
                let new_at = self.pending_at;
                for item in items {
                    self.injections.push_back(item.delta);
                    self.update_history_outcome(item.history_seq, "RELEASED: 2-tick switch reversal", false);
                }
                self.total_sustained_reversals += 1;
                self.accept_direction(new_dir, new_at, item_count, true);
                self.swipe_real_ticks = item_count;
                self.swipe_emitted_ticks = item_count;
                self.swipe_had_glitch = false;
                self.clear_pending();
                return;
            }

            // 4) Multi-swipe cumulative reversal on expiry (require >= 3 ticks in breaking swipe so 1-2 tick glitches never false-flip)
            if self.swipe_real_ticks == 0
                && item_count >= CUMULATIVE_INLINE_MIN_TICKS
                && (self.cumulative_opposite_ticks >= CUMULATIVE_REVERSAL_TICKS
                    || (self.cumulative_opposite_ticks >= CUMULATIVE_CRISP_EXPIRY_TICKS
                        && max_gap <= CUMULATIVE_CRISP_MAX_GAP_MS))
            {
                let new_dir = self.pending_dir;
                let new_at = self.pending_at;
                for item in items {
                    self.injections.push_back(item.delta);
                    self.update_history_outcome(item.history_seq, "RELEASED: multi-swipe reversal", false);
                }
                self.total_sustained_reversals += 1;
                self.accept_direction(new_dir, new_at, CONFIDENCE_TICKS, true);
                self.swipe_real_ticks = item_count;
                self.swipe_emitted_ticks = item_count;
                self.swipe_had_glitch = false;
                self.clear_pending();
                return;
            }
        }
        let mut converted_any = false;
        for item in items {
            if self.forward_convert_mode && self.last_accepted_dir != 0 {
                if !item.instant_converted {
                    if confirmed_by_return
                        || (first_gap < RESET_ZONE_MS
                            && (self.cumulative_opposite_ticks < CUMULATIVE_REVERSAL_TICKS
                                || item_count < CUMULATIVE_INLINE_MIN_TICKS))
                        || (item_count <= 2 && self.swipe_real_ticks > 0)
                    {
                        if self.swipe_topup_credit > 0 {
                            self.swipe_topup_credit -= 1;
                        } else {
                            self.injections
                                .push_back(self.last_accepted_dir * item.delta.abs());
                            self.total_converted += 1;
                            self.swipe_emitted_ticks += 1;
                        }
                        converted_any = true;
                    }
                } else {
                    converted_any = true;
                }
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
        if converted_any {
            self.swipe_had_glitch = true;
        }
        // Never top up an ambiguous 1-2 tick W/WW -> [65..120ms] -> R recovery pattern (could be a direction switch)
        let ambiguous_wr_recovery = !confirmed_by_return
            && (1..=2).contains(&self.swipe_real_ticks)
            && ((RECOVERY_MIN_GAP_MS..=RECOVERY_MAX_GAP_MS).contains(&first_gap)
                || (had_probe_len == 1
                    && (RECOVERY_MIN_GAP_MS..=RECOVERY_MAX_GAP_MS).contains(&probe_rec_gap)));
        // Short 1-2 tick glitches during rapid continuous scrolling (< 280 ms) must not accumulate reversal debt,
        // except ambiguous W/WW -> [65..120ms] -> R recoveries or swipes that later grow to >= 3 opposite ticks
        if !confirmed_by_return
            && item_count <= 2
            && first_gap < INSTANT_RAPID_MAX_GAP_MS
            && self.swipe_start_gap_ms < INSTANT_RAPID_MAX_GAP_MS
            && !ambiguous_wr_recovery
        {
            let rolled = self.cumulative_opposite_ticks.min(item_count);
            self.cumulative_opposite_ticks -= rolled;
            self.swipe_rolled_back_cum += rolled;
            if self.swipe_opp_ticks >= 3 {
                self.cumulative_opposite_ticks += self.swipe_rolled_back_cum;
                self.swipe_rolled_back_cum = 0;
            }
        }
        let no_topup_heavy_opp = !confirmed_by_return
            && self.swipe_real_ticks == 0
            && !self.swipe_topup_emitted
            && (item_count >= 3 || self.swipe_opp_ticks >= 3 || self.cum_prior_at_swipe_start > 0);
        let rapid_1tick_min_start = if !confirmed_by_return
            && item_count == 1
            && self.swipe_real_ticks == 0
            && first_gap < FAST_4_REVERSAL_MIN_GAP_MS
        {
            self.swipe_last_at + RAPID_1TICK_TOPUP_MIN_WAIT_MS
        } else {
            0
        };
        let expiry_time = self.pending_at + self.active_hold_limit_ms();
        self.clear_pending();
        if !confirmed_by_return && converted_any {
            if (ambiguous_wr_recovery && self.swipe_start_gap_ms >= RWW_SWITCH_MIN_GAP_MS)
                || no_topup_heavy_opp
            {
                self.swipe_topup_done = true;
            } else {
                self.maybe_schedule_topup(expiry_time, rapid_1tick_min_start);
            }
        }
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

    fn seed_confident_swipe(f: &mut ScrollFilter, delta: i32, end_ms: i64) {
        f.process_wheel(delta, end_ms - 30);
        f.process_wheel(delta, end_ms - 15);
        f.process_wheel(delta, end_ms);
        let _ = f.drain_injections();
    }

    #[test]
    fn same_direction_passes_immediately_after_probe_confirm() {
        let mut f = ScrollFilter::new(false, 250, true);
        assert!(f.process_wheel(-120, 100)); // 1st startup tick held in probe (1/2)
        assert!(f.process_wheel(-120, 117)); // 2nd startup tick held in probe (2/2)
        assert!(!f.process_wheel(-120, 130)); // 3rd tick releases both probe ticks immediately
        assert_eq!(f.drain_injections(), vec![-120, -120]);
        assert!(!f.process_wheel(-120, 145));
        assert!(f.drain_injections().is_empty());
    }

    #[test]
    fn startup_phase_recovery_flips_initial_glitch() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces Swipe 1 in master dataset: DN -> 65ms -> UP -> 30ms -> UP
        assert!(f.process_wheel(-120, 100));
        assert!(!f.process_wheel(120, 165));
        assert_eq!(f.drain_injections(), vec![120]);
        assert!(!f.process_wheel(120, 195));
    }

    #[test]
    fn startup_wwr_2tick_probe_flips_both_initial_glitches() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S1 in v210_diag: DN -> 11ms -> DN -> 84ms -> UP -> 20ms -> UP
        assert!(f.process_wheel(-120, 1000));
        assert!(f.process_wheel(-120, 1011));
        assert!(!f.process_wheel(120, 1095));
        assert_eq!(f.drain_injections(), vec![120, 120]);
        assert!(!f.process_wheel(120, 1115));
    }

    #[test]
    fn isolated_reverse_tick_converts_instantly_with_zero_delay() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        assert!(f.process_wheel(120, 140));
        assert_eq!(f.drain_injections(), vec![-120]);
        assert!(!f.process_wheel(-120, 148));
        assert_eq!(f.total_confirmed_bounces, 1);
        assert!(f.drain_injections().is_empty());
    }

    #[test]
    fn double_tick_glitch_converts_1_for_1_without_flipping() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        assert!(f.process_wheel(-120, 140));
        assert_eq!(f.drain_injections(), vec![120]);
        assert!(f.process_wheel(-120, 165));
        assert!(f.drain_injections().is_empty());
        assert!(!f.process_wheel(120, 200));
        assert_eq!(f.drain_injections(), vec![120]);
    }

    #[test]
    fn rapid_4_tick_sudden_reversal_switches_at_350ms_plus() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        // 360ms gap (>= 350ms) and >35ms inter-tick gap (not crisp) reverses cleanly on the 4th tick
        assert!(f.process_wheel(120, 460));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(120, 502));
        assert!(f.process_wheel(120, 512));
        assert!(!f.process_wheel(120, 567));
        assert_eq!(f.total_sustained_reversals, 1);
        assert_eq!(f.drain_injections(), vec![120, 120, 120]);
    }

    #[test]
    fn crisp_3_tick_sudden_reversal_switches_immediately_inline() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        // Crisp 3-notch sudden reversal (>= 350 ms gap, inter-tick <= 35 ms) flips immediately on tick 3 with 0ms hold wait
        assert!(f.process_wheel(120, 465));
        assert!(f.process_wheel(120, 480));
        assert!(!f.process_wheel(120, 495));
        assert_eq!(f.total_sustained_reversals, 1);
        assert_eq!(f.drain_injections(), vec![120, 120]);
        assert!(!f.process_wheel(120, 800));
    }

    #[test]
    fn crisp_3_tick_sudden_reversal_38ms_gap_reverses_on_expiry() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        // Slightly slower crisp 3-notch reversal (36..40 ms inter-tick, >= 400 ms gap) still reverses cleanly on expiry
        assert!(f.process_wheel(120, 520));
        assert!(f.process_wheel(120, 558));
        assert!(f.process_wheel(120, 596));
        assert!(f.drain_injections().is_empty());
        f.resolve_expired(680);
        assert_eq!(f.drain_injections(), vec![120, 120, 120]);
        assert!(!f.process_wheel(120, 800));
    }

    #[test]
    fn triple_tick_glitch_burst_converts_forward_without_freezing() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // 270ms rapid continuous cadence (< 280ms): tick 1 converts instantly (0ms), ticks 2-3 flush after 45ms
        assert!(f.process_wheel(-120, 370));
        assert_eq!(f.drain_injections(), vec![120]);
        assert!(f.process_wheel(-120, 385));
        assert!(f.process_wheel(-120, 405));
        assert!(f.drain_injections().is_empty());
        f.resolve_expired(460);
        assert_eq!(f.drain_injections(), vec![120, 120]);
        assert!(!f.process_wheel(120, 750));
    }

    #[test]
    fn switch_zone_phase_recovery_flips_leading_old_dir_glitch() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // Reproduces Swipe 168: after 818ms pause, UP -> 68ms -> DN -> 17ms -> DN
        assert!(f.process_wheel(120, 918));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(-120, 986));
        assert!(f.drain_injections().is_empty());
        assert!(!f.process_wheel(-120, 1003));
        assert_eq!(f.drain_injections(), vec![-120, -120]);
    }

    #[test]
    fn post_pause_wwr_recovery_flips_both_leading_glitches() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        // Reproduces Swipe 112 in master & S92 in v210_diag: after 1369ms pause, DN -> 29ms -> DN -> 98ms -> UP
        assert!(f.process_wheel(-120, 1469));
        assert!(f.process_wheel(-120, 1498));
        assert!(!f.process_wheel(120, 1596));
        assert_eq!(f.drain_injections(), vec![120, 120]);
        // Now locked UP — next 3 stuttery DN glitches inside 400ms (> 35ms inter-tick) convert to UP without reversing
        assert!(f.process_wheel(-120, 1990));
        assert!(f.process_wheel(-120, 2034));
        assert!(f.process_wheel(-120, 2072));
        f.resolve_expired(2200);
        assert_eq!(f.drain_injections(), vec![120, 120, 120]);
    }

    #[test]
    fn probe_rww_expiry_flips_leading_glitch_with_slow_second_tick() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        // After 500ms pause, 1 DN glitch -> 75ms -> UP -> 45ms -> UP (> 35ms fast threshold)
        assert!(f.process_wheel(-120, 600));
        assert!(f.process_wheel(120, 675));
        assert!(f.process_wheel(120, 720));
        f.resolve_expired(850);
        assert_eq!(f.drain_injections(), vec![120, 120, 120]);
        assert!(!f.process_wheel(120, 1000));
    }

    #[test]
    fn swipe_down_rww_64ms_does_not_false_flip() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        // Reproduces Swipe 2 in swipe_down_test: gap 806ms, DN -> 64ms -> UP -> 32ms -> UP
        assert!(f.process_wheel(-120, 906));
        assert!(f.process_wheel(120, 970));
        assert!(f.process_wheel(120, 1002));
        f.resolve_expired(1150);
        assert_eq!(f.drain_injections(), vec![-120, -120, -120]);
    }

    #[test]
    fn rww_switch_recovery_reverses_without_pushing_backwards() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // After >= 350ms gap (< 420ms probe trigger), 1 UP glitch -> 72ms -> 2 DOWN ticks
        assert!(!f.process_wheel(120, 470));
        assert!(f.process_wheel(-120, 542));
        assert!(f.process_wheel(-120, 551));
        f.resolve_expired(675);
        // Must switch to DOWN instead of flipping both DOWN ticks backwards to UP
        assert_eq!(f.drain_injections(), vec![-120, -120]);
        assert!(!f.process_wheel(-120, 900));
    }

    #[test]
    fn probe_switch_catches_434ms_rww_immediately() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // Reproduces S59 in v210_diag: 434ms gap, UP -> 71ms -> DN -> 34ms -> DN
        assert!(f.process_wheel(120, 534));
        assert!(f.process_wheel(-120, 605));
        assert!(!f.process_wheel(-120, 639));
        assert_eq!(f.drain_injections(), vec![-120, -120]);
    }

    #[test]
    fn switch_zone_3_tick_reversal_switches_cleanly() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // After >= 600ms pause, 3 clean DOWN ticks reverse immediately
        assert!(f.process_wheel(-120, 720));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(-120, 740));
        assert!(!f.process_wheel(-120, 760));
        assert_eq!(f.drain_injections(), vec![-120, -120]);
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
    fn unconfirmed_post_pause_glitch_never_traps_next_swipe() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        assert!(f.process_wheel(-120, 3000));
        assert!(f.process_wheel(-120, 3025));
        f.resolve_expired(3160);
        let _ = f.drain_injections();
        assert!(!f.process_wheel(120, 3300));
        assert!(f.drain_injections().is_empty());
    }

    #[test]
    fn multi_swipe_opposite_ticks_break_lock_by_6th_tick() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        assert!(f.process_wheel(120, 300));
        assert!(f.process_wheel(120, 320));
        assert!(f.process_wheel(120, 340));
        f.resolve_expired(470);
        let _ = f.drain_injections();
        assert!(f.process_wheel(120, 620));
        assert!(f.process_wheel(120, 640));
        assert!(!f.process_wheel(120, 660));
    }

    #[test]
    fn multi_swipe_5_crisp_opposite_ticks_break_lock_on_expiry() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        // Swipe 1: 2 UP ticks after >= 350ms reversal pause
        assert!(f.process_wheel(120, 460));
        assert!(f.process_wheel(120, 475));
        f.resolve_expired(620);
        let _ = f.drain_injections();
        // Swipe 2: 3 crisp UP ticks -> total 5 crisp ticks break lock on expiry without flipping back
        assert!(f.process_wheel(120, 770));
        assert!(f.process_wheel(120, 785));
        assert!(f.process_wheel(120, 800));
        f.resolve_expired(930);
        assert_eq!(f.drain_injections(), vec![120, 120, 120]);
        assert!(!f.process_wheel(120, 1060));
    }

    #[test]
    fn consecutive_2_tick_glitches_do_not_break_lock_early() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // Reproduces S79..S81 in visual diag: --, -, -- at ~300ms cadence must stay locked UP with 0ms start
        assert!(f.process_wheel(-120, 384));
        assert!(f.process_wheel(-120, 430));
        f.resolve_expired(500);
        assert_eq!(f.drain_injections(), vec![120, 120]);
        assert!(f.process_wheel(-120, 737));
        f.resolve_expired(810);
        assert_eq!(f.drain_injections(), vec![120]);
        assert!(f.process_wheel(-120, 1060));
        assert!(f.process_wheel(-120, 1088));
        f.resolve_expired(1170);
        assert_eq!(f.drain_injections(), vec![120, 120]);
    }

    #[test]
    fn mid_pause_646ms_wwr_probe_flips_both_leading_glitches() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // Fast double-tick leading glitch (< 35ms apart) after pause: UP -> 30ms -> UP -> 75ms -> DN
        assert!(f.process_wheel(120, 746));
        assert!(f.process_wheel(120, 776));
        assert!(!f.process_wheel(-120, 851));
        assert_eq!(f.drain_injections(), vec![-120, -120]);
    }

    #[test]
    fn in_flight_return_tick_resets_cumulative_debt() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
        // Swipe 1: 3 DN glitches at 300ms -> caught, cum=3
        assert!(f.process_wheel(-120, 400));
        assert!(f.process_wheel(-120, 420));
        assert!(f.process_wheel(-120, 440));
        f.resolve_expired(580);
        let _ = f.drain_injections();
        // Swipe 2: DN, DN -> 89ms -> UP (return tick confirms UP and clears cumulative debt)
        assert!(f.process_wheel(-120, 740));
        assert!(f.process_wheel(-120, 762));
        assert!(!f.process_wheel(120, 851));
        assert_eq!(f.drain_injections(), vec![120, 120]);
        // Swipe 3: 3 DN glitches convert forward cleanly (tick 1 instant, ticks 2-3 on 55ms expiry)
        assert!(f.process_wheel(-120, 1150));
        assert!(f.process_wheel(-120, 1170));
        assert!(f.process_wheel(-120, 1190));
        f.resolve_expired(1260);
        assert_eq!(f.drain_injections(), vec![120, 120, 120]);
    }

    #[test]
    fn post_pause_double_tick_glitch_is_caught_before_real_tick() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, 120, 100);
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
        f.resolve_expired(630);
        let _ = f.drain_injections();
        assert!(f.process_wheel(-120, 900));
        f.resolve_expired(1030);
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
        let csv = include_str!("faulty-wheel-sample.csv");
        let mut f = ScrollFilter::new(false, 81, false);
        let mut now = 1000i64;
        let mut rows = 0;
        let mut emitted = 0;
        for raw_line in csv.lines() {
            let line = raw_line.trim();
            if line.is_empty()
                || line.starts_with('#')
                || line.to_ascii_lowercase().starts_with("gap_ms")
            {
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

    fn seed_clean_swipe(f: &mut ScrollFilter, delta: i32, start_ms: i64, ticks: usize) -> i64 {
        let mut t = start_ms;
        for _ in 0..ticks {
            f.process_wheel(delta, t);
            t += 15;
        }
        let end_ms = t - 15;
        f.resolve_expired(end_ms + 130);
        let _ = f.drain_injections();
        end_ms
    }

    #[test]
    fn rapid_under_320ms_4_tick_glitch_burst_does_not_false_flip() {
        let mut f = ScrollFilter::new(false, 1200, true);
        f.consistent_distance_mode = false;
        seed_confident_swipe(&mut f, -120, 100);
        // 305 ms gap (280..319 ms): holds safely without backward flash, 4 glitches stay locked DOWN and flush after 45 ms
        assert!(f.process_wheel(120, 405));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(120, 436));
        assert!(f.process_wheel(120, 476));
        assert!(f.process_wheel(120, 491));
        assert_eq!(f.total_sustained_reversals, 0);
        f.resolve_expired(570);
        assert_eq!(f.drain_injections(), vec![-120, -120, -120, -120]);
        assert!(!f.process_wheel(-120, 780));
    }

    #[test]
    fn rapid_under_320ms_5_tick_reversal_switches_immediately() {
        let mut f = ScrollFilter::new(false, 1200, true);
        seed_confident_swipe(&mut f, -120, 100);
        // 284 ms fast direction switch (280..319 ms): zero backward flash on tick 1, flips cleanly on tick 5
        assert!(f.process_wheel(120, 384));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(120, 399));
        assert!(f.process_wheel(120, 407));
        assert!(f.process_wheel(120, 419));
        assert!(!f.process_wheel(120, 427));
        assert_eq!(f.total_sustained_reversals, 1);
        assert_eq!(f.drain_injections(), vec![120, 120, 120, 120]);
    }

    #[test]
    fn consistent_distance_activates_immediately_after_one_5plus_clean_swipe() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // After a direction switch, a single clean 7-tick UP swipe immediately arms target = 6 (capped)
        let t1 = seed_clean_swipe(&mut f, -120, 1000, 7);
        let t2 = seed_clean_swipe(&mut f, 120, t1 + 480, 7);
        assert!(f.process_wheel(-120, t2 + 290));
        assert!(f.process_wheel(-120, t2 + 310));
        assert_eq!(f.topup_target(), Some(6));
        f.resolve_expired(t2 + 500);
        assert_eq!(f.drain_injections(), vec![120, 120, 120, 120, 120, 120]);
        assert_eq!(f.total_distance_topups, 4);
        assert_eq!(f.next_hold_wait_ms(t2 + 500), None);
    }

    #[test]
    fn consistent_distance_tops_up_short_glitched_swipe_to_rolling_median() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Three clean 5-tick DOWN swipes establish rolling median = 5
        let t1 = seed_clean_swipe(&mut f, -120, 1000, 5);
        let t2 = seed_clean_swipe(&mut f, -120, t1 + 250, 5);
        let t3 = seed_clean_swipe(&mut f, -120, t2 + 250, 5);
        // Short 2-tick pure glitch swipe at 260 ms gap (< 300 ms): tick 1 converts at 0 ms!
        assert!(f.process_wheel(120, t3 + 260));
        assert_eq!(f.drain_injections(), vec![-120]);
        assert!(f.process_wheel(120, t3 + 280));
        assert_eq!(f.topup_target(), Some(5));
        // Rapid hold expires at t3 + 280 + 45 = t3 + 325: converts tick 2, paces 3 more at +4, +8, +12 ms
        f.resolve_expired(t3 + 325);
        assert_eq!(f.drain_injections(), vec![-120]);
        assert_eq!(f.next_hold_wait_ms(t3 + 325), Some(TOPUP_PACE_MS as u32));
        f.resolve_expired(t3 + 329);
        assert_eq!(f.drain_injections(), vec![-120]);
        f.resolve_expired(t3 + 333);
        assert_eq!(f.drain_injections(), vec![-120]);
        f.resolve_expired(t3 + 337);
        assert_eq!(f.drain_injections(), vec![-120]);
        // Zero spin once complete
        assert_eq!(f.next_hold_wait_ms(t3 + 337), None);
        assert_eq!(f.total_distance_topups, 3);
    }

    #[test]
    fn consistent_distance_skips_small_nudge_reading_pace() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // User nudging 2 ticks per swipe -> median = 2 (< 4) -> never top up
        let t1 = seed_clean_swipe(&mut f, -120, 1000, 2);
        let t2 = seed_clean_swipe(&mut f, -120, t1 + 250, 2);
        let t3 = seed_clean_swipe(&mut f, -120, t2 + 250, 2);
        assert!(f.process_wheel(120, t3 + 260));
        f.resolve_expired(t3 + 500);
        assert_eq!(f.drain_injections(), vec![-120]);
        assert_eq!(f.total_distance_topups, 0);
        assert_eq!(f.next_hold_wait_ms(t3 + 500), None);
    }

    #[test]
    fn consistent_distance_skips_topup_after_pause_and_cancels_on_new_scroll() {
        let mut f = ScrollFilter::new(false, 1200, true);
        let t1 = seed_clean_swipe(&mut f, -120, 1000, 6);
        let t2 = seed_clean_swipe(&mut f, -120, t1 + 250, 6);
        let t3 = seed_clean_swipe(&mut f, -120, t2 + 250, 6);
        // Glitch after >= 420 ms pause must NOT top up
        assert!(f.process_wheel(120, t3 + 450));
        f.resolve_expired(t3 + 700);
        assert_eq!(f.drain_injections(), vec![-120]);
        assert_eq!(f.total_distance_topups, 0);

        // Fresh 6-tick pace followed by a mid-swipe late real tick absorbs credit without overshooting,
        // then resumes the remaining top-up ticks cleanly up to exact target 6 after idle
        let t4 = seed_clean_swipe(&mut f, -120, t3 + 1100, 6);
        let t5 = seed_clean_swipe(&mut f, -120, t4 + 250, 6);
        assert!(f.process_wheel(120, t5 + 240));
        assert_eq!(f.drain_injections(), vec![-120]); // 1 instant-converted at 0ms
        f.resolve_expired(t5 + 285); // 45ms expiry schedules 5 paced ticks starting at +80ms (t5 + 320)
        assert!(f.drain_injections().is_empty());
        f.resolve_expired(t5 + 320);
        assert_eq!(f.drain_injections(), vec![-120]); // 1 paced tick delivered at +80ms (total 2, credit 1)
        // Late real tick inside same swipe consumes the 1 top-up credit (zero overshoot) and pauses pending top-ups
        assert!(f.process_wheel(-120, t5 + 322));
        assert!(f.drain_injections().is_empty());
        // After 30ms idle, the remaining 4 top-up ticks finish cleanly to exact target 6 (2 + 4 = 6)
        f.resolve_expired(t5 + 500);
        assert_eq!(f.drain_injections(), vec![-120, -120, -120, -120]);
        assert_eq!(f.total_distance_topups, 5);
        assert_eq!(f.next_hold_wait_ms(t5 + 500), None);
    }

    #[test]
    fn consistent_distance_idle_topup_handles_short_mixed_glitched_swipe() {
        let mut f = ScrollFilter::new(false, 1200, true);
        let t1 = seed_clean_swipe(&mut f, -120, 1000, 5);
        let t2 = seed_clean_swipe(&mut f, -120, t1 + 250, 5);
        let t3 = seed_clean_swipe(&mut f, -120, t2 + 250, 5);
        // Mixed glitched swipe: tick 1 instant-converted at 0ms, tick 2 passes (total 2 emitted, needs 3 more after 30ms idle)
        assert!(f.process_wheel(120, t3 + 240));
        assert_eq!(f.drain_injections(), vec![-120]);
        assert!(!f.process_wheel(-120, t3 + 270));
        assert!(f.drain_injections().is_empty());
        assert!(f.has_pending_work());
        assert_eq!(f.next_hold_wait_ms(t3 + 270), Some(TOPUP_IDLE_MS as u32));
        f.resolve_expired(t3 + 300); // schedules 3 paced ticks at +4, +8, +12 ms
        assert!(f.drain_injections().is_empty());
        f.resolve_expired(t3 + 320);
        assert_eq!(f.drain_injections(), vec![-120, -120, -120]);
        assert_eq!(f.total_distance_topups, 3);
        assert_eq!(f.next_hold_wait_ms(t3 + 320), None);
    }

    #[test]
    fn rww_340ms_inline_3tick_reversal_switches_immediately() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S257 in v2111_web_diag: 340ms gap, W(UP) -> 73ms -> R(DN) -> 16ms -> R(DN) -> 13ms -> R(DN)
        let t = seed_clean_swipe(&mut f, 120, 1000, 5);
        assert!(!f.process_wheel(120, t + 340)); // leading W passes
        assert!(f.process_wheel(-120, t + 413)); // +73ms R held (1/3)
        assert!(f.process_wheel(-120, t + 429)); // +16ms R held (2/3)
        assert!(!f.process_wheel(-120, t + 442)); // 3rd R flips immediately!
        assert_eq!(f.drain_injections(), vec![-120, -120]);
        assert!(!f.process_wheel(-120, t + 456));
    }

    #[test]
    fn ambiguous_wr_recovery_never_tops_up_wrong_direction() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S76/S77/S233: 1 old-dir tick + 78ms recovery + 1 new-dir tick must NEVER top up old direction
        let t1 = seed_clean_swipe(&mut f, -120, 1000, 6);
        let t2 = seed_clean_swipe(&mut f, -120, t1 + 250, 6);
        assert!(!f.process_wheel(-120, t2 + 333)); // 1 old-dir tick
        assert!(f.process_wheel(120, t2 + 411));   // +78ms opposite tick
        f.resolve_expired(t2 + 700);
        // Converts the 1 tick, adds ZERO top-up ticks
        assert_eq!(f.drain_injections(), vec![-120]);
        assert_eq!(f.total_distance_topups, 0);
        assert_eq!(f.next_hold_wait_ms(t2 + 700), None);
    }

    #[test]
    fn rapid_1_and_2_tick_glitches_do_not_accumulate_into_false_flip() {
        let mut f = ScrollFilter::new(false, 1200, true);
        f.consistent_distance_mode = false;
        // 1-2 tick rapid glitches (< 320 ms) do not accumulate debt into a false flip on a later < 320 ms 4-tick burst
        let t = seed_clean_swipe(&mut f, 120, 1000, 4);
        // S8: 1 wrong DOWN tick at 262ms (instant-converted at 0ms)
        assert!(f.process_wheel(-120, t + 262));
        f.resolve_expired(t + 340);
        assert_eq!(f.drain_injections(), vec![120]);
        // S9: 2 wrong DOWN ticks at 270ms (< 280ms rapid continuous glitch)
        assert!(f.process_wheel(-120, t + 532));
        assert!(f.process_wheel(-120, t + 563));
        f.resolve_expired(t + 650);
        assert_eq!(f.drain_injections(), vec![120, 120]);
        // S10: 4 wrong DOWN ticks at 287ms (< 300ms) must stay locked UP instead of falsely flipping DOWN
        assert!(f.process_wheel(-120, t + 850));
        assert!(f.process_wheel(-120, t + 874));
        assert!(f.process_wheel(-120, t + 876));
        assert!(f.process_wheel(-120, t + 899));
        assert_eq!(f.total_sustained_reversals, 0);
        f.resolve_expired(t + 980);
        assert_eq!(f.drain_injections(), vec![120, 120, 120, 120]);
        // S11: real UP ticks pass through cleanly
        assert!(!f.process_wheel(120, t + 1230));
    }

    #[test]
    fn startup_70ms_wwr_2tick_probe_flips_both_initial_glitches() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S1 in v217_visual_diag: DN -> 70ms -> DN -> 67ms -> UP
        assert!(f.process_wheel(-120, 2052));
        assert!(f.process_wheel(-120, 2122));
        assert!(!f.process_wheel(120, 2189));
        assert_eq!(f.drain_injections(), vec![120, 120]);
    }

    #[test]
    fn fast_278ms_5_tick_reversal_switches_immediately() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S54 in live v2.1.13 web diag: 278 ms gap, 5 real UP ticks must reverse on tick 5
        let t = seed_clean_swipe(&mut f, -120, 1000, 5);
        assert!(f.process_wheel(120, t + 278));
        assert_eq!(f.drain_injections(), vec![-120]);
        assert!(f.process_wheel(120, t + 319));
        assert!(f.process_wheel(120, t + 341));
        assert!(f.process_wheel(120, t + 349));
        assert!(!f.process_wheel(120, t + 363));
        assert_eq!(f.total_sustained_reversals, 1);
        assert_eq!(f.drain_injections(), vec![120, 120, 120, 120]);
    }

    #[test]
    fn fast_324ms_and_349ms_4_tick_switches_never_get_stuck() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S107 (349ms gap with 48ms inter-tick gap) and S224 (324ms crisp 4 ticks) from v2113_web_diag
        let t1 = seed_clean_swipe(&mut f, 120, 1000, 6);
        assert!(f.process_wheel(-120, t1 + 349));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(-120, t1 + 366));
        assert!(f.process_wheel(-120, t1 + 414)); // +48ms stays inside 75ms hold (>= 320ms)
        assert!(!f.process_wheel(-120, t1 + 429));
        assert_eq!(f.drain_injections(), vec![-120, -120, -120]);

        let t2 = seed_clean_swipe(&mut f, 120, t1 + 1000, 5);
        assert!(f.process_wheel(-120, t2 + 324));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(-120, t2 + 355));
        assert!(f.process_wheel(-120, t2 + 383));
        assert!(!f.process_wheel(-120, t2 + 404));
        assert_eq!(f.drain_injections(), vec![-120, -120, -120]);
    }

    #[test]
    fn split_opposite_swipe_restores_cum_debt_preventing_multi_swipe_lockup() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S201 -> S202 in v2113_web_diag: ambiguous WR (cum=1) followed by 278ms 4-tick swipe split at 47ms
        let t = seed_clean_swipe(&mut f, 120, 1000, 5);
        assert!(!f.process_wheel(120, t + 369));
        assert!(f.process_wheel(-120, t + 442)); // +73ms ambiguous WR -> cum=1 preserved
        f.resolve_expired(t + 560);
        let _ = f.drain_injections();
        // S202: 278ms gap, tick 1 held safely (cum was 1), expires at +45ms (rolled back), then ticks 2..4 arrive (+47ms, +12ms, +14ms)
        assert!(f.process_wheel(-120, t + 720));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(-120, t + 767)); // +47ms flushes tick 1
        assert_eq!(f.drain_injections(), vec![120]);
        assert!(f.process_wheel(-120, t + 779)); // +12ms -> swipe_opp_ticks==3 restores rolled-back cum!
        assert!(f.process_wheel(-120, t + 793)); // +14ms -> total cum==5 crisp
        f.resolve_expired(t + 860);
        assert_eq!(f.drain_injections(), vec![-120, -120, -120]);
        assert!(!f.process_wheel(-120, t + 1060));
    }

    #[test]
    fn same_swipe_carry_flips_5_tick_reversal_across_53ms_gap_with_zero_wrong_topup() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S214 in v215_visual_diag: 295ms gap (280..319ms), 5 real UP ticks with a 53ms gap after tick 1
        let t1 = seed_clean_swipe(&mut f, -120, 1000, 6);
        let t2 = seed_clean_swipe(&mut f, -120, t1 + 250, 6);
        assert!(f.process_wheel(120, t2 + 295));
        assert!(f.drain_injections().is_empty()); // held safely (295ms >= 280ms)
        // Tick 1 expires at +45ms (t2 + 340) converting tick 1, 1-tick rapid top-up waits until +60ms (t2 + 355)
        f.resolve_expired(t2 + 345);
        assert_eq!(f.drain_injections(), vec![-120]);
        // Tick 2 arrives at +53ms (t2 + 348), cancelling the unstarted top-up cleanly
        assert!(f.process_wheel(120, t2 + 348));
        assert!(f.drain_injections().is_empty());
        assert!(f.process_wheel(120, t2 + 357));
        assert!(f.process_wheel(120, t2 + 374));
        // Tick 5 (5th opposite tick in same swipe) flips immediately!
        assert!(!f.process_wheel(120, t2 + 395));
        assert_eq!(f.total_sustained_reversals, 1);
        assert_eq!(f.drain_injections(), vec![120, 120, 120]);
        assert_eq!(f.total_distance_topups, 0);
    }

    #[test]
    fn ambiguous_wr_preserves_cum_and_prevents_next_swipe_backward_flash() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S283 in live v2.1.12 web diag: W -> 69ms -> R followed 280ms later by real R swipe
        let t = seed_clean_swipe(&mut f, 120, 1000, 5);
        assert!(!f.process_wheel(120, t + 335));
        assert!(f.process_wheel(-120, t + 404)); // +69ms ambiguous WR
        f.resolve_expired(t + 550);
        assert_eq!(f.drain_injections(), vec![120]);
        // Next swipe 280ms later: cum was preserved at 1, so tick 1 must NOT backward instant-convert to UP!
        assert!(f.process_wheel(-120, t + 684));
        assert!(f.drain_injections().is_empty());
    }

    #[test]
    fn rapid_4_pending_ticks_waits_65ms_for_5th_tick_reversal() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // 285ms rapid gap (< 300ms): 4 opposite ticks stay pending for 65ms so a 45ms-delayed 5th tick still flips
        let t = seed_clean_swipe(&mut f, 120, 1000, 5);
        assert!(f.process_wheel(-120, t + 285));
        assert!(f.process_wheel(-120, t + 301));
        assert!(f.process_wheel(-120, t + 318));
        assert!(f.process_wheel(-120, t + 331));
        assert!(f.drain_injections().is_empty());
        // Must NOT expire at 45ms when 4 opposite ticks are already pending (waits 65ms)
        assert!(!f.process_wheel(-120, t + 376));
        assert_eq!(f.total_sustained_reversals, 1);
        assert_eq!(f.drain_injections(), vec![-120, -120, -120, -120]);
    }

    #[test]
    fn wwr_348ms_crisp_switch_flips_on_first_swipe_with_zero_wrong_topups() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S37->S38 in v2114_web_diag: 348ms gap W -> 32ms -> W -> 70ms -> R flips on swipe 1!
        let t1 = seed_clean_swipe(&mut f, 120, 1000, 5);
        let t2 = seed_clean_swipe(&mut f, 120, t1 + 250, 5);
        assert!(!f.process_wheel(120, t2 + 348));
        assert!(!f.process_wheel(120, t2 + 380)); // 32ms <= 35ms crisp 2nd tick
        assert!(!f.process_wheel(-120, t2 + 450)); // +70ms recovery tick flips DOWN immediately!
        assert_eq!(f.total_sustained_reversals, 1);
        // S38: 281ms later, 2 DOWN ticks pass through cleanly with zero wrong ticks
        assert!(!f.process_wheel(-120, t2 + 731));
        assert!(!f.process_wheel(-120, t2 + 789));
        assert_eq!(f.total_distance_topups, 0);
    }

    #[test]
    fn crisp_3_tick_post_400ms_switch_allows_43ms_gap_and_3tick_opp_never_topups() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S112 (406ms gap, R-15-R-43-R) and S18 (229ms, 3 opposite ticks must NOT top-up)
        let t1 = seed_clean_swipe(&mut f, -120, 1000, 5);
        let t2 = seed_clean_swipe(&mut f, -120, t1 + 250, 5);
        // S18: 229ms 3 opposite ticks convert forward with ZERO top-up amplification
        assert!(f.process_wheel(120, t2 + 229));
        assert_eq!(f.drain_injections(), vec![-120]);
        assert!(f.process_wheel(120, t2 + 255));
        assert!(f.process_wheel(120, t2 + 291));
        f.resolve_expired(t2 + 500);
        assert_eq!(f.drain_injections(), vec![-120, -120]);
        assert_eq!(f.total_distance_topups, 0);

        // S112: 406ms pause, 3 real UP ticks with 43ms gap flips cleanly on expiry
        let t3 = seed_clean_swipe(&mut f, -120, t2 + 800, 5);
        assert!(f.process_wheel(120, t3 + 406));
        assert!(f.process_wheel(120, t3 + 421));
        assert!(f.process_wheel(120, t3 + 464));
        f.resolve_expired(t3 + 560);
        assert_eq!(f.drain_injections(), vec![120, 120, 120]);
        assert!(!f.process_wheel(120, t3 + 760));
    }

    #[test]
    fn slow_reading_single_and_double_glitches_never_flip_direction() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S28-S29 (R - 51ms - R - 99ms - W) and S46 (R - 65ms - W - 63ms - W) in slow reading diag
        let t1 = seed_clean_swipe(&mut f, 120, 1000, 5);
        // S28: 51ms second same-dir tick releases probe immediately; lone 99ms opposite glitch must NOT flip to DOWN
        assert!(f.process_wheel(120, t1 + 500));
        assert!(!f.process_wheel(120, t1 + 551));
        assert_eq!(f.drain_injections(), vec![120]);
        assert!(f.process_wheel(-120, t1 + 650));
        f.resolve_expired(t1 + 800);
        assert_eq!(f.drain_injections(), vec![120]);

        // S46: 65ms into slow 63ms-apart double glitch must NOT trigger RWW expiry reversal
        assert!(f.process_wheel(120, t1 + 1500));
        assert!(f.process_wheel(-120, t1 + 1565));
        assert!(f.process_wheel(-120, t1 + 1628));
        f.resolve_expired(t1 + 1800);
        // Probe released + both slow glitches converted forward (all UP, zero DOWN flips!)
        let em = f.drain_injections();
        assert!(!em.is_empty());
        assert!(em.iter().all(|&d| d > 0), "Expected all UP, got {:?}", em);
    }

    #[test]
    fn slow_753ms_switch_preserves_swipe_start_gap_across_110ms_tick2() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S52 in slow reading diag: 753ms pause, then slow UP switch (0ms, +110ms, +51ms)
        let t = seed_clean_swipe(&mut f, -120, 1000, 5);
        assert!(f.process_wheel(120, t + 753));
        f.resolve_expired(t + 840); // stays held inside 115ms switch-zone hold (zero drop, zero backward convert)
        assert!(f.drain_injections().is_empty());
        // Tick 2 at +110ms arrives while tick 1 is still held cleanly
        assert!(f.process_wheel(120, t + 863));
        assert!(f.drain_injections().is_empty());
        // Tick 3 at +51ms reverses cleanly UP replaying both held ticks with zero dropped or wrong-way notches!
        assert!(!f.process_wheel(120, t + 914));
        assert_eq!(f.drain_injections(), vec![120, 120]);
    }

    #[test]
    fn slow_reading_cadence_skips_mid_pause_probe_for_zero_lag() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Seed steady slow reading: 2 slow clean swipes (50ms inter-tick gaps, >= 8 same-dir streak)
        let mut t = 1000;
        for _ in 0..5 {
            let _ = f.process_wheel(-120, t);
            t += 55;
        }
        f.resolve_expired(t + 150);
        let _ = f.drain_injections();
        t += 220;
        for _ in 0..5 {
            let _ = f.process_wheel(-120, t);
            t += 55;
        }
        f.resolve_expired(t + 150);
        let _ = f.drain_injections();
        let last_t = t - 55;
        // 500ms reading pause (between 380ms and 700ms): passes IMMEDIATELY with 0ms lag!
        assert!(!f.process_wheel(-120, last_t + 500));
        // Real >= 700ms pause still activates swipe-start probe
        assert!(f.process_wheel(-120, last_t + 1250));
    }

    #[test]
    fn crisp_312ms_4_tick_switch_flips_inline_on_tick4() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S62 in live v2.1.16 web diag: 312ms gap, 4 crisp UP ticks (16ms, 7ms, 24ms)
        let t = seed_clean_swipe(&mut f, -120, 1000, 5);
        assert!(f.process_wheel(120, t + 312));
        assert!(f.process_wheel(120, t + 328));
        assert!(f.process_wheel(120, t + 335));
        assert!(!f.process_wheel(120, t + 359));
        assert_eq!(f.total_sustained_reversals, 1);
        assert_eq!(f.drain_injections(), vec![120, 120, 120]);
    }

    #[test]
    fn rapid_298ms_switch_with_66ms_second_tick_emits_zero_wrong_topups() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S22 in live v2.1.16 web diag: 298ms gap, 66ms before tick 2 must NOT fire wrong-way top-ups
        let t1 = seed_clean_swipe(&mut f, 120, 1000, 5);
        let t2 = seed_clean_swipe(&mut f, 120, t1 + 250, 5);
        assert!(f.process_wheel(-120, t2 + 298));
        f.resolve_expired(t2 + 362); // +64ms: tick 1 converted at +45ms, 80ms top-up wait NOT reached yet!
        assert_eq!(f.drain_injections(), vec![120]);
        assert_eq!(f.total_distance_topups, 0);
        // Tick 2 arrives at +66ms, cancelling unstarted top-up cleanly, then ticks 3..5 flip DOWN
        assert!(f.process_wheel(-120, t2 + 364));
        assert!(f.process_wheel(-120, t2 + 394));
        assert!(f.process_wheel(-120, t2 + 414));
        assert!(!f.process_wheel(-120, t2 + 429));
        assert_eq!(f.drain_injections(), vec![-120, -120, -120]);
        assert_eq!(f.total_distance_topups, 0);
    }

    #[test]
    fn expired_live_probe_preserves_cumulative_opposite_tick_for_next_swipe() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S229 -> S230 in live v2.2.0 web diag:
        // 558ms pause probe W(UP) -> 69ms -> R(DOWN) expires; releasing probe must NOT wipe cum=1!
        let t = seed_clean_swipe(&mut f, 120, 1000, 5);
        assert!(f.process_wheel(120, t + 558));
        assert!(f.process_wheel(-120, t + 627));
        f.resolve_expired(t + 760);
        assert_eq!(f.drain_injections(), vec![120, 120]);
        // S230: 251ms later, real DOWN swipe must NOT backward-convert tick 1 to UP!
        assert!(f.process_wheel(-120, t + 878));
        assert!(f.drain_injections().is_empty());
    }

    #[test]
    fn topup_credit_prevents_overshoot_when_late_real_ticks_arrive_in_same_swipe() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces v2113 S145: target 4, W-2-W expires and tops up +2, then 3 late real R ticks arrive
        let t1 = seed_clean_swipe(&mut f, -120, 1000, 4);
        // Single 4-tick clean swipe immediately arms target = 4
        assert_eq!(f.topup_target(), None); // not yet finalized until next swipe starts
        assert!(f.process_wheel(120, t1 + 269)); // instant-converted (emitted 1)
        assert_eq!(f.topup_target(), Some(4));
        assert_eq!(f.drain_injections(), vec![-120]);
        assert!(f.process_wheel(120, t1 + 271)); // held 2nd glitch
        f.resolve_expired(t1 + 324); // converts 2nd + fires 2 paced top-ups (total 4, credit = 2)
        assert_eq!(f.drain_injections(), vec![-120, -120, -120]);
        // Two late real ticks at +70ms and +81ms are absorbed by credit (no overshoot above 4!)
        assert!(f.process_wheel(-120, t1 + 341));
        assert!(f.process_wheel(-120, t1 + 352));
        // 5th raw tick passes through (matching user's actual 5-notch raw swipe, zero overshoot!)
        assert!(!f.process_wheel(-120, t1 + 360));
        assert!(f.drain_injections().is_empty());
    }

    #[test]
    fn interrupted_partial_topup_resumes_to_exact_target_after_late_3rd_glitch() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces v215 S237: target 5, W-14-W tops up +2, 3rd W arrives at +55ms, credit absorbs it, remaining +1 finishes
        let t1 = seed_clean_swipe(&mut f, -120, 1000, 5);
        let t2 = seed_clean_swipe(&mut f, -120, t1 + 250, 5);
        assert!(f.process_wheel(120, t2 + 314));
        assert!(f.process_wheel(120, t2 + 328));
        f.resolve_expired(t2 + 381); // 2 converted + 2 paced top-ups delivered (4 total, 1 left)
        assert_eq!(f.drain_injections(), vec![-120, -120, -120, -120]);
        // 3rd glitch arrives at +55ms (t2 + 383), interrupting the final top-up tick
        assert!(f.process_wheel(120, t2 + 383));
        f.resolve_expired(t2 + 500); // 3rd glitch absorbed by credit, final +1 top-up completes exact target 5!
        assert_eq!(f.drain_injections(), vec![-120]);
        assert_eq!(f.total_distance_topups, 3);
        assert_eq!(f.next_hold_wait_ms(t2 + 500), None);
    }

    #[test]
    fn consecutive_wwr_phase_recoveries_break_lock_on_second_swipe() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S4->S5->S6->S7->S8 in v221_web_diag: two consecutive fast (<320ms) W-W-[65..120ms]-R swipes flip immediately on S6
        let t = seed_clean_swipe(&mut f, 120, 1000, 5);
        // S5: gap 252ms, W -> 60ms -> W -> 71ms -> R (counts 1st phase recovery)
        assert!(!f.process_wheel(120, t + 252));
        assert!(!f.process_wheel(120, t + 312));
        assert!(f.process_wheel(-120, t + 383));
        f.resolve_expired(t + 500);
        let _ = f.drain_injections();
        // S6: gap 265ms, W -> 34ms -> W -> 75ms -> R (2nd consecutive phase recovery -> flips DOWN immediately!)
        assert!(!f.process_wheel(120, t + 648));
        assert!(!f.process_wheel(120, t + 682));
        assert!(!f.process_wheel(-120, t + 757));
        assert_eq!(f.total_sustained_reversals, 1);
        // S7: subsequent lone UP glitch now converts forward to DOWN cleanly!
        assert!(f.process_wheel(120, t + 1010));
        assert_eq!(f.drain_injections(), vec![-120]);
    }

    #[test]
    fn post_450ms_switch_tolerates_81ms_reading_gap_without_inverting() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S26 in v221_dec31_diag: 586ms gap, R-31-R-81-R-23-R-35-R must NOT expire at 75ms and invert ticks 1-2
        let t = seed_clean_swipe(&mut f, -120, 1000, 5);
        assert!(f.process_wheel(120, t + 586));
        assert!(f.process_wheel(120, t + 617));
        assert!(f.drain_injections().is_empty());
        // +81ms gap stays inside switch-zone hold; tick 3 flips cleanly UP with zero wrong DOWN ticks!
        assert!(!f.process_wheel(120, t + 698));
        assert_eq!(f.total_sustained_reversals, 1);
        assert_eq!(f.drain_injections(), vec![120, 120]);
    }

    #[test]
    fn post_450ms_2_tick_reading_switch_releases_in_new_direction() {
        let mut f = ScrollFilter::new(false, 1200, true);
        // Reproduces S149 (584ms, R-54-R), S174 (574ms, R-67-R), and Dec 31 S76 (470ms, R-109-R)
        let t1 = seed_clean_swipe(&mut f, 120, 1000, 5);
        assert!(f.process_wheel(-120, t1 + 584));
        assert!(f.process_wheel(-120, t1 + 638));
        f.resolve_expired(t1 + 800);
        assert_eq!(f.drain_injections(), vec![-120, -120]);
        assert!(!f.process_wheel(-120, t1 + 1000));

        // 470ms pause with slower 109ms 2nd reading tick (Dec 31 S76)
        let t2 = seed_clean_swipe(&mut f, 120, t1 + 2000, 5);
        assert!(f.process_wheel(-120, t2 + 470));
        assert!(f.process_wheel(-120, t2 + 579));
        f.resolve_expired(t2 + 750);
        assert_eq!(f.drain_injections(), vec![-120, -120]);
    }
}
