//! B09 — original Bank Street source goon timeline labels and spawn metadata.
//!
//! Original SHA-checked FWS root frame 20 ZERO-BASED, game #1075:
//! #880 (four named goons), #964 (six named goons); each sprite has 89
//! SOURCE timeline frames and the same nine source labels. A parent-frame
//! label span is NOT the AVM1 animation duration/AI policy in live gameplay.
//!
//! All metadata remains dormant. No source sprites, AI, audio, attacks,
//! enemy hitboxes, 1B transition, or runtime Flash/Python are activated.
#![allow(dead_code)]
use crate::collision::CollisionMask;
use crate::stage::{GameDepth, GamePos, LevelPos, StageId};

/// Checks 1D swept segment overlap `[prev_x.min(cur_x) - half_w, prev_x.max(cur_x) + half_w]`.
#[inline]
pub(crate) fn segment_overlaps_x(prev_x: f32, cur_x: f32, target_x: f32, half_w: f32) -> bool {
    let (lo, hi) = if prev_x <= cur_x { (prev_x, cur_x) } else { (cur_x, prev_x) };
    target_x >= lo - half_w && target_x <= hi + half_w
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceGoonLabel {
    pub name: &'static str,
    pub first_frame_zero_based: u16,
    pub end_frame_exclusive: u16,
}

/// Original source labels from the two DefineSprite 89-frame timelines.
/// The stand label has nine authored parent frames; all later spans ten.
pub const GOON_LABELS: [SourceGoonLabel; 9] = [
    SourceGoonLabel { name: "stand", first_frame_zero_based: 0, end_frame_exclusive: 9 },
    SourceGoonLabel { name: "walk", first_frame_zero_based: 9, end_frame_exclusive: 19 },
    SourceGoonLabel { name: "retreat", first_frame_zero_based: 19, end_frame_exclusive: 29 },
    SourceGoonLabel { name: "attack", first_frame_zero_based: 29, end_frame_exclusive: 39 },
    SourceGoonLabel { name: "hurt", first_frame_zero_based: 39, end_frame_exclusive: 49 },
    SourceGoonLabel { name: "fall", first_frame_zero_based: 49, end_frame_exclusive: 59 },
    SourceGoonLabel { name: "die", first_frame_zero_based: 59, end_frame_exclusive: 69 },
    SourceGoonLabel { name: "idle", first_frame_zero_based: 69, end_frame_exclusive: 79 },
    SourceGoonLabel { name: "intro", first_frame_zero_based: 79, end_frame_exclusive: 89 },
];

/// Original depth-1 child movie clip within a labeled 89-frame parent.
/// Ranges index separately baked family frames, not 89-frame parent snapshots.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceGoonChildClip {
    pub name: &'static str,
    pub source_child_symbol_id: u16,
    pub first_frame_inclusive: u16,
    pub end_frame_exclusive: u16,
}
impl SourceGoonChildClip {
    pub const fn frame_count(self) -> u16 {
        self.end_frame_exclusive - self.first_frame_inclusive
    }
}

/// Original source child frames for family A; NOT game ticks or AI durations.
pub const GOON_A_CLIPS: [SourceGoonChildClip; 9] = [
    SourceGoonChildClip { name: "stand", source_child_symbol_id: 799, first_frame_inclusive: 0, end_frame_exclusive: 1 },
    SourceGoonChildClip { name: "walk", source_child_symbol_id: 824, first_frame_inclusive: 1, end_frame_exclusive: 11 },
    SourceGoonChildClip { name: "retreat", source_child_symbol_id: 834, first_frame_inclusive: 11, end_frame_exclusive: 21 },
    SourceGoonChildClip { name: "attack", source_child_symbol_id: 847, first_frame_inclusive: 21, end_frame_exclusive: 31 },
    SourceGoonChildClip { name: "hurt", source_child_symbol_id: 854, first_frame_inclusive: 31, end_frame_exclusive: 37 },
    SourceGoonChildClip { name: "fall", source_child_symbol_id: 873, first_frame_inclusive: 37, end_frame_exclusive: 45 },
    SourceGoonChildClip { name: "die", source_child_symbol_id: 879, first_frame_inclusive: 45, end_frame_exclusive: 53 },
    SourceGoonChildClip { name: "idle", source_child_symbol_id: 799, first_frame_inclusive: 53, end_frame_exclusive: 54 },
    SourceGoonChildClip { name: "intro", source_child_symbol_id: 799, first_frame_inclusive: 54, end_frame_exclusive: 55 },
];

/// Original source child frames for family B; NOT game ticks or AI durations.
pub const GOON_B_CLIPS: [SourceGoonChildClip; 9] = [
    SourceGoonChildClip { name: "stand", source_child_symbol_id: 883, first_frame_inclusive: 0, end_frame_exclusive: 1 },
    SourceGoonChildClip { name: "walk", source_child_symbol_id: 915, first_frame_inclusive: 1, end_frame_exclusive: 12 },
    SourceGoonChildClip { name: "retreat", source_child_symbol_id: 923, first_frame_inclusive: 12, end_frame_exclusive: 23 },
    SourceGoonChildClip { name: "attack", source_child_symbol_id: 939, first_frame_inclusive: 23, end_frame_exclusive: 33 },
    SourceGoonChildClip { name: "hurt", source_child_symbol_id: 944, first_frame_inclusive: 33, end_frame_exclusive: 39 },
    SourceGoonChildClip { name: "fall", source_child_symbol_id: 959, first_frame_inclusive: 39, end_frame_exclusive: 47 },
    SourceGoonChildClip { name: "die", source_child_symbol_id: 963, first_frame_inclusive: 47, end_frame_exclusive: 55 },
    SourceGoonChildClip { name: "idle", source_child_symbol_id: 883, first_frame_inclusive: 55, end_frame_exclusive: 56 },
    SourceGoonChildClip { name: "intro", source_child_symbol_id: 939, first_frame_inclusive: 56, end_frame_exclusive: 66 },
];

