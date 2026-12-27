//! Seeded Runs: every run has a seed, and a seed is a promise.
//!
//! Playtest evidence (2026-12-27, headless autopilot): the harness
//! seeded `Game::rng` with `seed_from_u64(1)` and played the "same"
//! run twice — 719 ticks / score 534 the first time, 1066 ticks /
//! score 612 the second. Seed 3 diverged harder: death at 1084
//! ticks vs still alive at the 3000-tick cap. Nothing was actually
//! seeded: real runs reseeded from entropy in `reset`, and the
//! simulation read the wall clock (bonus/poison expiry, power-up
//! durations, obstacle timers), so a run depended on how fast the
//! CPU happened to be. That quietly broke every system built on
//! reproducibility — the Daily Challenge was only daily until the
//! first bonus food expired, ghost races compared unlike boards,
//! and a bug report could never name the run that produced it.
//!
//! This module is the determinism engine that fixes it vertically:
//!
//! - Every run carries a `run_seed`. A fresh run draws one from
//!   entropy (and records it); a locked run (seed entry, retry,
//!   challenge period) replays the exact same board, food, arena
//!   shifts, contracts, and rivals for the same inputs.
//! - Simulation timers run on ticks, not wall time
//!   ([`TICKS_PER_SECOND`] nominal), so headless, terminal, and web
//!   agree tick for tick.
//! - A seed is shareable: [`SeedCode`] packs seed + mode +
//!   difficulty + board size into a checksummed `SNAKE-SEED-1.…`
//!   code another copy of the game can type in and race.
//! - A [`RunFingerprint`] hashes the run tick by tick, so two runs
//!   can prove they were identical (or find where they diverged)
//!   without storing a film.
//! - [`SeedStore`] remembers the best score per seed code, so
//!   retrying a seed is a rivalry with your past self.

use serde::{Deserialize, Serialize};

use super::{Difficulty, Game, GameMode, GameState};
use crate::snake::Point;

/// Nominal simulation rate. Tick-based timers convert their old
/// wall-clock seconds at this rate, matching the web fixed timestep
/// and the Replay Theater's playback rate.
pub const TICKS_PER_SECOND: u64 = 10;
/// Bonus food lifetime: the old 5 wall-clock seconds, in ticks.
pub const BONUS_TTL_TICKS: u32 = 50;
/// Poison food lifetime: the old 8 wall-clock seconds, in ticks.
pub const POISON_TTL_TICKS: u32 = 80;
/// Where best-per-seed records persist (next to the other stores).
pub const SEED_STORE_FILE: &str = "seeds.json";
/// Prefix of a shareable seed code.
pub const SEED_CODE_PREFIX: &str = "SNAKE-SEED-1.";

/// `SplitMix64` finalizer: a fast, well-distributed `u64` mixer used for
/// stream derivation, checksums, and fingerprinting.
#[must_use]
pub const fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// Derive an independent stream seed from a run seed, so subsystems
/// can draw randomness without perturbing each other's sequence.
#[must_use]
pub const fn derive_seed(seed: u64, stream: u64) -> u64 {
    splitmix64(seed ^ stream.wrapping_mul(0x9E37_79B9_7F4A_7C15))
}

/// Short human handle for a seed, e.g. `⌗3fa9c1`. Stable for the
/// life of the run; shown in the HUD and on the game-over card.
#[must_use]
pub fn seed_short_id(seed: u64) -> String {
    format!("⌗{:06x}", splitmix64(seed) & 0xFF_FFFF)
}

/// The seed a timed challenge mode locks to at an epoch second.
///
/// `None` for ordinary modes. This is the old
/// `reset`-time period seeding, lifted into one tested place: the
/// Daily Challenge really is the same board all day, everywhere.
#[must_use]
pub const fn challenge_seed(mode: GameMode, epoch_secs: u64) -> Option<u64> {
    let period = match mode {
        GameMode::SecondlyChallenge => 1,
        GameMode::MinutelyChallenge => 60,
        GameMode::HourlyChallenge => 3_600,
        GameMode::DailyChallenge => 86_400,
        GameMode::WeeklyChallenge => 86_400 * 7,
        GameMode::MonthlyChallenge => 86_400 * 30,
        GameMode::YearlyChallenge => 86_400 * 365,
        GameMode::DecadeChallenge => 86_400 * 3_650,
        GameMode::CenturyChallenge => 86_400 * 36_500,
        GameMode::MillenniumChallenge => 86_400 * 365_000,
        GameMode::EonChallenge => 86_400 * 365_000_000,
        _ => return None,
    };
    Some(epoch_secs / period)
}

/// Whether a mode's seed is locked by the calendar rather than
/// chosen by the player or drawn fresh.
#[must_use]
pub const fn is_challenge_mode(mode: GameMode) -> bool {
    challenge_seed(mode, 0).is_some()
}

const fn difficulty_index(difficulty: Difficulty) -> u8 {
    match difficulty {
        Difficulty::Easy => 0,
        Difficulty::Normal => 1,
        Difficulty::Hard => 2,
        Difficulty::Insane => 3,
        Difficulty::GodMode => 4,
    }
}

const fn difficulty_from_index(index: u8) -> Option<Difficulty> {
    match index {
        0 => Some(Difficulty::Easy),
        1 => Some(Difficulty::Normal),
        2 => Some(Difficulty::Hard),
        3 => Some(Difficulty::Insane),
        4 => Some(Difficulty::GodMode),
        _ => None,
    }
}

/// A shareable run identity: seed plus everything that changes what
/// the seed produces (mode, difficulty, board size). Two players
/// typing the same code race the same run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedCode {
    pub seed: u64,
    pub mode: GameMode,
    pub difficulty: Difficulty,
    pub width: u16,
    pub height: u16,
}

/// Crockford-style base32: no I/L/O/U, so codes survive being read
/// aloud and typed by hand.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

fn encode_base32(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for &byte in bytes {
        buffer = (buffer << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            let index = ((buffer >> bits) & 0x1F) as usize;
            out.push(char::from(ALPHABET[index]));
        }
    }
    if bits > 0 {
        let index = ((buffer << (5 - bits)) & 0x1F) as usize;
        out.push(char::from(ALPHABET[index]));
    }
    out
}

fn decode_base32(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for ch in text.chars() {
        let upper = ch.to_ascii_uppercase();
        // Forgive the classic transcription swaps.
        let normalized = match upper {
            'O' => '0',
            'I' | 'L' => '1',
            other => other,
        };
        let value = ALPHABET.iter().position(|&c| char::from(c) == normalized)?;
        buffer = (buffer << 5) | u32::try_from(value).ok()?;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push(u8::try_from((buffer >> bits) & 0xFF).ok()?);
        }
    }
    Some(out)
}

impl SeedCode {
    /// Payload layout: version, seed, mode index, difficulty, board,
    /// then a 2-byte checksum over everything before it.
    const PAYLOAD_LEN: usize = 1 + 8 + 2 + 1 + 2 + 2;
    const TOTAL_LEN: usize = Self::PAYLOAD_LEN + 2;

    fn payload(&self) -> [u8; Self::TOTAL_LEN] {
        let mode_index = GameMode::ALL
            .iter()
            .position(|&mode| mode == self.mode)
            .unwrap_or(0);
        let mut bytes = [0u8; Self::TOTAL_LEN];
        bytes[0] = 1;
        bytes[1..9].copy_from_slice(&self.seed.to_le_bytes());
        bytes[9..11].copy_from_slice(&u16::try_from(mode_index).unwrap_or(0).to_le_bytes());
        bytes[11] = difficulty_index(self.difficulty);
        bytes[12..14].copy_from_slice(&self.width.to_le_bytes());
        bytes[14..16].copy_from_slice(&self.height.to_le_bytes());
        let checksum = Self::checksum(&bytes[..Self::PAYLOAD_LEN]);
        bytes[16..18].copy_from_slice(&checksum.to_le_bytes());
        bytes
    }

    fn checksum(payload: &[u8]) -> u16 {
        let mut hash: u64 = 0x534E_414B_4553_4545; // "SNAKESEE"
        for &byte in payload {
            hash = splitmix64(hash ^ u64::from(byte));
        }
        u16::try_from(hash & 0xFFFF).unwrap_or(0)
    }

    /// The shareable text form, grouped for reading:
    /// `SNAKE-SEED-1.ABCD-EFGH-…`.
    #[must_use]
    pub fn encode(&self) -> String {
        let raw = encode_base32(&self.payload());
        let mut grouped = String::with_capacity(raw.len() + raw.len() / 4);
        for (index, ch) in raw.chars().enumerate() {
            if index > 0 && index % 4 == 0 {
                grouped.push('-');
            }
            grouped.push(ch);
        }
        format!("{SEED_CODE_PREFIX}{grouped}")
    }