/// Original source child frames for Labs 2A/2B goons (`#1365`); total 69 frames.
pub const GOON_LABS_C_CLIPS: [SourceGoonChildClip; 9] = [
    SourceGoonChildClip { name: "stand", source_child_symbol_id: 1340, first_frame_inclusive: 0, end_frame_exclusive: 1 },
    SourceGoonChildClip { name: "walk", source_child_symbol_id: 1348, first_frame_inclusive: 1, end_frame_exclusive: 18 },
    SourceGoonChildClip { name: "retreat", source_child_symbol_id: 1349, first_frame_inclusive: 18, end_frame_exclusive: 35 },
    SourceGoonChildClip { name: "attack", source_child_symbol_id: 1358, first_frame_inclusive: 35, end_frame_exclusive: 47 },
    SourceGoonChildClip { name: "hurt", source_child_symbol_id: 1362, first_frame_inclusive: 47, end_frame_exclusive: 52 },
    SourceGoonChildClip { name: "fall", source_child_symbol_id: 1363, first_frame_inclusive: 52, end_frame_exclusive: 60 },
    SourceGoonChildClip { name: "die", source_child_symbol_id: 1364, first_frame_inclusive: 60, end_frame_exclusive: 67 },
    SourceGoonChildClip { name: "idle", source_child_symbol_id: 1340, first_frame_inclusive: 67, end_frame_exclusive: 68 },
    SourceGoonChildClip { name: "intro", source_child_symbol_id: 1340, first_frame_inclusive: 68, end_frame_exclusive: 69 },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GoonSourceTimeline {
    pub source_symbol_id: u16,
    pub parent_frame_count: u16,
}

pub const GOON_TIMELINES: [GoonSourceTimeline; 2] = [
    GoonSourceTimeline { source_symbol_id: 880, parent_frame_count: 89 },
    GoonSourceTimeline { source_symbol_id: 964, parent_frame_count: 89 },
];

impl GoonSourceTimeline {
    /// True source child selected by this outer label, not a playback policy.
    pub fn source_child_clip(self, name: &str) -> Option<SourceGoonChildClip> {
        let clips: &[SourceGoonChildClip; 9] = match self.source_symbol_id {
            880 => &GOON_A_CLIPS,
            964 => &GOON_B_CLIPS,
            _ => return None,
        };
        clips.iter().copied().find(|clip| clip.name == name)
    }

    /// Timeline lookup only. The original script controls actual looping,
    /// playback rates, state selection and individual child clip timing.
    pub fn source_label(self, frame_zero_based: u16) -> Option<SourceGoonLabel> {
        if frame_zero_based >= self.parent_frame_count {
            return None;
        }
        GOON_LABELS.iter().copied().find(|label|
            label.first_frame_zero_based <= frame_zero_based
            && frame_zero_based < label.end_frame_exclusive)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BankGoonSpawn {
    pub name: &'static str,
    pub symbol_id: u16,
    /// Original GAME #1075 direct depth (not ground #782 nested depth).
    pub game_depth: GameDepth,
    /// Original game-local placement translation, NOT world camera pixels.
    pub x_game: f32,
    pub y_game: f32,
}

impl BankGoonSpawn {
    #[inline]
    pub fn game_pos(self) -> GamePos {
        GamePos::new(self.x_game, self.y_game)
    }

    #[inline]
    pub fn level_pos(self) -> LevelPos {
        StageId::Level1B.descriptor().to_level_pos(self.game_pos())
    }

    #[inline]
    pub fn level_local(self) -> (f32, f32) {
        let p = self.level_pos();
        (p.x, p.y)
    }
}

/// Ten ORIGINAL game #1075 frame-0 goon instances in authored depth order.
pub const BANK_GOON_SPAWNS: [BankGoonSpawn; 10] = [
    BankGoonSpawn { name: "goon1", symbol_id: 880, game_depth: GameDepth(1105), x_game: -1086.15_f32, y_game: 398.1_f32 },
    BankGoonSpawn { name: "goon2", symbol_id: 964, game_depth: GameDepth(1107), x_game: -746.15_f32, y_game: 398.1_f32 },
    BankGoonSpawn { name: "goon4", symbol_id: 880, game_depth: GameDepth(1109), x_game: -2074.85_f32, y_game: 398.1_f32 },
    BankGoonSpawn { name: "goon3", symbol_id: 964, game_depth: GameDepth(1111), x_game: -1734.85_f32, y_game: 398.1_f32 },
    BankGoonSpawn { name: "goon6", symbol_id: 964, game_depth: GameDepth(1113), x_game: -3466.85_f32, y_game: 398.1_f32 },
    BankGoonSpawn { name: "goon5", symbol_id: 964, game_depth: GameDepth(1115), x_game: -3126.85_f32, y_game: 398.1_f32 },
    BankGoonSpawn { name: "goon7", symbol_id: 964, game_depth: GameDepth(1117), x_game: -5364.85_f32, y_game: 398.1_f32 },
    BankGoonSpawn { name: "goon9", symbol_id: 880, game_depth: GameDepth(1119), x_game: -5970.75_f32, y_game: 398.1_f32 },
    BankGoonSpawn { name: "goon8", symbol_id: 880, game_depth: GameDepth(1121), x_game: -4976.85_f32, y_game: 398.1_f32 },
    BankGoonSpawn { name: "goon10", symbol_id: 964, game_depth: GameDepth(1123), x_game: -6110.45_f32, y_game: 398.1_f32 },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GoonState {
    Idle,
    Stand,
    Walk,
    Retreat,
    Attack,
    Hurt,
    Fall,
    Die,
    Intro,
}

impl GoonState {
    pub const fn label_name(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Stand => "stand",
            Self::Walk => "walk",
            Self::Retreat => "retreat",
            Self::Attack => "attack",
            Self::Hurt => "hurt",
            Self::Fall => "fall",
            Self::Die => "die",
            Self::Intro => "intro",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GoonFamily {
    A,     // DefineSprite #880
    B,     // DefineSprite #964
    LabsC, // DefineSprite #1365
}

impl GoonFamily {
    pub const fn symbol_id(self) -> u16 {
        match self {
            Self::A => 880,
            Self::B => 964,
            Self::LabsC => 1365,
        }
    }

    pub fn clips(self) -> &'static [SourceGoonChildClip; 9] {
        match self {
            Self::A => &GOON_A_CLIPS,
            Self::B => &GOON_B_CLIPS,
            Self::LabsC => &GOON_LABS_C_CLIPS,
        }
    }

    pub fn child_clip(self, state: GoonState) -> SourceGoonChildClip {
        let name = state.label_name();
        let clips = self.clips();
        for clip in clips {
            if clip.name == name {
                return *clip;
            }
        }
        clips[0]
    }
}

/// Deterministic pseudo-random number generator for goon AI decisions.
/// Uses 64-bit XorShift64* and produces f32 in [0.0, 1.0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GoonRng {
    pub state: u64,
}

impl GoonRng {
    pub const fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x853c49e6748fea9b } else { seed },
        }
    }

    #[inline]
    pub fn next_f32(&mut self) -> f32 {
        self.state ^= self.state >> 12;
        self.state ^= self.state << 25;
        self.state ^= self.state >> 27;
        let x = self.state.wrapping_mul(0x2545F4914F6CDD1D);
        let v = (x >> 40) as u32;
        (v as f32) / 16777216.0_f32
    }
}

impl Default for GoonRng {
    fn default() -> Self {
        Self::new(0x1337_BCB1_0000)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GoonCombatSound {
    Punch,
    Punch2,
    Kick,
    Metal(u8),
    Bam,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerCombatContext {
    pub x_game: f32,
    pub y_game: f32,
    pub dir: i32,
    pub is_attacking: bool,
    pub is_invincible: bool,
    pub state_name: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GoonCombatEvent {
    Sound(GoonCombatSound),
    Score(u32),
    PlayerHurt { damage: i32 },
    Wave2Spawned { count: usize },
    StageComplete,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BankGoon {
    pub name: &'static str,
    pub family: GoonFamily,
    pub stage_id: StageId,
    pub scale: f32,
    pub game_depth: GameDepth,
    pub x: f32,
    pub y: f32,
    pub dir: i8, // -1: left, 1: right
    pub state: GoonState,
    pub frame: u16, // child frame within state's clip
    pub health: i32,
    pub max_health: i32,
    pub strength: i32,
    pub speed: f32,
    pub attack_count: f32,
    pub fall_count: u16,
    pub flash: u16,
    pub invincible: bool,
    pub visible: bool,
    pub active: bool,
    pub hit_count: u32,
    pub is_wave2: bool,
    pub spawn_index: usize,
    pub blocked_ticks: u8,
}


/**
 * Original AVM1 goonAI retreat exit (source body offsets 117301..117491).
 *
 * The threshold's random draw is skipped when attack_count > 5; after
 * qualifying, two more independent draws choose Attack or Walk.
 * This function models the recovered branch order, not Flash's RNG seed.
 */
fn source_retreat_exit_choice(attack_count: f32, range: f32, rng: &mut GoonRng) -> Option<GoonState> {
    if !(attack_count > 5.0 || range > 250.0 + rng.next_f32() * 100.0) {
        return None;
    }
    if rng.next_f32() - rng.next_f32() > 0.5 {
        Some(GoonState::Attack)
    } else {
        Some(GoonState::Walk)
    }
}

impl BankGoon {
    pub fn from_spawn(spawn: BankGoonSpawn) -> Self {
        Self::from_spawn_with_index(spawn, 0)
    }

    pub fn from_spawn_with_index(spawn: BankGoonSpawn, spawn_index: usize) -> Self {
        let family = match spawn.symbol_id {
            880 => GoonFamily::A,
            964 => GoonFamily::B,
            _ => GoonFamily::A,
        };
        Self {
            name: spawn.name,
            family,
            stage_id: StageId::Level1B,
            scale: 1.0,
            game_depth: spawn.game_depth,
            x: spawn.x_game,
            y: spawn.y_game,
            dir: -1,
            state: GoonState::Idle,
            frame: 0,
            health: 32,
            max_health: 32,
            strength: 5,
            speed: 9.0,
            attack_count: 0.0,
            fall_count: 0,
            flash: 0,
            invincible: false,
            visible: true,
            active: true,
            hit_count: 0,
            is_wave2: false,
            spawn_index,
            blocked_ticks: 0,
        }
    }

    /// Initializes a `Level 2A` Labs goon (`#1365`, `health=70`, `strength=10`, `speed=6`, `dir=1`).
    pub fn from_labs2a(spawn: crate::stage::LabsEnemyPlacement, spawn_index: usize) -> Self {
        Self {
            name: spawn.name,
            family: GoonFamily::LabsC,
            stage_id: StageId::Level2A,
            scale: spawn.sx,
            game_depth: GameDepth(spawn.depth),
            x: spawn.x,
            y: spawn.y,
            dir: 1,
            state: GoonState::Idle,
            frame: 0,
            health: 70,
            max_health: 70,
            strength: 10,
            speed: 6.0,
            attack_count: 0.0,
            fall_count: 0,
            flash: 0,
            invincible: false,
            visible: true,
            active: true,
            hit_count: 0,
            is_wave2: false,
            spawn_index,
            blocked_ticks: 0,
        }
    }

    #[inline]
    pub fn game_pos(&self) -> GamePos {
        GamePos::new(self.x, self.y)
    }

    #[inline]
    pub fn level_pos(&self) -> LevelPos {
        self.stage_id.descriptor().to_level_pos(self.game_pos())
    }

    pub fn set_state(&mut self, new_state: GoonState) {
        if self.state != new_state {
            self.state = new_state;
            self.frame = 0;
        }
    }

    /// Vertical sprite bounds `(min_y, max_y)` in Game-local coords.
    /// Both `#880`/`#964` (`BankStreet`) and `#1365` (`Labs`) have foot anchors (`(0,0)` at feet)
    /// extending ~127..150px upward, so standing Batarang shots (`player.y_game - 20`) intersect.
    #[inline]
    fn batarang_y_bounds(&self) -> (f32, f32) {
        let height = match self.family {
            GoonFamily::LabsC => 150.0 * self.scale.abs().max(0.9),
            GoonFamily::A | GoonFamily::B => 130.0 * self.scale.abs().max(1.0),
        };
        (self.y - height, self.y + 10.0)
    }

    /// Flash AVM1 `checkPlayer(this, dir, -20)` vertical alignment:
    /// goon `self.y` is anchored at feet/floor while `player_y_game` is Batman's waist (~75px above feet).
    #[inline]
    fn same_combat_plane(&self, player_y_game: f32) -> bool {
        // Standing Batman waist sits ~75px above floor while goons span ~145px tall.
        // Covers standing, crouching, and mid-air jump punches/kicks while isolating floors >= 396px apart.
        player_y_game >= self.y - 165.0 && player_y_game <= self.y + 45.0
    }

    /// Check if a flying batarang segment hits this goon (prevents fast 50px/tick tunneling).
    pub fn apply_batarang_segment_hit(
        &mut self,
        bat_prev_x: f32,
        bat_x: f32,
        bat_y: f32,
        events: &mut Vec<GoonCombatEvent>,
    ) -> bool {
        if !self.active || self.health <= 0 {
            return false;
        }
        if self.state == GoonState::Hurt || self.state == GoonState::Fall || self.state == GoonState::Die {
            return false;
        }
        let hit_x = segment_overlaps_x(bat_prev_x, bat_x, self.x, 40.0);
        let (min_y, max_y) = self.batarang_y_bounds();
        let hit_y = bat_y >= min_y && bat_y <= max_y;
        if hit_x && hit_y {
            self.health -= 5;
            events.push(GoonCombatEvent::Sound(GoonCombatSound::Kick));
            if self.health <= 0 {
                self.health = 0;
                self.set_state(GoonState::Die);
                self.hit_count = 0;
                events.push(GoonCombatEvent::Score(100));
                events.push(GoonCombatEvent::Sound(GoonCombatSound::Bam));
            } else {
                self.set_state(GoonState::Hurt);
            }
            return true;
        }
        false
    }

    /// Check if a flying batarang hits this goon.
    /// In Flash AVM1: checkBatarang(char) -> batarang.hitTest(char) bounding-box overlap.
    pub fn apply_batarang_hit(
        &mut self,
        bat_x: f32,
        bat_y: f32,
        events: &mut Vec<GoonCombatEvent>,
    ) -> bool {
        self.apply_batarang_segment_hit(bat_x, bat_x, bat_y, events)
    }

    /// Check if Batman attacks this goon.
    /// In Flash AVM1:
    /// - checkPlayer(char, dir, -120): close-quarters knockdown sweep -> 20 dmg, Fall, Punch2
    /// - checkPlayer(char, dir, -20): standard attack reach:
    ///   - lowkick -> 15 dmg, Fall, Kick
    ///   - highpunch -> 15 dmg, Fall, Punch2
    ///   - highkick -> 15 dmg, Fall, Kick
    ///   - punch (default) -> 10 dmg, Hurt, Punch, comboMeter / hitCount++
    pub fn apply_player_attack(
        &mut self,
        player: &PlayerCombatContext,
        events: &mut Vec<GoonCombatEvent>,
    ) -> bool {
        if !self.active || self.health <= 0 || !player.is_attacking {
            return false;
        }
        if self.state == GoonState::Hurt || self.state == GoonState::Fall || self.state == GoonState::Die {
            return false;
        }

        let dx = (self.x - player.x_game).abs();
        if !self.same_combat_plane(player.y_game) {
            return false;
        }

        let signed_dx = self.x - player.x_game;
        let facing_ok = player.state_name == "capespin"
            || (player.dir >= 0 && signed_dx >= -15.0)
            || (player.dir < 0 && signed_dx <= 15.0);
        if !facing_ok {
            return false;
        }

        // Orient goon toward Batman on hit so knockback (-6*dir / -10*dir) pushes away.
        self.dir = if self.x >= player.x_game { -1 } else { 1 };

        // Close-quarters knockdown (offset -120 in AVM1, dx <= 45.0)
        if dx <= 45.0 {
            self.health -= 20;
            events.push(GoonCombatEvent::Sound(GoonCombatSound::Punch2));
            self.invincible = true;
            self.fall_count = 0;
            if self.health <= 0 {
                self.health = 0;
                self.set_state(GoonState::Die);
                self.hit_count = 0;
                events.push(GoonCombatEvent::Score(100));
                events.push(GoonCombatEvent::Sound(GoonCombatSound::Bam));
            } else {
                self.set_state(GoonState::Fall);
            }
            return true;
        }

        // Standard attack reach (offset -20 in AVM1; expanded past AI stop spacing so kicks/punches connect cleanly)
        let melee_reach = match player.state_name {
            "kick" | "highkick" | "lowkick" | "jumpkick" | "capespin" => 96.0,
            _ => 88.0,
        };
        if dx <= melee_reach {
            let (dmg, sound, new_state) = match player.state_name {
                "lowkick" => (15, GoonCombatSound::Kick, GoonState::Fall),
                "highpunch" => (15, GoonCombatSound::Punch2, GoonState::Fall),
                "highkick" => (15, GoonCombatSound::Kick, GoonState::Fall),
                "capespin" => (15, GoonCombatSound::Punch2, GoonState::Fall),
                _ => (10, GoonCombatSound::Punch, GoonState::Hurt),
            };
            self.health -= dmg;
            events.push(GoonCombatEvent::Sound(sound));
            if new_state == GoonState::Hurt {
                self.hit_count += 1;
            } else {
                self.fall_count = 0;
            }
            if self.health <= 0 {
                self.health = 0;
                self.set_state(GoonState::Die);
                self.hit_count = 0;
                events.push(GoonCombatEvent::Score(100));
                events.push(GoonCombatEvent::Sound(GoonCombatSound::Bam));
            } else {
                self.set_state(new_state);
            }
            return true;
        }

        false
    }

    /// Full combat and noncombat tick based on original Flash AVM1 goonAI.
    pub fn tick_combat(
        &mut self,
        player: &PlayerCombatContext,
        collision: &CollisionMask,
        rng: &mut GoonRng,
        events: &mut Vec<GoonCombatEvent>,
    ) {
        if !self.active {
            return;
        }

        // Die state: flash counter and despawn removal
        if self.state == GoonState::Die {
            let clip = self.family.child_clip(GoonState::Die);
            // Lock to last frame, no parent wrapping or upright popping!
            self.frame = (self.frame + 1).min(clip.frame_count().saturating_sub(1));
            self.flash += 1;
            if self.flash > 50 {
                self.visible = (self.flash % 4) >= 2;
            }
            if self.flash > 100 {
                self.visible = false;
                self.active = false;
            }
            return;
        }

        // Hurt state: knockback slide (-6 * dir) and child animation
        if self.state == GoonState::Hurt {
            self.blocked_ticks = 0;
            let kx = -6.0 * (self.dir as f32);
            if !check_goon_wall_for_stage(self.stage_id, collision, self.x, self.y, kx) {
                self.x += kx;
            }
            let clip = self.family.child_clip(GoonState::Hurt);
            if self.frame + 1 >= clip.frame_count() {
                self.set_state(GoonState::Stand);
            } else {
                self.frame += 1;
            }
            return;
        }

        // Fall state: knockback slide (-10 * dir) for up to 6 ticks, child animation
        if self.state == GoonState::Fall {
            self.blocked_ticks = 0;
            if self.fall_count < 6 {
                let kx = -10.0 * (self.dir as f32);
                if !check_goon_wall_for_stage(self.stage_id, collision, self.x, self.y, kx) {
                    self.x += kx;
                }
                self.fall_count += 1;
            }
            let clip = self.family.child_clip(GoonState::Fall);
            if self.frame + 1 >= clip.frame_count() {
                self.set_state(GoonState::Stand);
            } else {
                self.frame += 1;
            }
            return;
        }

        // Attack state: lunges slightly on wind-up so goons close into strike distance and hit at frame 4
        if self.state == GoonState::Attack {
            self.blocked_ticks = 0;
            if self.frame <= 1 {
                self.dir = if self.x > player.x_game { -1 } else { 1 };
            }
            if self.frame <= 2 {
                let range = (self.x - player.x_game).abs();
                if range > 48.0 {
                    let step = (4.0_f32).min(range - 48.0) * (self.dir as f32);
                    if !check_goon_wall_for_stage(self.stage_id, collision, self.x, self.y, step)
                        && check_goon_edge_for_stage(self.stage_id, collision, self.x, self.y, 50.0 * (self.dir as f32))
                    {
                        self.x += step;
                    }
                }
            }
            let clip = self.family.child_clip(GoonState::Attack);
            if self.frame == 4 {
                let range = (self.x - player.x_game).abs();
                let height_ok = player.y_game >= self.y - 140.0 && player.y_game <= self.y + 40.0;
                if range <= 82.0 && height_ok && !player.is_invincible && player.state_name != "hurt" {
                    events.push(GoonCombatEvent::PlayerHurt { damage: self.strength });
                    events.push(GoonCombatEvent::Sound(GoonCombatSound::Metal(1)));
                }
            }
            if self.frame + 1 >= clip.frame_count() {
                self.set_state(GoonState::Stand);
            } else {
                self.frame += 1;
            }
            return;
        }

        // Back-turned counterattack stays separate from the proximity and
        // Stand gates, which are shared with tick_noncombat below.
        if !matches!(self.state, GoonState::Idle | GoonState::Intro) && self.same_combat_plane(player.y_game) {
            let range = (self.x - player.x_game).abs();
            // Trigger 1: back-turned goon turns and counter-attacks if Batman swings behind it
            if range < 180.0
                && player.is_attacking
                && ((self.dir == 1 && player.dir == 1 && self.x > player.x_game)
                    || (self.dir == -1 && player.dir == -1 && self.x < player.x_game))
            {
                self.dir = -self.dir;
                self.attack_count = 0.0;
                self.set_state(GoonState::Attack);
                return;
            }
        }

        // Other states follow noncombat motion and checks
        self.tick_noncombat(player.x_game, player.y_game, collision, rng);
    }

    /// Returns true if one step in `dir` is free of walls and has ground ahead.
    #[inline]
    fn can_advance_dir(&self, collision: &CollisionMask, dir: i8) -> bool {
        let dx = self.speed * (dir as f32);
        let wall = check_goon_wall_for_stage(self.stage_id, collision, self.x, self.y, dx);
        let edge = check_goon_edge_for_stage(self.stage_id, collision, self.x, self.y, 50.0 * (dir as f32));
        !wall && edge
    }

    /// Step goon noncombat state machine based on exact Flash AVM1 goonAI.
    pub fn tick_noncombat(
        &mut self,
        player_x: f32,
        player_y: f32,
        collision: &CollisionMask,
        rng: &mut GoonRng,
    ) {
        if !self.active || self.health <= 0 {
            return;
        }

        let range = (self.x - player_x).abs();
        let rangey = (self.y - player_y).abs();
        let same_plane = self.same_combat_plane(player_y);

        // 1. Direction / facing adjustment + close-range trigger
        if rangey < 420.0
            && (range > 180.0
                || matches!(self.state, GoonState::Idle | GoonState::Stand | GoonState::Retreat)
                || (self.state == GoonState::Walk && range > 55.0))
        {
            if self.x > player_x {
                self.dir = -1;
            } else if self.x < player_x {
                self.dir = 1;
            }
        }
        // Original goonAI 116005..116174: range < 80 and attackCount > 10.
        // Retain the native same-floor qualification and facing policy;
        // this is not a rewrite of the Flash movement or callback schedule.
        if range < 80.0 && same_plane && self.attack_count > 10.0
            && matches!(self.state, GoonState::Stand | GoonState::Walk | GoonState::Retreat)
        {
            self.dir = if self.x >= player_x { -1 } else { 1 };
            self.attack_count = 0.0;
            self.set_state(GoonState::Attack);
            return;
        }
        if range < 50.0 && rangey < 420.0 {
            let desired_dir = if self.x >= player_x { -1 } else { 1 };
            // Original goonAI 116179..116305 selects Retreat before
            // dispatching the movement state (after the attack gate).
            // Apply the missing Walk transition on the native combat plane.
            // Keep the current facing: source Retreat subtracts speed * dir.
            if self.state == GoonState::Walk && rangey < 400.0 && same_plane {
                self.set_state(GoonState::Retreat);
            } else if self.state == GoonState::Stand
                && self.attack_count < 3.0
                && same_plane
                && self.can_advance_dir(collision, -desired_dir)
            {
                self.dir = desired_dir;
                self.set_state(GoonState::Retreat);
            }
        }

        // 2. State-specific behavior
        match self.state {
            GoonState::Idle => {
                // Wake past the 475px viewport edge (plus ~900px on flat Level 1B street) without cross-floor aggro.
                let wake_range = if self.stage_id == StageId::Level1B && rangey < 200.0 {
                    900.0
                } else {
                    650.0
                };
                if range < wake_range && rangey < 420.0 {
                    self.dir = if self.x >= player_x { -1 } else { 1 };
                    self.attack_count = self.attack_count.max(5.0);
                    self.blocked_ticks = 0;
                    self.set_state(GoonState::Stand);
                }
            }
            GoonState::Intro => {
                let clip = self.family.child_clip(GoonState::Intro);
                if self.frame + 1 >= clip.frame_count() {
                    self.set_state(GoonState::Stand);
                } else {
                    self.frame += 1;
                }
            }
            GoonState::Stand => {
                if self.blocked_ticks > 0 {
                    self.blocked_ticks -= 1;
                }
                self.attack_count += 1.0;
                let clip = self.family.child_clip(GoonState::Stand);
                self.frame = (self.frame + 1) % clip.frame_count().max(1);

                let desired_dir = if self.x >= player_x { -1 } else { 1 };
                // Original Stand branch 116448..116610 increments the
                // counter and stores rand = random() - random() BEFORE
                // checking range or count. Even ineligible Stand callbacks
                // consume both draws. Other movement branches still use
                // native policy; this is not complete Flash RNG parity.
                let stand_roll = rng.next_f32() - rng.next_f32();
                if range < 100.0 && same_plane && self.attack_count > 5.0
                    && stand_roll > 0.7
                {
                    self.dir = desired_dir;
                    self.attack_count = 0.0;
                    self.set_state(GoonState::Attack);
                } else if rangey < 420.0 && self.blocked_ticks == 0 {
                    let want_walk = if same_plane {
                        (range > 74.0 && self.attack_count >= 6.0) || range > 120.0
                    } else {
                        // Batman is overhead/above on a nearby platform: close horizontally up to ~40px unless blocked.
                        range > 40.0 && (self.attack_count >= 6.0 || range > 120.0)
                    };
                    if want_walk {
                        if self.can_advance_dir(collision, desired_dir) {
                            // Qualify the remaining original Stand branch only
                            // where native pursuit was already mandatory (>120),
                            // on the combat plane and with a clear forward step.
                            // Keep the tested close-contact and overhead policies.
                            if same_plane && range > 120.0 {
                                if range < 150.0 && self.attack_count < 8.0 {
                                    // AVM1 116615..116851: fresh pair, optional
                                    // negative truncated counter, conditional reversal.
                                    let roll = f64::from(rng.next_f32()) - f64::from(rng.next_f32());
                                    if roll > 0.0 {
                                        let count = (-f64::from(rng.next_f32()) * 10.0).trunc() as f32;
                                        let retreat_facing = if roll > 0.5 { -desired_dir } else { desired_dir };
                                        if self.can_advance_dir(collision, -retreat_facing) {
                                            self.dir = retreat_facing;
                                            self.attack_count = count;
                                            self.set_state(GoonState::Retreat);
                                            return;
                                        }
                                        // Unsafe retreat: keep the already-qualified
                                        // native forward Walk and incremented counter.
                                    }
                                } else {
                                    // AVM1 116857..116944 consumes this threshold
                                    // draw even at range>300. Native early pursuit
                                    // remains mandatory here (25-tick approach gate),
                                    // including when the source would wait in Stand.
                                    let _threshold_draw = rng.next_f32();
                                }
                            }
                            self.dir = desired_dir;
                            self.set_state(GoonState::Walk);
                        } else {
                            self.blocked_ticks = 20;
                        }
                    }
                }
            }
            GoonState::Walk => {
                if rangey >= 420.0 || (!same_plane && range <= 40.0) {
                    if rangey < 420.0 {
                        self.dir = if self.x >= player_x { -1 } else { 1 };
                    }
                    self.set_state(GoonState::Stand);
                    return;
                }
                let dx = self.speed * (self.dir as f32);
                // AVM1 117063 jumps to 117099, the attackCount increment,
                // when the movement probe fails. Count the dispatched Walk
                // callback even if the native terrain guard prevents movement.
                self.attack_count += 1.0;
                if self.can_advance_dir(collision, self.dir) {
                    self.x += dx;
                    let clip = self.family.child_clip(GoonState::Walk);
                    self.frame = (self.frame + 1) % clip.frame_count().max(1);
                } else {
                    // Flash AVM1: stopped by wall or edge; turns around and pauses in Stand without 2-tick oscillation.
                    self.dir = -self.dir;
                    self.blocked_ticks = 20;
                    self.set_state(GoonState::Stand);
                }
            }
            GoonState::Retreat => {
                if rangey >= 420.0 {
                    self.set_state(GoonState::Stand);
                    return;
                }
                let dx = self.speed * (self.dir as f32);
                // AVM1 117251 skips only the position write, not the
                // increment at 117287. Preserve native blocked-state safety.
                self.attack_count += 1.0;
                if self.can_advance_dir(collision, -self.dir) {
                    self.x -= dx;
                    let clip = self.family.child_clip(GoonState::Retreat);
                    self.frame = (self.frame + 1) % clip.frame_count().max(1);

                    // Original goonAI 117301..117491: leave Retreat after
                    // count > 5 OR distance > 250 + random() * 100, then
                    // attack if random() - random() > 0.5; otherwise Walk.
                    // Keep the existing native ground/edge safety policy for
                    // Walk until its Flash probe equivalence is established.
                    match source_retreat_exit_choice(self.attack_count, range, rng) {
                        Some(GoonState::Attack) => {
                            self.attack_count = 0.0;
                            self.set_state(GoonState::Attack);
                        }
                        Some(GoonState::Walk) => {
                            let desired_dir = if self.x >= player_x { -1 } else { 1 };
                            self.dir = desired_dir;
                            if self.blocked_ticks == 0
                                && self.can_advance_dir(collision, desired_dir)
                            {
                                self.set_state(GoonState::Walk);
                            } else {
                                self.blocked_ticks = self.blocked_ticks.max(20);
                                self.set_state(GoonState::Stand);
                            }
                        }
                        _ => {}
                    }
                } else {
                    // Flash AVM1: stopped by wall or edge in retreat
                    self.set_state(GoonState::Stand);
                }
            }
            _ => {}
        }
    }
}

/// Checks wall ahead of goon using the given stage ground mask.
/// Flash AVM1 checkWall: hitTest at (goon.x + dx, goon.y - 25.0).
pub fn check_goon_wall_for_stage(stage_id: StageId, collision: &CollisionMask, x_game: f32, y_game: f32, dx: f32) -> bool {
    let stage = stage_id.descriptor();
    let test_pos = stage.to_level_pos(GamePos::new(x_game + dx, y_game - 25.0));
    collision.solid_level_pos(test_pos)
}

/// Checks ground ahead of goon using the given stage ground mask.
/// Probes down through +4..+48px so goons stay mobile on stepped Labs/Bank slabs while still stopping at drops.
pub fn check_goon_edge_for_stage(stage_id: StageId, collision: &CollisionMask, x_game: f32, y_game: f32, dx: f32) -> bool {
    let stage = stage_id.descriptor();
    [4.0_f32, 24.0, 48.0]
        .iter()
        .any(|&dy| collision.solid_level_pos(stage.to_level_pos(GamePos::new(x_game + dx, y_game + dy))))
}

/// Checks wall ahead of goon using Level 1B ground mask.
pub fn check_goon_wall(collision: &CollisionMask, x_game: f32, y_game: f32, dx: f32) -> bool {
    check_goon_wall_for_stage(StageId::Level1B, collision, x_game, y_game, dx)
}

/// Checks ground ahead of goon using Level 1B ground mask.
pub fn check_goon_edge(collision: &CollisionMask, x_game: f32, y_game: f32, dx: f32) -> bool {
    check_goon_edge_for_stage(StageId::Level1B, collision, x_game, y_game, dx)
}

#[derive(Clone, Debug, PartialEq)]
pub struct BankGoonSquad {
    pub goons: Vec<BankGoon>,
    pub rng: GoonRng,
    pub e_kills: usize,
    pub respawned: u32,
    pub enable_wave2_respawn: bool,
    pub pending_combo_hits: u32,
    pub pending_kill_resets: u32,
    pub player_dx_blocked: bool,
}

impl BankGoonSquad {
    pub fn new() -> Self {
        let goons = BANK_GOON_SPAWNS
            .iter()
            .copied()
            .enumerate()
            .map(|(idx, spawn)| BankGoon::from_spawn_with_index(spawn, idx))
            .collect();
        Self {
            goons,
            rng: GoonRng::new(0x1337_BCB1_0000),
            e_kills: 0,
            respawned: 0,
            enable_wave2_respawn: true,
            pending_combo_hits: 0,
            pending_kill_resets: 0,
            player_dx_blocked: false,
        }
    }

    /// Initializes the 9 `Level 2A` Labs goons (`#1365`, 70 HP, strength 10, speed 6, dir 1, no wave-2 respawn).
    pub fn new_labs2a() -> Self {
        let goons = crate::stage::labs2a::GOONS
            .iter()
            .copied()
            .enumerate()
            .map(|(idx, spawn)| BankGoon::from_labs2a(spawn, idx))
            .collect();
        Self {
            goons,
            rng: GoonRng::new(0x2A00_1365),
            e_kills: 0,
            respawned: 0,
            enable_wave2_respawn: false,
            pending_combo_hits: 0,
            pending_kill_resets: 0,
            player_dx_blocked: false,
        }
    }

    #[inline]
    pub fn take_combat_modifiers(&mut self) -> (u32, u32, bool) {
        let out = (
            self.pending_combo_hits,
            self.pending_kill_resets,
            self.player_dx_blocked,
        );
        self.pending_combo_hits = 0;
        self.pending_kill_resets = 0;
        self.player_dx_blocked = false;
        out
    }

    #[inline]
    pub fn alive_count(&self) -> usize {
        self.goons.iter().filter(|g| g.active && g.health > 0).count()
    }

    #[inline]
    pub fn active_count(&self) -> usize {
        self.goons.iter().filter(|g| g.active).count()
    }

    #[inline]
    pub fn is_wave2_active(&self) -> bool {
        self.respawned > 0
    }

    #[inline]
    pub fn is_stage_clear(&self) -> bool {
        self.respawned > 0 && self.e_kills >= 8
    }

    pub fn tick_noncombat(
        &mut self,
        player_x: f32,
        player_y: f32,
        collision: &CollisionMask,
    ) {
        for goon in &mut self.goons {
            goon.tick_noncombat(player_x, player_y, collision, &mut self.rng);
        }
    }

    /// Full squad combat tick with swept batarang segments `(prev_x, cur_x, y)`,
    /// returning indices of consumed batarangs so each shot stops on first hit.
    pub fn tick_combat_swept(
        &mut self,
        player: &PlayerCombatContext,
        batarang_segments: &[(f32, f32, f32)],
        collision: &CollisionMask,
        events: &mut Vec<GoonCombatEvent>,
    ) -> Vec<usize> {
        let mut hit_shots = Vec::new();
        // 1. Check batarangs against alive goons (each shot hits at most one goon)
        for (shot_idx, &(bat_prev_x, bat_x, bat_y)) in batarang_segments.iter().enumerate() {
            for goon in &mut self.goons {
                if goon.apply_batarang_segment_hit(bat_prev_x, bat_x, bat_y, events) {
                    if goon.health <= 0 {
                        self.pending_kill_resets += 1;
                    }
                    hit_shots.push(shot_idx);
                    break;
                }
            }
        }

        // 2. Check player melee attacks against alive goons
        if player.is_attacking {
            for goon in &mut self.goons {
                if goon.apply_player_attack(player, events) {
                    if goon.health <= 0 {
                        self.pending_kill_resets += 1;
                    } else {
                        self.pending_combo_hits += 1;
                    }
                    if player.state_name != "capespin" {
                        break;
                    }
                }
            }
        }

        // 3. Tick all goons and detect despawn removal
        for goon in &mut self.goons {
            let was_active = goon.active;
            #[cfg(test)]
            let (before_state, before_health, blocked_before) =
                (goon.state, goon.health, self.player_dx_blocked);
            goon.tick_combat(player, collision, &mut self.rng, events);
            if was_active && !goon.active {
                self.e_kills += 1;
            }
            // Original goonAI still performs its player contact probes for
            // living Hurt/Fall goons (RE-20261126-055). Keep the existing
            // geometric approximation for now; only correct state eligibility.
            let blocks_player = goon.active
                && goon.health > 0
                && goon.state != GoonState::Die
                && goon.same_combat_plane(player.y_game)
                && (goon.x - player.x_game).abs() <= 35.0
                && ((player.dir > 0 && goon.x >= player.x_game)
                    || (player.dir < 0 && goon.x <= player.x_game));
            if blocks_player {
                self.player_dx_blocked = true;
            }
            #[cfg(test)]
            if was_active || goon.active {
                crate::game::pt01_contact_tests::record_enemy(
                    goon, was_active, before_state, before_health,
                    blocked_before, blocks_player, self.player_dx_blocked,
                );
            }
        }

        // 4. Check wave 2 activation (Flash AVM1 respawn2 — Level 1B only)
        if self.enable_wave2_respawn && self.respawned == 0 && self.e_kills >= 10 {
            const WAVE2_MIN_X: f32 = -6420.0;
            const WAVE2_MAX_X: f32 = 750.0;
            const WAVE2_MIN_PLAYER_DIST: f32 = 300.0;

            self.e_kills = 0;
            self.respawned = 1;

            // Flash AVM1 respawn2 loops i = 0..7 (8 enemies)
            for i in 0..8 {
                let rand_offset = 500.0 + (self.rng.next_f32() * 600.0);
                let goon = &mut self.goons[i];
                goon.active = true;
                goon.visible = true;
                goon.health = 50;
                goon.max_health = 50;
                goon.strength = 5;
                goon.speed = 9.0;
                goon.attack_count = 0.0;
                goon.fall_count = 0;
                goon.flash = 0;
                goon.invincible = false;
                goon.hit_count = 0;
                goon.is_wave2 = true;
                goon.blocked_ticks = 0;

                // Alternate spawns to right and left of player, clamped inside navigable street bounds [-6420.0, 750.0].
                let prefer_right = i % 2 == 0;
                let primary_x = if prefer_right {
                    player.x_game + rand_offset
                } else {
                    player.x_game - rand_offset
                }
                .clamp(WAVE2_MIN_X, WAVE2_MAX_X);
                let opposite_x = if prefer_right {
                    player.x_game - rand_offset
                } else {
                    player.x_game + rand_offset
                }
                .clamp(WAVE2_MIN_X, WAVE2_MAX_X);

                let (stage_id, goon_y, goon_speed) = (goon.stage_id, goon.y, goon.speed);
                let is_navigable = |cand_x: f32, require_dist: bool| -> bool {
                    if require_dist && (cand_x - player.x_game).abs() < WAVE2_MIN_PLAYER_DIST {
                        return false;
                    }
                    let dir_to_player: i8 = if cand_x >= player.x_game { -1 } else { 1 };
                    !check_goon_wall_for_stage(stage_id, collision, cand_x, goon_y, 0.0)
                        && !check_goon_wall_for_stage(
                            stage_id,
                            collision,
                            cand_x,
                            goon_y,
                            goon_speed * (dir_to_player as f32),
                        )
                        && check_goon_edge_for_stage(stage_id, collision, cand_x, goon_y, 0.0)
                        && check_goon_edge_for_stage(
                            stage_id,
                            collision,
                            cand_x,
                            goon_y,
                            50.0 * (dir_to_player as f32),
                        )
                };

                let candidates = [
                    primary_x,
                    opposite_x,
                    (player.x_game - 500.0).clamp(WAVE2_MIN_X, WAVE2_MAX_X),
                    (player.x_game + 500.0).clamp(WAVE2_MIN_X, WAVE2_MAX_X),
                    WAVE2_MIN_X,
                    WAVE2_MAX_X,
                ];
                let chosen_x = candidates
                    .iter()
                    .copied()
                    .find(|&x| is_navigable(x, true))
                    .or_else(|| candidates.iter().copied().find(|&x| is_navigable(x, false)))
                    .unwrap_or(primary_x);

                goon.x = chosen_x;
                goon.dir = if goon.x >= player.x_game { -1 } else { 1 };
                goon.set_state(GoonState::Walk);
            }
            events.push(GoonCombatEvent::Wave2Spawned { count: 8 });
        }

        // 5. Check stage exit trigger (Flash AVM1 respawn2 end)
        if self.enable_wave2_respawn && self.respawned > 0 && self.e_kills >= 8 {
            events.push(GoonCombatEvent::StageComplete);
        }

        hit_shots
    }

    /// Full squad combat tick with batarangs, player melee attacks,
    /// goon attacks, and second wave activation (`respawn2`).
    pub fn tick_combat(
        &mut self,
        player: &PlayerCombatContext,
        batarangs: &[(f32, f32)],
        collision: &CollisionMask,
        events: &mut Vec<GoonCombatEvent>,
    ) {
        let segments: Vec<(f32, f32, f32)> = batarangs.iter().map(|&(x, y)| (x, x, y)).collect();
        let _ = self.tick_combat_swept(player, &segments, collision, events);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        check_goon_edge, check_goon_wall, source_retreat_exit_choice, BankGoon, BankGoonSquad, GoonCombatEvent,
        GoonCombatSound, GoonFamily, GoonRng, GoonState, PlayerCombatContext,
        BANK_GOON_SPAWNS, GOON_A_CLIPS, GOON_B_CLIPS, GOON_LABELS, GOON_TIMELINES,
    };
    use crate::collision::CollisionMask;
    use crate::stage::StageId;

    #[test]
    fn both_original_goon_families_cover_exactly_89_source_frames() {
        assert_eq!(GOON_TIMELINES.map(|x| x.source_symbol_id), [880, 964]);
        assert_eq!(GOON_TIMELINES.map(|x| x.parent_frame_count), [89, 89]);
        assert_eq!(GOON_LABELS.map(|x|x.name),
            ["stand","walk","retreat","attack","hurt","fall","die","idle","intro"]);
        for clip in GOON_TIMELINES {
            for frame in 0..89 {
                let label=clip.source_label(frame).expect("every original source frame has label");
                assert!(label.first_frame_zero_based<=frame && frame<label.end_frame_exclusive);
            }
            assert_eq!(clip.source_label(89),None);
            assert_eq!(clip.source_label(u16::MAX),None);
            for pair in GOON_LABELS.windows(2) {
                assert_eq!(pair[0].end_frame_exclusive,pair[1].first_frame_zero_based);
            }
            assert_eq!(GOON_LABELS[0].first_frame_zero_based,0);
            assert_eq!(GOON_LABELS[8].end_frame_exclusive,89);
        }
    }

    #[test]
    fn ten_named_original_goons_preserve_both_family_ids_and_game_depths() {
        assert_eq!(BANK_GOON_SPAWNS.map(|g|g.name),
            ["goon1","goon2","goon4","goon3","goon6","goon5",
             "goon7","goon9","goon8","goon10"]);
        assert_eq!(BANK_GOON_SPAWNS.map(|g|u16::from(g.game_depth)),
            [1105,1107,1109,1111,1113,1115,1117,1119,1121,1123]);
        let mut seen=std::collections::BTreeSet::new();
        let mut families=[0,0];
        for g in BANK_GOON_SPAWNS {
            assert!(seen.insert(g.name));
            assert_eq!(g.y_game,398.1_f32);
            assert!(g.game_depth>1097 && g.game_depth<1127);
            match g.symbol_id {
                880=>families[0]+=1,
                964=>families[1]+=1,
                other=>panic!("unexpected original goon symbol {other}"),
            }
        }
        assert_eq!(families,[4,6]);
        assert_eq!((BANK_GOON_SPAWNS[0].x_game,BANK_GOON_SPAWNS[9].x_game),
                   (-1086.15_f32,-6110.45_f32));
    }


    #[test]
    fn original_nested_goon_child_clips_are_complete_and_never_parent_wrapped() {
        let a = [(799,1),(824,10),(834,10),(847,10),(854,6),(873,8),(879,8),(799,1),(799,1)];
        let b = [(883,1),(915,11),(923,11),(939,10),(944,6),(959,8),(963,8),(883,1),(939,10)];
        for (outer, clips, expected, total) in [
            (GOON_TIMELINES[0], &GOON_A_CLIPS, &a, 55),
            (GOON_TIMELINES[1], &GOON_B_CLIPS, &b, 66),
        ] {
            let mut cursor = 0;
            for (i, clip) in clips.iter().enumerate() {
                assert_eq!(clip.name, GOON_LABELS[i].name);
                assert_eq!(clip.first_frame_inclusive, cursor);
                assert_eq!((clip.source_child_symbol_id, clip.frame_count()), expected[i]);
                assert_eq!(outer.source_child_clip(clip.name), Some(*clip));
                cursor = clip.end_frame_exclusive;
            }
            assert_eq!(cursor, total);
            assert_eq!(outer.source_child_clip("unknown"), None);
        }
        // B's 11th walk/retreat frame must not be lost at parent-label end.
        assert_eq!(GOON_B_CLIPS[1].frame_count(), 11);
        assert_eq!(GOON_B_CLIPS[2].frame_count(), 11);
        // Hurt, fall, die stop at their child end; no modulo parent-wrap.
        for clips in [&GOON_A_CLIPS, &GOON_B_CLIPS] {
            assert_eq!([clips[4].frame_count(), clips[5].frame_count(), clips[6].frame_count()], [6,8,8]);
        }
    }

    #[test]
    fn source_spawn_space_is_level_relative_but_game_remains_level1a() {
        let d=StageId::Level1B.descriptor();
        assert_eq!((d.root_frame_zero_based,d.game_symbol,d.level_symbol,d.ground_symbol),
                   (20,1075,783,782));
        let p=BANK_GOON_SPAWNS[0];
        let p_level = p.level_pos();
        assert_eq!(p.level_local(), (p_level.x, p_level.y));
        let (x,y)=p.level_local();
        assert!((x+2120.80).abs()<0.002);
        assert!((y-158.85).abs()<0.002);
        let game=crate::game::Game::new();
        assert_eq!(game.active_stage(),StageId::Level1A);
    }

    #[test]
    fn goon_initialization_from_spawns_matches_spec() {
        let squad = BankGoonSquad::new();
        assert_eq!(squad.goons.len(), 10);
        let mut count_a = 0;
        let mut count_b = 0;
        for (i, goon) in squad.goons.iter().enumerate() {
            assert_eq!(goon.health, 32);
            assert_eq!(goon.max_health, 32);
            assert_eq!(goon.strength, 5);
            assert_eq!(goon.speed, 9.0);
            assert_eq!(goon.state, GoonState::Idle);
            assert_eq!(goon.frame, 0);
            assert_eq!(goon.dir, -1);
            assert!(goon.active);
            assert!(goon.visible);
            assert_eq!(goon.name, BANK_GOON_SPAWNS[i].name);
            assert_eq!(goon.x, BANK_GOON_SPAWNS[i].x_game);
            assert_eq!(goon.y, BANK_GOON_SPAWNS[i].y_game);
            match goon.family {
                GoonFamily::A => count_a += 1,
                GoonFamily::B => count_b += 1,
                GoonFamily::LabsC => panic!("unexpected LabsC goon in Level 1B spawns"),
            }
        }
        assert_eq!((count_a, count_b), (4, 6));
    }

    #[test]
    fn goon_proximity_activation_and_facing() {
        let ground = CollisionMask::level1b();
        let mut goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]); // x = -1086.15, y = 398.1
        let mut rng = GoonRng::new(42);

        // Far away: range = 1000, rangey = 0 -> stays Idle
        goon.tick_noncombat(goon.x + 1000.0, goon.y, &ground, &mut rng);
        assert_eq!(goon.state, GoonState::Idle);

        // Past 475px viewport edge on Level 1B street: range = 550 -> activates to Stand
        goon.tick_noncombat(goon.x + 550.0, goon.y, &ground, &mut rng);
        assert_eq!(goon.state, GoonState::Stand);

        // Facing: player is to the right (x > goon.x), range > 180 -> dir should be 1
        assert_eq!(goon.dir, 1);

        // Facing: player moves to the left (x < goon.x), range > 180 -> dir should be -1
        goon.tick_noncombat(goon.x - 300.0, goon.y, &ground, &mut rng);
        assert_eq!(goon.dir, -1);
    }

    #[test]
    fn goon_walk_and_retreat_motion_and_child_clips() {
        let ground = CollisionMask::level1b();
        let mut goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        let mut rng = GoonRng::new(100);

        // Force to Walk rightwards
        goon.state = GoonState::Walk;
        goon.dir = 1;
        let start_x = goon.x;

        // One tick on clear ground
        goon.tick_noncombat(goon.x + 250.0, goon.y, &ground, &mut rng);
        assert_eq!(goon.x, start_x + 9.0);
        assert_eq!(goon.frame, 1);

        // Force to Retreat rightwards (moves in opposite direction: x -= speed * dir)
        goon.state = GoonState::Retreat;
        let retreat_start_x = goon.x;
        goon.tick_noncombat(goon.x + 250.0, goon.y, &ground, &mut rng);
        assert_eq!(goon.x, retreat_start_x - 9.0);
    }

    #[test]
    fn goon_ledge_edge_and_wall_turn_with_collision_mask() {
        let ground = CollisionMask::level1b();
        let mut goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        let mut rng = GoonRng::new(200);

        // At goon spawn y=398.1 (level y=158.85), ground is solid below
        assert!(check_goon_edge(&ground, goon.x, goon.y, 0.0));
        // Wall check ahead on flat street is clear
        assert!(!check_goon_wall(&ground, goon.x, goon.y, 0.0));

        // Far off in the void past street boundary (x = 2500.0), edge check returns false
        assert!(!check_goon_edge(&ground, 2500.0, goon.y, 0.0));

        // When a goon in Walk state reaches near the right edge (x = 1930.0), ground ahead (1980.0) is missing
        goon.x = 1930.0;
        goon.state = GoonState::Walk;
        goon.dir = 1;
        goon.tick_noncombat(goon.x + 200.0, goon.y, &ground, &mut rng);
        // Did not advance forward, turned around to -1 and returned to Stand
        assert_eq!(goon.dir, -1);
        assert_eq!(goon.state, GoonState::Stand);
    }

    #[test]
    fn goon_deterministic_rng_reproducibility() {
        let ground = CollisionMask::level1b();
        let mut squad1 = BankGoonSquad::new();
        let mut squad2 = BankGoonSquad::new();

        for _ in 0..50 {
            squad1.tick_noncombat(-1000.0, 398.1, &ground);
            squad2.tick_noncombat(-1000.0, 398.1, &ground);
        }

        for (g1, g2) in squad1.goons.iter().zip(squad2.goons.iter()) {
            assert_eq!(g1.x, g2.x);
            assert_eq!(g1.y, g2.y);
            assert_eq!(g1.dir, g2.dir);
            assert_eq!(g1.state, g2.state);
            assert_eq!(g1.frame, g2.frame);
            assert_eq!(g1.attack_count, g2.attack_count);
        }
    }

    #[test]
    fn goon_takes_batarang_damage_and_falls_back_in_hurt() {
        let ground = CollisionMask::level1b();
        let mut goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        let mut rng = GoonRng::new(300);
        let mut events = Vec::new();

        let initial_health = goon.health; // 32
        // Batarang flying straight at goon body
        let hit = goon.apply_batarang_hit(goon.x, goon.y - 30.0, &mut events);
        assert!(hit);
        assert_eq!(goon.health, initial_health - 5);
        assert_eq!(goon.state, GoonState::Hurt);
        assert_eq!(events, vec![GoonCombatEvent::Sound(GoonCombatSound::Kick)]);

        // During Hurt, goon slides back (-6 * dir; dir is -1 so moves right by 6)
        let pre_x = goon.x;
        let dummy_player = PlayerCombatContext {
            x_game: -500.0,
            y_game: 398.1,
            dir: 1,
            is_attacking: false,
            is_invincible: false,
            state_name: "stand",
        };
        goon.tick_combat(&dummy_player, &ground, &mut rng, &mut events);
        assert_eq!(goon.x, pre_x + 6.0);
    }

    #[test]
    fn goon_takes_punches_and_kicks_with_exact_damage() {
        let ground = CollisionMask::level1b();
        let mut rng = GoonRng::new(400);

        // 1. Standard Punch: 10 damage, Hurt state, Sound::Punch
        let mut goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        let mut events = Vec::new();
        let p_punch = PlayerCombatContext {
            x_game: goon.x + 60.0,
            y_game: goon.y,
            dir: -1,
            is_attacking: true,
            is_invincible: false,
            state_name: "punch",
        };
        assert!(goon.apply_player_attack(&p_punch, &mut events));
        assert_eq!(goon.health, 22); // 32 - 10
        assert_eq!(goon.state, GoonState::Hurt);
        assert_eq!(events, vec![GoonCombatEvent::Sound(GoonCombatSound::Punch)]);

        // 2. Low Kick: 15 damage, Fall state, Sound::Kick
        let mut goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        events.clear();
        let p_lowkick = PlayerCombatContext {
            x_game: goon.x + 60.0,
            y_game: goon.y,
            dir: -1,
            is_attacking: true,
            is_invincible: false,
            state_name: "lowkick",
        };
        assert!(goon.apply_player_attack(&p_lowkick, &mut events));
        assert_eq!(goon.health, 17); // 32 - 15
        assert_eq!(goon.state, GoonState::Fall);
        assert_eq!(events, vec![GoonCombatEvent::Sound(GoonCombatSound::Kick)]);

        // 3. High Punch: 15 damage, Fall state, Sound::Punch2
        let mut goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        events.clear();
        let p_highpunch = PlayerCombatContext {
            x_game: goon.x + 60.0,
            y_game: goon.y,
            dir: -1,
            is_attacking: true,
            is_invincible: false,
            state_name: "highpunch",
        };
        assert!(goon.apply_player_attack(&p_highpunch, &mut events));
        assert_eq!(goon.health, 17); // 32 - 15
        assert_eq!(goon.state, GoonState::Fall);
        assert_eq!(events, vec![GoonCombatEvent::Sound(GoonCombatSound::Punch2)]);

        // 4. Close-quarters Knockdown (dx <= 45.0): 20 damage, Fall state, Sound::Punch2
        let mut goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        events.clear();
        let p_close = PlayerCombatContext {
            x_game: goon.x + 30.0, // within 45px!
            y_game: goon.y,
            dir: -1,
            is_attacking: true,
            is_invincible: false,
            state_name: "punch",
        };
        assert!(goon.apply_player_attack(&p_close, &mut events));
        assert_eq!(goon.health, 12); // 32 - 20
        assert_eq!(goon.state, GoonState::Fall);
        assert_eq!(events, vec![GoonCombatEvent::Sound(GoonCombatSound::Punch2)]);
    }

    #[test]
    fn goon_death_score_flashing_and_removal() {
        let ground = CollisionMask::level1b();
        let mut rng = GoonRng::new(500);
        let mut goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        goon.health = 10;
        let mut events = Vec::new();

        let p_punch = PlayerCombatContext {
            x_game: goon.x + 60.0,
            y_game: goon.y,
            dir: -1,
            is_attacking: true,
            is_invincible: false,
            state_name: "punch",
        };

        // Taking fatal 10 damage triggers Die, Score(100), Sound(Bam)
        assert!(goon.apply_player_attack(&p_punch, &mut events));
        assert_eq!(goon.health, 0);
        assert_eq!(goon.state, GoonState::Die);
        assert_eq!(
            events,
            vec![
                GoonCombatEvent::Sound(GoonCombatSound::Punch),
                GoonCombatEvent::Score(100),
                GoonCombatEvent::Sound(GoonCombatSound::Bam)
            ]
        );

        let dummy_player = PlayerCombatContext {
            x_game: -500.0,
            y_game: 398.1,
            dir: 1,
            is_attacking: false,
            is_invincible: false,
            state_name: "stand",
        };

        // Tick through flash sequence 1..101
        for _ in 0..60 {
            goon.tick_combat(&dummy_player, &ground, &mut rng, &mut events);
        }
        assert!(goon.active);
        assert_eq!(goon.flash, 60);

        // Advance to 101 ticks -> goon becomes inactive (despawned)
        for _ in 0..41 {
            goon.tick_combat(&dummy_player, &ground, &mut rng, &mut events);
        }
        assert!(!goon.active);
        assert!(!goon.visible);
    }

    #[test]
    fn source_goon_attack_initiation_gates() {
        for stage in [StageId::Level1B, StageId::Level2A] {
            let ground = CollisionMask::for_stage(stage);
            let make_goon = || {
                if stage == StageId::Level1B {
                    BankGoon::from_spawn(BANK_GOON_SPAWNS[0])
                } else {
                    BankGoon::from_labs2a(crate::stage::labs2a::GOONS[0], 0)
                }
            };
            for (range, count, expected) in [
                (65.0, 5.0, false), (49.0, 6.0, false),
                (79.0, 10.0, false), (79.0, 11.0, true),
                (80.0, 11.0, false),
            ] {
                // Walk has no Stand random gate; check both public paths.
                for combat in [false, true] {
                    let mut g = make_goon();
                    g.set_state(GoonState::Walk);
                    g.dir = 1;
                    g.attack_count = count;
                    let ctx = PlayerCombatContext {
                        x_game: g.x + range, y_game: g.y - 75.0, dir: -1,
                        is_attacking: false, is_invincible: false, state_name: "stand",
                    };
                    let mut rng = GoonRng::new(600);
                    let mut events = Vec::new();
                    if combat {
                        g.tick_combat(&ctx, &ground, &mut rng, &mut events);
                    } else {
                        g.tick_noncombat(ctx.x_game, ctx.y_game, &ground, &mut rng);
                    }
                    assert_eq!(g.state == GoonState::Attack, expected,
                        "{:?} range={} count={} combat={}", stage, range, count, combat);
                    if expected { assert_eq!(g.attack_count, 0.0); }
                    assert!(events.is_empty());
                }
            }
            let mut accepted = 0;
            let mut rejected = 0;
            // At 60px there is no native walk or retreat fallback at
            // count 5. The incremented count is 6, so only random can
            // start Attack on this tick. Match the actual native RNG.
            for seed in 1..=256 {
                let mut g = make_goon();
                g.set_state(GoonState::Stand);
                g.attack_count = 5.0;
                let mut rng = GoonRng::new(seed);
                let mut oracle = rng;
                let expected = oracle.next_f32() - oracle.next_f32() > 0.7;
                let (px, py) = (g.x + 60.0, g.y - 75.0);
                g.tick_noncombat(px, py, &ground, &mut rng);
                assert_eq!(g.state == GoonState::Attack, expected);
                assert_eq!(rng, oracle);
                if expected {
                    accepted += 1;
                    assert_eq!(g.attack_count, 0.0);
                } else {
                    rejected += 1;
                    assert_eq!(g.attack_count, 6.0);
                }
            }
            assert!(accepted > 0 && rejected > 0);
            // Stand's random gate is strictly >5 after increment, not >=5.
            let mut g = make_goon();
            g.set_state(GoonState::Stand);
            g.attack_count = 4.0;
            let mut rng = GoonRng::new(600);
            let mut oracle = rng;
            let _ = oracle.next_f32();
            let _ = oracle.next_f32();
            let (px, py) = (g.x + 60.0, g.y - 75.0);
            g.tick_noncombat(px, py, &ground, &mut rng);
            assert_eq!(g.state, GoonState::Stand);
            assert_eq!(g.attack_count, 5.0);
            assert_eq!(rng, oracle, "ineligible count still consumes both source draws");
        }
    }

    #[test]
    fn original_stand_roll_consumed_even_when_range_or_plane_disqualifies() {
        for stage in [StageId::Level1B, StageId::Level2A] {
            let ground = CollisionMask::for_stage(stage);
            for (range, y_offset, count) in [(100.0, -75.0, 5.0), (60.0, -500.0, 5.0), (60.0, -75.0, 4.0)] {
                for seed in 1..=64_u64 {
                    let mut g = if stage == StageId::Level1B {
                        BankGoon::from_spawn(BANK_GOON_SPAWNS[0])
                    } else {
                        BankGoon::from_labs2a(crate::stage::labs2a::GOONS[0], 0)
                    };
                    g.set_state(GoonState::Stand);
                    g.attack_count = count;
                    let mut rng = GoonRng::new(seed);
                    let mut oracle = rng;
                    let _ = oracle.next_f32();
                    let _ = oracle.next_f32();
                    let (px, py) = (g.x + range, g.y + y_offset);
                    g.tick_noncombat(px, py, &ground, &mut rng);
                    assert_ne!(g.state, GoonState::Attack,
                        "ineligible Stand must not attack: {stage:?} {range} {y_offset} {count}");
                    assert_eq!(rng, oracle, "Stand callback draws before eligibility checks");
                    assert_eq!(g.attack_count, count + 1.0);
                }
            }
        }
    }

    #[test]
    fn original_retreat_exit_threshold_and_random_draw_schedule() {
        // Source goonAI 117301..117491. Verify strict boundaries, short-circuit
        // RNG order and Attack/Walk selection for both enemy families/stages.
        for stage in [StageId::Level1B, StageId::Level2A] {
            for count in [0.0_f32, 5.0, 5.001, 6.0, 11.0] {
                for distance in [0.0_f32, 250.0, 251.0, 300.0, 349.0, 350.0] {
                    for seed in 1..=64_u64 {
                        let mut rng = GoonRng::new(seed);
                        let mut expected_rng = rng;
                        let qualifying = count > 5.0
                            || distance > 250.0 + expected_rng.next_f32() * 100.0;
                        let expected = if !qualifying {
                            None
                        } else if expected_rng.next_f32() - expected_rng.next_f32() > 0.5 {
                            Some(GoonState::Attack)
                        } else {
                            Some(GoonState::Walk)
                        };
                        let actual = source_retreat_exit_choice(count, distance, &mut rng);
                        assert_eq!(actual, expected, "stage={stage:?} count={count} distance={distance} seed={seed}");
                        assert_eq!(rng, expected_rng, "source short-circuit RNG schedule");
                    }
                }
            }
        }
        let mut rng = GoonRng::new(31);
        let before = rng;
        // Unqualified distance <= 250 leaves Retreat without a branch roll.
        // The original threshold expression still consumes its one RNG draw.
        assert_eq!(source_retreat_exit_choice(5.0, 250.0, &mut rng), None);
        assert_ne!(rng, before);
    }

    #[test]
    fn goon_attack_damages_player() {
        let ground = CollisionMask::level1b();
        let mut rng = GoonRng::new(600);
        let mut goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        goon.state = GoonState::Attack;
        goon.frame = 4; // strike frame!
        let mut events = Vec::new();

        let player = PlayerCombatContext {
            x_game: goon.x + 40.0, // within 70px reach
            y_game: goon.y,
            dir: -1,
            is_attacking: false,
            is_invincible: false,
            state_name: "stand",
        };

        goon.tick_combat(&player, &ground, &mut rng, &mut events);
        assert_eq!(goon.frame, 5);
        assert_eq!(
            events,
            vec![
                GoonCombatEvent::PlayerHurt { damage: 5 },
                GoonCombatEvent::Sound(GoonCombatSound::Metal(1))
            ]
        );
    }

    #[test]
    fn respawn2_triggers_wave2_with_8_enemies_and_50_health() {
        let ground = CollisionMask::level1b();
        let mut squad = BankGoonSquad::new();
        let mut events = Vec::new();

        let player = PlayerCombatContext {
            x_game: -1000.0,
            y_game: 398.1,
            dir: 1,
            is_attacking: false,
            is_invincible: false,
            state_name: "stand",
        };

        // Simulate killing all 10 wave 1 goons
        for goon in &mut squad.goons {
            goon.health = 0;
            goon.active = false;
        }
        squad.e_kills = 10;
        assert_eq!(squad.respawned, 0);

        // Next squad combat tick detects 10 kills and spawns Wave 2!
        squad.tick_combat(&player, &[], &ground, &mut events);
        assert_eq!(squad.respawned, 1);
        assert_eq!(squad.e_kills, 0);
        assert!(squad.is_wave2_active());
        assert_eq!(events, vec![GoonCombatEvent::Wave2Spawned { count: 8 }]);

        // First 8 goons are reactivated with 50 health in Walk state
        for i in 0..8 {
            let g = &squad.goons[i];
            assert!(g.active);
            assert!(g.visible);
            assert_eq!(g.health, 50);
            assert_eq!(g.max_health, 50);
            assert_eq!(g.speed, 9.0);
            assert_eq!(g.state, GoonState::Walk);
            assert!(g.is_wave2);
        }
    }

    #[test]
    fn wave2_completion_triggers_stage_exit() {
        let ground = CollisionMask::level1b();
        let mut squad = BankGoonSquad::new();
        let mut events = Vec::new();

        let player = PlayerCombatContext {
            x_game: -1000.0,
            y_game: 398.1,
            dir: 1,
            is_attacking: false,
            is_invincible: false,
            state_name: "stand",
        };

        squad.respawned = 1; // Wave 2 is active
        squad.e_kills = 8;   // All 8 wave 2 enemies defeated

        squad.tick_combat(&player, &[], &ground, &mut events);
        assert!(squad.is_stage_clear());
        assert_eq!(events, vec![GoonCombatEvent::StageComplete]);
    }

    #[test]
    fn standing_player_waist_y_hits_bank_and_labs_goons_with_batarang_and_melee() {
        let mut events = Vec::new();
        // Level 1B standing Batman has player_y_game = floor(398.25) - 75.0 = 323.25
        let mut g1b = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        assert!(g1b.apply_batarang_hit(g1b.x, 323.25 - 20.0, &mut events));
        assert_eq!(g1b.health, 27);

        let mut g1b_melee = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        let standing_1b = PlayerCombatContext {
            x_game: g1b_melee.x - 60.0,
            y_game: 323.25,
            dir: 1,
            is_attacking: true,
            is_invincible: false,
            state_name: "punch",
        };
        assert!(g1b_melee.apply_player_attack(&standing_1b, &mut events));
        assert_eq!(g1b_melee.health, 22);

        // Level 2A goon2 has y = 2656.35 on floor 2648.25 -> player_y_game = 2573.25
        let g2a_spawn = crate::stage::labs2a::GOONS[0];
        let mut g2a = BankGoon::from_labs2a(g2a_spawn, 0);
        assert!(g2a.apply_batarang_hit(g2a.x, 2573.25 - 20.0, &mut events));
        assert_eq!(g2a.health, 65);

        let mut g2a_melee = BankGoon::from_labs2a(g2a_spawn, 0);
        let standing_2a = PlayerCombatContext {
            x_game: g2a_melee.x - 60.0,
            y_game: 2573.25,
            dir: 1,
            is_attacking: true,
            is_invincible: false,
            state_name: "punch",
        };
        assert!(g2a_melee.apply_player_attack(&standing_2a, &mut events));
        assert_eq!(g2a_melee.health, 60);

        // Goon far below (next Labs floor down) must NOT match
        let lower_floor = PlayerCombatContext {
            y_game: 3367.25,
            ..standing_2a
        };
        assert!(!g2a_melee.same_combat_plane(lower_floor.y_game));
    }

    #[test]
    fn goon_does_not_get_hit_from_behind_or_deadlock_in_stand_and_attacks_when_in_range() {
        let ground = CollisionMask::level1b();
        let mut rng = GoonRng::new(777);
        let mut events = Vec::new();

        // 1. Batman facing away (-1 while goon is at +60 right of Batman) must NOT hit goon.
        let mut goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        let wrong_way = PlayerCombatContext {
            x_game: goon.x - 60.0,
            y_game: goon.y,
            dir: -1,
            is_attacking: true,
            is_invincible: false,
            state_name: "punch",
        };
        assert!(!goon.apply_player_attack(&wrong_way, &mut events));
        assert_eq!(goon.health, 32);

        // 2. Goon in Stand with range <= 300 and high attack_count must transition to Walk (not deadlock!).
        let mut stuck_check = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        stuck_check.state = GoonState::Stand;
        stuck_check.attack_count = 60.0;
        stuck_check.tick_noncombat(stuck_check.x - 200.0, stuck_check.y, &ground, &mut rng);
        assert_eq!(stuck_check.state, GoonState::Walk);

        // 3. Goon in Walk within range < 80 and attack_count > 10 must Attack instead of retreating forever.
        let mut attacker = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        attacker.state = GoonState::Walk;
        attacker.attack_count = 15.0;
        let near_player = PlayerCombatContext {
            x_game: attacker.x - 65.0,
            y_game: attacker.y,
            dir: 1,
            is_attacking: false,
            is_invincible: false,
            state_name: "stand",
        };
        attacker.tick_combat(&near_player, &ground, &mut rng, &mut events);
        assert_eq!(attacker.state, GoonState::Attack);
    }

    #[test]
    fn labs2a_and_bank_goons_actively_approach_and_attack_without_stalling() {
        let ground_2a = CollisionMask::for_stage(StageId::Level2A);
        let mut squad_2a = BankGoonSquad::new_labs2a();
        let mut events = Vec::new();
        for goon in &mut squad_2a.goons {
            // Position player 190px left of each Labs goon on the same plane and step 20 ticks.
            let p_x = goon.x - 190.0;
            let p_y = goon.y - 83.0;
            let ctx = PlayerCombatContext {
                x_game: p_x,
                y_game: p_y,
                dir: 1,
                is_attacking: false,
                is_invincible: true,
                state_name: "stand",
            };
            let start_x = goon.x;
            let mut saw_walk_or_attack = false;
            for _ in 0..25 {
                goon.tick_combat(&ctx, &ground_2a, &mut squad_2a.rng, &mut events);
                if matches!(goon.state, GoonState::Walk | GoonState::Attack) {
                    saw_walk_or_attack = true;
                }
            }
            assert!(saw_walk_or_attack, "Labs goon {} stayed stalled in {:?}", goon.name, goon.state);
            assert!(goon.x < start_x, "Labs goon {} did not move toward Batman ({} -> {})", goon.name, start_x, goon.x);
            assert_eq!(goon.dir, -1, "Labs goon {} did not face Batman", goon.name);
        }
    }

    #[test]
    fn viewport_edge_wake_prompts_approach_on_level1b_and_level2a() {
        let ground_1b = CollisionMask::level1b();
        let mut rng = GoonRng::new(101);
        let mut events = Vec::new();

        // Level 1B goon visible past 475px viewport edge (550px) and down flat street (850px) wakes and walks toward Batman.
        for dist in [550.0_f32, 850.0] {
            let mut g1b = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
            let start_x = g1b.x;
            let ctx = PlayerCombatContext {
                x_game: start_x + dist,
                y_game: 323.25,
                dir: -1,
                is_attacking: false,
                is_invincible: true,
                state_name: "stand",
            };
            for _ in 0..10 {
                g1b.tick_combat(&ctx, &ground_1b, &mut rng, &mut events);
            }
            assert_eq!(g1b.state, GoonState::Walk, "1B goon at dist {dist} must walk toward Batman");
            assert_eq!(g1b.dir, 1);
            assert!(g1b.x > start_x);
        }

        // Level 2A goon past 475px viewport edge (550px) on same floor wakes and walks toward Batman,
        // while cross-floor Batman (rangey >= 420) stays Idle and stops Walk pursuit.
        let ground_2a = CollisionMask::for_stage(StageId::Level2A);
        let mut g2a = BankGoon::from_labs2a(crate::stage::labs2a::GOONS[0], 0);
        let g2a_start = g2a.x;
        let same_floor_edge = PlayerCombatContext {
            x_game: g2a_start + 550.0,
            y_game: g2a.y - 83.0,
            dir: -1,
            is_attacking: false,
            is_invincible: true,
            state_name: "stand",
        };
        for _ in 0..10 {
            g2a.tick_combat(&same_floor_edge, &ground_2a, &mut rng, &mut events);
        }
        assert_eq!(g2a.state, GoonState::Walk);
        assert!(g2a.x > g2a_start);

        let mut g2a_cross_idle = BankGoon::from_labs2a(crate::stage::labs2a::GOONS[0], 0);
        let other_floor = PlayerCombatContext {
            x_game: g2a_cross_idle.x + 300.0,
            y_game: g2a_cross_idle.y + 450.0,
            dir: -1,
            is_attacking: false,
            is_invincible: true,
            state_name: "stand",
        };
        for _ in 0..10 {
            g2a_cross_idle.tick_combat(&other_floor, &ground_2a, &mut rng, &mut events);
        }
        assert_eq!(g2a_cross_idle.state, GoonState::Idle);

        // Already-walking goon returns to Stand when Batman moves to another floor (rangey >= 420).
        g2a.tick_combat(&other_floor, &ground_2a, &mut rng, &mut events);
        assert_eq!(g2a.state, GoonState::Stand);
    }

    #[test]
    fn blocked_goon14_and_goon13_do_not_oscillate_stand_walk() {
        let ground_2a = CollisionMask::for_stage(StageId::Level2A);
        let squad = BankGoonSquad::new_labs2a();
        let mut rng = GoonRng::new(202);
        let mut events = Vec::new();

        let mut assert_no_oscillation = |mut goon: BankGoon, player_x: f32, player_y: f32| {
            let ctx = PlayerCombatContext {
                x_game: player_x,
                y_game: player_y,
                dir: 1,
                is_attacking: false,
                is_invincible: true,
                state_name: "stand",
            };
            let mut stopped_at_tick = None;
            let mut prev_state = goon.state;
            let mut post_stop_walk_entries = 0usize;
            let mut post_stop_dir_flips = 0usize;
            let mut prev_settled_dir = goon.dir;

            for tick in 0..140 {
                goon.tick_combat(&ctx, &ground_2a, &mut rng, &mut events);
                if stopped_at_tick.is_none()
                    && prev_state == GoonState::Walk
                    && goon.state == GoonState::Stand
                {
                    stopped_at_tick = Some(tick);
                } else if let Some(stop_tick) = stopped_at_tick {
                    if goon.state == GoonState::Walk {
                        post_stop_walk_entries += 1;
                    }
                    // Allow 1 tick after stopping for Stand to turn toward Batman, then require zero dir flips.
                    if tick > stop_tick + 1 && goon.dir != prev_settled_dir {
                        post_stop_dir_flips += 1;
                    }
                    prev_settled_dir = goon.dir;
                }
                prev_state = goon.state;
            }
            assert!(stopped_at_tick.is_some(), "{} never reached obstacle", goon.name);
            assert_eq!(post_stop_walk_entries, 0, "{} oscillated back into Walk", goon.name);
            assert_eq!(post_stop_dir_flips, 0, "{} flipped direction after settling", goon.name);
            assert_eq!(goon.state, GoonState::Stand);
        };

        // goon14 blocked by left wall (3136.45) and by right drop-off (4102.45)
        let goon14 = squad.goons[8].clone();
        assert_eq!(goon14.name, "goon14");
        assert_no_oscillation(goon14.clone(), 3000.0, goon14.y - 83.0);

        let mut goon14_right = goon14;
        goon14_right.x = 3980.0;
        assert_no_oscillation(goon14_right.clone(), 4350.0, goon14_right.y - 83.0);

        // goon13 blocked on left by step/wall at x=4630..4740
        let goon13 = squad.goons[6].clone();
        assert_eq!(goon13.name, "goon13");
        assert_no_oscillation(goon13.clone(), 4550.0, goon13.y - 83.0);

        // Overhead Batman (range <= 74 && !same_combat_plane) closes horizontally to <= 40px and waits cleanly in Stand
        let mut overhead_goon = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
        overhead_goon.state = GoonState::Stand;
        overhead_goon.attack_count = 6.0;
        let ground_1b = CollisionMask::level1b();
        let overhead_ctx = PlayerCombatContext {
            x_game: overhead_goon.x - 68.0,
            y_game: overhead_goon.y - 220.0,
            dir: 1,
            is_attacking: false,
            is_invincible: true,
            state_name: "jump",
        };
        for _ in 0..12 {
            overhead_goon.tick_combat(&overhead_ctx, &ground_1b, &mut rng, &mut events);
        }
        assert!((overhead_goon.x - overhead_ctx.x_game).abs() <= 40.0);
        assert_eq!(overhead_goon.state, GoonState::Stand);
    }

    #[test]
    fn wave2_respawn2_clamps_within_navigable_street_at_both_ends() {
        let ground = CollisionMask::level1b();
        for player_x in [-6350.0_f32, -6110.0, 500.0, 700.0] {
            let mut squad = BankGoonSquad::new();
            for g in &mut squad.goons {
                g.health = 0;
                g.active = false;
            }
            squad.e_kills = 10;
            let mut events = Vec::new();
            let player = PlayerCombatContext {
                x_game: player_x,
                y_game: 323.25,
                dir: -1,
                is_attacking: false,
                is_invincible: false,
                state_name: "stand",
            };
            squad.tick_combat(&player, &[], &ground, &mut events);
            assert_eq!(events, vec![GoonCombatEvent::Wave2Spawned { count: 8 }]);
            for g in &squad.goons[..8] {
                assert!(
                    (-6420.0..=750.0).contains(&g.x),
                    "Wave 2 goon spawned outside street bounds at x={} (player_x={})",
                    g.x,
                    player_x
                );
                assert!(
                    (g.x - player_x).abs() >= 300.0,
                    "Wave 2 goon spawned too close at x={} (player_x={})",
                    g.x,
                    player_x
                );
                assert!(!super::check_goon_wall_for_stage(StageId::Level1B, &ground, g.x, g.y, 0.0));
                assert!(!super::check_goon_wall_for_stage(
                    StageId::Level1B,
                    &ground,
                    g.x,
                    g.y,
                    g.speed * (g.dir as f32),
                ));
                assert!(super::check_goon_edge_for_stage(StageId::Level1B, &ground, g.x, g.y, 0.0));
                assert!(super::check_goon_edge_for_stage(
                    StageId::Level1B,
                    &ground,
                    g.x,
                    g.y,
                    50.0 * (g.dir as f32),
                ));
                assert_eq!(g.dir, if g.x >= player_x { -1 } else { 1 });
            }
        }
    }
}


// Isolated reference for the *dispatched Stand body*, not the whole goonAI
// callback. Keep this independent and test-only to measure the qualified
// native integration. AVM1 Math.random/Number arithmetic is modeled as f64; the native
// RNG is used only as a reproducible stream in the comparison test.
#[cfg(test)]
mod pt03_stand_reference {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Decision {
        state: GoonState,
        count: f64,
        reverse: bool,
    }

    fn source_stand(range: f64, before_count: f64, mut draw: impl FnMut() -> f64) -> Decision {
        let count = before_count + 1.0;
        // goonAI 116448..116610: unconditional first pair, then strict gates.
        let attack_roll = draw() - draw();
        if range < 100.0 && count > 5.0 && attack_roll > 0.7 {
            return Decision { state: GoonState::Attack, count: 0.0, reverse: false };
        }
        // 116615..116852: independent second pair; conditional fifth draw.
        if range < 150.0 && count < 8.0 {
            let movement_roll = draw() - draw();
            if movement_roll > 0.0 {
                return Decision {
                    state: GoonState::Retreat,
                    count: ((0.0 - draw()) * 10.0).trunc(),
                    reverse: movement_roll > 0.5,
                };
            }
            return Decision { state: GoonState::Walk, count, reverse: false };
        }
        // 116857..116944: threshold draw precedes range>300, even far away.
        let threshold = 25.0 + 20.0 * draw();
        let state = if count > threshold || range > 300.0 {
            GoonState::Walk
        } else {
            GoonState::Stand
        };
        Decision { state, count, reverse: false }
    }

    #[test]
    fn pt03_stand_source_boundaries_and_draw_order() {
        use GoonState::{Attack, Retreat, Stand, Walk};
        // Expected decisions are transcribed from the AVM1 branch targets,
        // not generated by the native implementation or its RNG.
        let cases: &[(&str, f64, f64, &[f64], GoonState, f64, bool)] = &[
            ("attack", 99.0, 5.0, &[0.9, 0.0], Attack, 0.0, false),
            ("attack_range_equal", 100.0, 5.0, &[0.9, 0.0, 0.0, 0.0], Walk, 6.0, false),
            ("attack_count_equal", 99.0, 4.0, &[0.9, 0.0, 0.0, 0.0], Walk, 5.0, false),
            ("attack_roll_equal", 99.0, 5.0, &[0.7, 0.0, 0.0, 0.0], Walk, 6.0, false),
            ("close_walk_negative", 149.0, 6.0, &[0.0, 0.0, 0.1, 0.9], Walk, 7.0, false),
            ("close_walk_zero", 149.0, 6.0, &[0.0, 0.0, 0.5, 0.5], Walk, 7.0, false),
            ("retreat_no_reverse", 149.0, 6.0, &[0.0, 0.0, 0.5, 0.0, 0.39], Retreat, -3.0, false),
            ("retreat_reverse", 149.0, 6.0, &[0.0, 0.0, 0.75, 0.0, 0.99], Retreat, -9.0, true),
            ("retreat_trunc_zero", 149.0, 6.0, &[0.0, 0.0, 0.25, 0.0, 0.09], Retreat, 0.0, false),
            ("retreat_zero_reset", 149.0, 6.0, &[0.0, 0.0, 0.25, 0.0, 0.0], Retreat, 0.0, false),
            ("close_range_equal", 150.0, 6.0, &[0.0, 0.0, 0.0], Stand, 7.0, false),
            ("close_count_equal", 149.0, 7.0, &[0.0, 0.0, 0.0], Stand, 8.0, false),
            ("far_range_equal", 300.0, 0.0, &[0.0, 0.0, 0.0], Stand, 1.0, false),
            ("far_requires_draw", 301.0, 0.0, &[0.0, 0.0, 0.99], Walk, 1.0, false),
            ("threshold_equal", 200.0, 34.0, &[0.0, 0.0, 0.5], Stand, 35.0, false),
            ("threshold_above", 200.0, 35.0, &[0.0, 0.0, 0.5], Walk, 36.0, false),
            ("threshold_max_near", 200.0, 44.0, &[0.0, 0.0, 0.999], Walk, 45.0, false),
            ("negative_before", 149.0, -9.0, &[0.0, 0.0, 0.0, 0.0], Walk, -8.0, false),
        ];
        for &(name, range, before, draws, state, count, reverse) in cases {
            let mut iter = draws.iter().copied();
            let got = source_stand(range, before, || iter.next().expect("unexpected extra draw"));
            assert_eq!(got, Decision { state, count, reverse }, "{name}");
            assert_eq!(iter.next(), None, "missing draw: {name}");
            println!("PT03_STAND_ORACLE {name} state={state:?} count={count} reverse={reverse} draws={}", draws.len());
        }
    }

    #[test]
    fn pt03_stand_source_native_comparison() {
        // Ranges >=90 avoid the earlier native proximity/close-retreat
        // transitions. Same seed does NOT establish original RNG parity.
        // Wall/edge qualification is sampled, never bypassed. Cross-floor
        // and blocked-timer rows explicitly preserve native safety behavior.
        let cases = [
            ("close_attack", 90.0_f32, 5.0_f32, false, 0_u16),
            ("close_move", 149.0, 6.0, false, 0),
            ("close_boundary", 150.0, 6.0, false, 0),
            ("far_boundary", 300.0, 24.0, false, 0),
            ("far", 301.0, 0.0, false, 0),
            ("cross_floor", 90.0, 5.0, true, 0),
            ("blocked_timer", 301.0, 0.0, false, 20),
        ];
        for stage in [StageId::Level1B, StageId::Level2A] {
            let ground = CollisionMask::for_stage(stage);
            for dir in [-1_i8, 1_i8] {
                for (name, gap, before, cross_floor, blocked) in cases {
                    let mut same_decision = 0;
                    let mut same_rng = 0;
                    let mut walk_safe = 0;
                    let mut retreat_safe = 0;
                    for seed in 1..=32_u64 {
                        let mut goon = if stage == StageId::Level1B {
                            BankGoon::from_spawn(BANK_GOON_SPAWNS[0])
                        } else {
                            BankGoon::from_labs2a(crate::stage::labs2a::GOONS[0], 0)
                        };
                        goon.state = GoonState::Stand;
                        goon.dir = dir;
                        goon.attack_count = before;
                        goon.blocked_ticks = blocked as _;
                        let x = goon.x;
                        let player_x = x + gap * f32::from(dir);
                        let player_y = if cross_floor { goon.y + 450.0 } else { goon.y - 83.0 };
                        assert_eq!(goon.same_combat_plane(player_y), !cross_floor);
                        let mut oracle_rng = GoonRng::new(seed);
                        let source = source_stand(f64::from((x - player_x).abs()), f64::from(before),
                            || f64::from(oracle_rng.next_f32()));
                        let can_walk = goon.can_advance_dir(&ground, dir);
                        if can_walk { walk_safe += 1; }
                        let retreat_dir = if source.reverse { dir } else { -dir };
                        let can_retreat = goon.can_advance_dir(&ground, retreat_dir);
                        if can_retreat { retreat_safe += 1; }
                        let mut native_rng = GoonRng::new(seed);
                        goon.tick_noncombat(player_x, player_y, &ground, &mut native_rng);
                        assert_eq!(goon.x, x, "dispatched Stand should not translate in this native fixture");
                        if cross_floor || blocked != 0 {
                            assert_eq!(goon.state, GoonState::Stand, "native safety qualification: {name}");
                        }
                        let expected_dir = if source.reverse { -dir } else { dir };
                        if !cross_floor && blocked == 0 && (x - player_x).abs() > 120.0 && can_walk {
                            assert_eq!(native_rng, oracle_rng, "qualified source movement draws: {name}");
                            if source.state == GoonState::Retreat && can_retreat {
                                assert_eq!(goon.state, GoonState::Retreat, "{name}");
                                assert_eq!(f64::from(goon.attack_count), source.count, "{name}");
                                assert_eq!(goon.dir, expected_dir, "{name}");
                            } else {
                                // Native early pursuit and unsafe-retreat fallback
                                // deliberately override the source Stand/Retreat choice.
                                assert_eq!(goon.state, GoonState::Walk, "{name}");
                                assert_eq!(goon.attack_count, before + 1.0, "{name}");
                                assert_eq!(goon.dir, dir, "{name}");
                            }
                            assert_eq!(goon.frame, 0);
                        }
                        if goon.state == source.state && f64::from(goon.attack_count) == source.count
                            && goon.dir == expected_dir { same_decision += 1; }
                        if native_rng.state == oracle_rng.state { same_rng += 1; }
                    }
                    println!("PT03_STAND_COMPARE stage={stage:?} dir={dir} case={name} n=32 decision_matches={same_decision} rng_matches={same_rng} walk_safe={walk_safe} retreat_safe={retreat_safe}");
                }
            }
        }
    }


    #[test]
    fn pt03_stand_source_pursuit_guards() {
        let ground = CollisionMask::level1b();
        // Locate a real right edge/wall with a safe left step on the
        // authored Bank mask, rather than mocking a successful probe.
        let edge_x = (-6500..=2000).step_by(5).map(|x| x as f32).find(|&x| {
            let mut g = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
            g.x = x;
            check_goon_edge_for_stage(g.stage_id, &ground, g.x, g.y, 0.0)
                && g.can_advance_dir(&ground, -1)
                && !g.can_advance_dir(&ground, 1)
        }).expect("Bank right obstacle with safe left step");
        // A positive movement roll without reversal requests a rightward
        // retreat when facing Batman to the left.
        let seed = (1..=256_u64).find(|&seed| {
            let mut rng = GoonRng::new(seed);
            let source = source_stand(149.0, 6.0, || f64::from(rng.next_f32()));
            source.state == GoonState::Retreat && !source.reverse
        }).expect("seed with source non-reversing retreat");
        for (label, dir, blocked) in [
            ("forward_obstacle", 1_i8, 0_u8),
            ("retreat_obstacle", -1_i8, 0_u8),
            ("blocked_timer", -1_i8, 20_u8),
        ] {
            let mut g = BankGoon::from_spawn(BANK_GOON_SPAWNS[0]);
            g.x = edge_x;
            g.set_state(GoonState::Stand);
            g.dir = dir;
            g.attack_count = 6.0;
            g.blocked_ticks = blocked;
            let mut rng = GoonRng::new(seed);
            let mut expected_rng = rng;
            if label == "retreat_obstacle" {
                let source = source_stand(149.0, 6.0, || f64::from(expected_rng.next_f32()));
                assert_eq!(source.state, GoonState::Retreat);
                assert!(!source.reverse);
            } else {
                let _ = expected_rng.next_f32();
                let _ = expected_rng.next_f32();
            }
            let px = g.x + 149.0 * f32::from(dir);
            let py = g.y - 83.0;
            g.tick_noncombat(px, py, &ground, &mut rng);
            assert_eq!(g.x, edge_x);
            assert_eq!(g.dir, dir);
            assert_eq!(g.attack_count, 7.0);
            assert_eq!(rng, expected_rng);
            if label == "retreat_obstacle" {
                assert_eq!(g.state, GoonState::Walk);
                assert_eq!(g.blocked_ticks, 0);
            } else {
                assert_eq!(g.state, GoonState::Stand);
                assert_eq!(g.blocked_ticks, if blocked == 0 { 20 } else { 19 });
            }
            println!("PT03_STAND_GUARD {label} x={edge_x} state={:?} count={} dir={} timer={}", g.state, g.attack_count, g.dir, g.blocked_ticks);
        }
    }
}

// PT09: source-backed counter increment at a blocked movement dispatch.
// Real authored masks, with a successful opposite-direction control.
// The native blocked Stand transition remains intentional safety policy.
#[cfg(test)]
mod pt09_blocked_counter_tests {
    use super::*;

    #[test]
    fn pt09_blocked_movement_counter_matches_source() {
        let mut cases = 0;
        for stage in [StageId::Level1B, StageId::Level2A] {
            let ground = CollisionMask::for_stage(stage);
            let squad = if stage == StageId::Level1B {
                BankGoonSquad::new()
            } else {
                BankGoonSquad::new_labs2a()
            };
            for blocked_dir in [-1_i8, 1_i8] {
                let obstacle = squad.goons.iter().find_map(|authored| {
                    (-1500..=1500).step_by(5).find_map(|dx| {
                        let mut g = authored.clone();
                        g.x += dx as f32;
                        (check_goon_edge_for_stage(stage, &ground, g.x, g.y, 0.0)
                            && g.can_advance_dir(&ground, -blocked_dir)
                            && !g.can_advance_dir(&ground, blocked_dir)).then_some(g)
                    })
                }).expect("PT09 requires real wall/edge with a clear opposite step");
                for state in [GoonState::Walk, GoonState::Retreat] {
                    for blocked in [true, false] {
                        let mut g = obstacle.clone();
                        let move_dir = if blocked { blocked_dir } else { -blocked_dir };
                        let face = if state == GoonState::Walk { move_dir } else { -move_dir };
                        g.set_state(state);
                        g.dir = face;
                        g.attack_count = 4.0;
                        let x0 = g.x;
                        let player_x = x0 + f32::from(face) * 149.0;
                        let player_y = g.y - 83.0;
                        let mut rng = GoonRng::new(0x1337_BCB1_0000);
                        assert_eq!(g.can_advance_dir(&ground, move_dir), !blocked);
                        g.tick_noncombat(player_x, player_y, &ground, &mut rng);
                        assert_eq!(g.attack_count, 5.0, "every dispatched movement callback counts once");
                        if blocked {
                            assert_eq!(g.x, x0, "do not walk through obstacles");
                            assert_eq!(g.state, GoonState::Stand, "retain native blocked-state safety");
                        } else {
                            assert!((g.x - x0 - f32::from(move_dir) * g.speed).abs() < 0.002);
                            assert_eq!(g.state, state);
                        }
                        println!("PT09_BLOCKED_COUNTER stage={stage:?} state={state:?} move_dir={move_dir} blocked={blocked} name={} x={x0:.2} y={:.2} count={} result={:?} dx={:.2}",
                            g.name, g.y, g.attack_count, g.state, g.x - x0);
                        cases += 1;
                    }
                }
            }
        }
        assert_eq!(cases, 16);
    }
}