    /// Parse a seed code, with or without prefix/grouping dashes.
    /// Returns `None` on a bad checksum, unknown mode/difficulty,
    /// or an implausible board — a typo must never silently start
    /// a different run than the one that was shared.
    #[must_use]
    pub fn decode(text: &str) -> Option<Self> {
        let trimmed = text.trim();
        let body = trimmed
            .strip_prefix(SEED_CODE_PREFIX)
            .or_else(|| trimmed.strip_prefix("snake-seed-1."))
            .unwrap_or(trimmed);
        let compact: String = body.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
        let bytes = decode_base32(&compact)?;
        if bytes.len() != Self::TOTAL_LEN || bytes[0] != 1 {
            return None;
        }
        let stored = u16::from_le_bytes([bytes[16], bytes[17]]);
        if stored != Self::checksum(&bytes[..Self::PAYLOAD_LEN]) {
            return None;
        }
        let seed = u64::from_le_bytes(bytes[1..9].try_into().ok()?);
        let mode_index = usize::from(u16::from_le_bytes([bytes[9], bytes[10]]));
        let mode = *GameMode::ALL.get(mode_index)?;
        let difficulty = difficulty_from_index(bytes[11])?;
        let width = u16::from_le_bytes([bytes[12], bytes[13]]);
        let height = u16::from_le_bytes([bytes[14], bytes[15]]);
        if !(8..=200).contains(&width) || !(8..=200).contains(&height) {
            return None;
        }
        Some(Self {
            seed,
            mode,
            difficulty,
            width,
            height,
        })
    }
}

/// What the seed entry screen accepted: a full code (mode/board
/// included) or a bare seed number for the current setup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedInput {
    Code(SeedCode),
    Bare(u64),
}

/// Parse player-typed seed text: a `SNAKE-SEED-1.…` code, a decimal
/// seed, or a `0x…` hex seed.
#[must_use]
pub fn parse_seed_input(text: &str) -> Option<SeedInput> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(code) = SeedCode::decode(trimmed) {
        return Some(SeedInput::Code(code));
    }
    if let Some(hex) = trimmed.strip_prefix("0x").or_else(|| trimmed.strip_prefix("0X")) {
        return u64::from_str_radix(hex, 16).ok().map(SeedInput::Bare);
    }
    trimmed.parse::<u64>().ok().map(SeedInput::Bare)
}

/// Incremental hash of a run, fed once per tick.
///
/// Two runs with the same seed and inputs end with the same
/// fingerprint; the first
/// tick where fingerprints differ is where the runs diverged.
/// Cheap enough to always record, small enough to print anywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunFingerprint {
    hash: u64,
    pub ticks: u32,
}

impl Default for RunFingerprint {
    fn default() -> Self {
        Self::new()
    }
}

impl RunFingerprint {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            hash: 0xCBF2_9CE4_8422_2325,
            ticks: 0,
        }
    }

    /// Fold one tick of run state into the fingerprint.
    pub fn feed(&mut self, head: Point, food: Point, score: u32, length: usize, lives: u32) {
        let mut mixed = self.hash;
        for value in [
            u64::from(head.x),
            u64::from(head.y),
            u64::from(food.x),
            u64::from(food.y),
            u64::from(score),
            u64::try_from(length).unwrap_or(u64::MAX),
            u64::from(lives),
        ] {
            mixed = splitmix64(mixed ^ value.wrapping_mul(0x100_0000_01B3));
        }
        self.hash = mixed;
        self.ticks = self.ticks.saturating_add(1);
    }

    #[must_use]
    pub const fn value(&self) -> u64 {
        self.hash
    }

    /// Eight hex digits: enough to compare runs at a glance.
    #[must_use]
    pub fn short(&self) -> String {
        format!("{:08x}", self.hash & 0xFFFF_FFFF)
    }
}

/// Best known result on one seed code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeedRecord {
    pub code: String,
    pub seed: u64,
    pub mode: GameMode,
    pub best_score: u32,
    pub best_food: u32,
    pub attempts: u32,
    /// Fingerprint of the best-scoring attempt, so a claimed score
    /// on a shared seed can be checked against a replay of it.
    pub best_fingerprint: String,
}

/// Persisted best-per-seed table (`seeds.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SeedStore {
    pub records: Vec<SeedRecord>,
}

/// Cap on remembered seeds; the least recently attempted fall off.
pub const MAX_SEED_RECORDS: usize = 64;

impl SeedStore {
    #[must_use]
    pub fn get(&self, code: &str) -> Option<&SeedRecord> {
        self.records.iter().find(|record| record.code == code)
    }

    /// Record a finished attempt. Returns true when it set a new
    /// best for the seed (the caller announces it).
    pub fn record(
        &mut self,
        code: &SeedCode,
        score: u32,
        food: u32,
        fingerprint: &RunFingerprint,
    ) -> bool {
        let text = code.encode();
        if let Some(existing) = self.records.iter_mut().find(|record| record.code == text) {
            existing.attempts = existing.attempts.saturating_add(1);
            if score > existing.best_score {
                existing.best_score = score;
                existing.best_food = food;
                existing.best_fingerprint = fingerprint.short();
                return true;
            }
            return false;
        }
        self.records.push(SeedRecord {
            code: text,
            seed: code.seed,
            mode: code.mode,
            best_score: score,
            best_food: food,
            attempts: 1,
            best_fingerprint: fingerprint.short(),
        });
        if self.records.len() > MAX_SEED_RECORDS {
            self.records.remove(0);
        }
        true
    }

    /// Most recent records first, for the seed entry screen.
    #[must_use]
    pub fn recent(&self, limit: usize) -> Vec<&SeedRecord> {
        self.records.iter().rev().take(limit).collect()
    }
}

/// Input for the seed entry screen, shared by terminal and web.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeedEntryInput {
    Char(char),
    Backspace,
    /// Start the typed seed/code.
    Submit,
    /// Start today's Daily Challenge seed in Single Player.
    Daily,
    /// Start a fresh random seed (recorded, so it can be retried).
    Random,
    Back,
}

/// Seed entry screen state: the typed buffer plus the last error,
/// so a bad checksum explains itself instead of starting silently.
#[derive(Clone, Debug, Default)]
pub struct SeedEntry {
    pub buffer: String,
    pub error: Option<String>,
    /// Daily seed on offer, computed when the screen opens.
    pub daily_seed: u64,
}

impl SeedEntry {
    /// Longest accepted input: a full grouped code with room.
    pub const MAX_LEN: usize = 64;

    pub fn push(&mut self, ch: char) {
        if self.buffer.len() < Self::MAX_LEN && !ch.is_control() {
            self.buffer.push(ch);
            self.error = None;
        }
    }

    pub fn pop(&mut self) {
        self.buffer.pop();
        self.error = None;
    }

    /// Lines the entry screen renders (terminal and web share them).
    #[must_use]
    pub fn lines(&self, store: &SeedStore) -> Vec<String> {
        let mut lines = vec![
            "SEEDED RUN".to_string(),
            "Every seed is the same board, food, arena, contracts".to_string(),
            "and rivals — race a friend's code, or retry your own.".to_string(),
            String::new(),
            format!("Seed or code: {}_", self.buffer),
        ];
        if let Some(error) = &self.error {
            lines.push(error.clone());
        }
        lines.push(String::new());
        lines.push(format!(
            "Enter: start   D: daily seed {}   R: random seed   Esc: back",
            seed_short_id(self.daily_seed)
        ));
        let recent = store.recent(5);
        if !recent.is_empty() {
            lines.push(String::new());
            lines.push("Your seeds (best score / attempts):".to_string());
            for record in recent {
                lines.push(format!(
                    "  {} {:?} best {} ({}x)",
                    seed_short_id(record.seed),
                    record.mode,
                    record.best_score,
                    record.attempts
                ));
            }
        }
        lines
    }
}

/// HUD label for the live run's seed. Locked runs (entered, retried,
/// challenge) say so; fresh runs still name their seed so it can be
/// shared or retried after the fact.
#[must_use]
pub fn seed_hud_label(seed: u64, locked: bool) -> String {
    if locked {
        format!("Seed {} locked", seed_short_id(seed))
    } else {
        format!("Seed {}", seed_short_id(seed))
    }
}

/// Game-over summary lines: the code that recreates this exact run,
/// its fingerprint, and the best known score on it.
#[must_use]
pub fn seed_summary_lines(
    code: &SeedCode,
    fingerprint: &RunFingerprint,
    store: &SeedStore,
) -> Vec<String> {
    let mut lines = vec![
        format!("Seed {} · run fingerprint {}", seed_short_id(code.seed), fingerprint.short()),
        code.encode(),
    ];
    if let Some(record) = store.get(&code.encode()) {
        lines.push(format!(
            "Best on this seed: {} ({} attempt{})",
            record.best_score,
            record.attempts,
            if record.attempts == 1 { "" } else { "s" }
        ));
    }
    lines
}

impl Game {
    /// The shareable code for the run in progress (or just finished).
    #[must_use]
    pub const fn seed_code(&self) -> SeedCode {
        SeedCode {
            seed: self.run_seed,
            mode: self.mode,
            difficulty: self.difficulty,
            width: self.width,
            height: self.height,
        }
    }

    /// Lock the next run to `seed`: `reset` will generate the exact
    /// same board/food/arena/contracts/rivals for the same inputs.
    pub const fn set_run_seed(&mut self, seed: u64) {
        self.run_seed = seed;
        self.seed_locked = true;
    }

    /// Unlock the seed: the next reset draws (and records) a fresh one.
    pub const fn clear_run_seed(&mut self) {
        self.seed_locked = false;
    }

    /// Retry the current run's seed from the top.
    pub fn retry_seed(&mut self) {
        self.seed_locked = true;
        self.reset();
        self.announce_seed_locked("Retrying seed");
    }

    /// Start over on a fresh seed.
    pub fn new_seed_run(&mut self) {
        self.seed_locked = false;
        self.reset();
    }

    fn announce_seed_locked(&mut self, verb: &str) {
        self.emit_audio(crate::audio::AudioEvent::SeedLocked);
        self.announcer.push(
            self.tick_counter,
            crate::accessibility::AnnouncementKind::Seed,
            format!(
                "{verb} {} — same board, same food, same rivals",
                seed_short_id(self.run_seed)
            ),
        );
    }

    /// Open the seed entry screen, refreshing the daily seed on
    /// offer and the best-per-seed table.
    pub fn open_seed_entry(&mut self) {
        self.load_seed_store();
        let epoch = web_time::SystemTime::now()
            .duration_since(web_time::SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        self.seed_entry.daily_seed =
            challenge_seed(GameMode::DailyChallenge, epoch).unwrap_or(0);
        self.seed_entry.error = None;
        self.state = GameState::SeedEntry;
    }

    /// Handle one seed-entry input; starting a run resets into it.
    pub fn handle_seed_entry_input(&mut self, input: SeedEntryInput) {
        match input {
            SeedEntryInput::Char(ch) => {
                // D/R are shortcuts only on an empty buffer; inside a
                // code they are ordinary base32 characters.
                if self.seed_entry.buffer.is_empty() && matches!(ch, 'd' | 'D') {
                    self.start_seeded(self.seed_entry.daily_seed, GameMode::SinglePlayer);
                } else if self.seed_entry.buffer.is_empty() && matches!(ch, 'r' | 'R') {
                    self.mode = GameMode::SinglePlayer;
                    self.new_seed_run();
                    self.announce_seed_locked("Random seed");
                } else {
                    self.seed_entry.push(ch);
                }
            },
            SeedEntryInput::Backspace => self.seed_entry.pop(),
            SeedEntryInput::Daily => {
                self.start_seeded(self.seed_entry.daily_seed, GameMode::SinglePlayer);
            },
            SeedEntryInput::Random => {
                self.mode = GameMode::SinglePlayer;
                self.new_seed_run();
                self.announce_seed_locked("Random seed");
            },
            SeedEntryInput::Back => {
                self.state = GameState::Menu;
                self.emit_audio(crate::audio::AudioEvent::UiBack);
            },
            SeedEntryInput::Submit => match parse_seed_input(&self.seed_entry.buffer) {
                Some(SeedInput::Bare(seed)) => {
                    let mode = if self.mode == GameMode::Campaign {
                        GameMode::SinglePlayer
                    } else {
                        self.mode
                    };
                    self.start_seeded(seed, mode);
                },
                Some(SeedInput::Code(code)) => {
                    self.width = code.width;
                    self.height = code.height;
                    self.difficulty = code.difficulty;
                    self.start_seeded(code.seed, code.mode);
                },
                None => {
                    self.seed_entry.error = Some(
                        "Not a seed or code — check for typos (codes are checksummed)."
                            .to_string(),
                    );
                    self.emit_audio(crate::audio::AudioEvent::UiBack);
                },
            },
        }
    }

    fn start_seeded(&mut self, seed: u64, mode: GameMode) {
        self.mode = mode;
        self.set_run_seed(seed);
        self.seed_entry.buffer.clear();
        self.reset();
        self.announce_seed_locked("Seed locked");
    }

    /// Record the finished run against its seed and persist the
    /// table. Bot runs and unpersisted sessions never write, the
    /// same rule ghost/replay stores follow. Returns true on a new
    /// best for the seed.
    pub fn finish_seed_record(&mut self) -> bool {
        if self.used_bot_this_session {
            return false;
        }
        let code = self.seed_code();
        let fingerprint = self.fingerprint;
        let new_best = self
            .seed_store
            .record(&code, self.score, self.food_eaten_session, &fingerprint);
        self.save_seed_store();
        if new_best {
            self.announcer.push(
                self.tick_counter,
                crate::accessibility::AnnouncementKind::Seed,
                format!(
                    "New best on seed {}: {}",
                    seed_short_id(self.run_seed),
                    self.score
                ),
            );
        }
        new_best
    }
}
