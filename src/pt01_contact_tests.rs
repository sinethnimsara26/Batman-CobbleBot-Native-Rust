//! Diagnostic only: raster occupancy is not an exact AVM1 shape oracle.
use super::*;
use crate::assets::{SpriteFrame, SpriteSet, batman_contact_qa_frames};
use crate::bank_goons::{BankGoon, GoonState, PlayerCombatContext};
use std::cell::RefCell;

fn raster_hit(frame: &SpriteFrame, px: f32, py: f32, dir: i32, x: f32, y: f32) -> bool {
    let (w, h) = (frame.image.w as i32, frame.image.h as i32);
    let mirrored = dir < 0;
    let ax = if mirrored { w as f32 - frame.anchor_x } else { frame.anchor_x };
    let col = (x - px + ax).floor() as i32;
    let row = (y - py + frame.anchor_y).floor() as i32;
    if col < 0 || col >= w || row < 0 || row >= h { return false; }
    let src_col = if mirrored { w - 1 - col } else { col };
    frame.image.pixels[row as usize * w as usize + src_col as usize] >> 24 != 0
}


#[derive(Clone, Copy)]
struct Phase {
    player: PlayerCombatContext,
    frame: usize,
    dx: f32,
}
struct EnemySample {
    name: &'static str,
    x: f32,
    y: f32,
    dir: i8,
    was_active: bool,
    before_state: GoonState,
    before_health: i32,
    after_state: GoonState,
    after_health: i32,
    after_active: bool,
    blocked_before: bool,
    blocks: bool,
    blocked_after: bool,
}
#[derive(Default)]
struct Capture {
    phase: Option<Phase>,
    enemies: Vec<EnemySample>,
}
thread_local! {
    // Armed for exactly one traced Game::tick; unrelated tests and matched
    // controls never collect rows. No production data or code path is added.
    static CAPTURE: RefCell<Option<Capture>> = RefCell::new(None);
}

pub(crate) fn record_phase(player: PlayerCombatContext, frame: usize, dx: f32) {
    CAPTURE.with(|slot| {
        if let Some(capture) = slot.borrow_mut().as_mut() {
            assert!(capture.phase.is_none(), "duplicate PT01 player phase");
            capture.phase = Some(Phase { player, frame, dx });
        }
    });
}

pub(crate) fn record_enemy(
    goon: &BankGoon, was_active: bool, before_state: GoonState, before_health: i32,
    blocked_before: bool, blocks: bool, blocked_after: bool,
) {
    CAPTURE.with(|slot| {
        if let Some(capture) = slot.borrow_mut().as_mut() {
            capture.enemies.push(EnemySample {
                name: goon.name, x: goon.x, y: goon.y, dir: goon.dir,
                was_active, before_state, before_health,
                after_state: goon.state, after_health: goon.health,
                after_active: goon.active, blocked_before, blocks, blocked_after,
            });
        }
    });
}

fn traced_tick(game: &mut Game, input: &mut InputState, ground: &CollisionMask,
    frames: &SpriteSet, scenario: &str, tick: usize, dir: i32) {
    CAPTURE.with(|slot| assert!(slot.replace(Some(Capture::default())).is_none()));
    game.tick(input, ground);
    let capture = CAPTURE.with(|slot| slot.replace(None).expect("armed PT01 capture"));
    let phase = capture.phase.expect("PT01 fixture did not reach enemy callback");
    // Current fixtures isolate one authored enemy; the ordered shadow loop
    // also preserves hypothetical zero-dx propagation if more are added.
    assert_eq!(capture.enemies.len(), 1, "PT01 fixture active enemy count");
    let frame = &frames.frames[phase.frame];
    let mut shadow_dx = phase.dx;
    let mut aggregate = false;
    for (order, enemy) in capture.enemies.iter().enumerate() {
        assert_eq!(enemy.blocked_before, aggregate, "PT01 native aggregate before");
        aggregate |= enemy.blocks;
        assert_eq!(enemy.blocked_after, aggregate, "PT01 native aggregate after");
        // This is a raster candidate at the native phase, not AVM1 shape
        // equivalence. Entry health is sampled after native bat/melee batching.
        let eligible = enemy.was_active && enemy.before_health > 0;
        let incoming = shadow_dx;
        let probe_x = enemy.x + 50.0 * enemy.dir as f32 + incoming;
        let low = eligible && raster_hit(frame, phase.player.x_game, phase.player.y_game,
            phase.player.dir, probe_x, enemy.y - 20.0);
        let high = eligible && !low && raster_hit(frame, phase.player.x_game, phase.player.y_game,
            phase.player.dir, probe_x, enemy.y - 120.0);
        if low || high { shadow_dx = 0.0; }
        println!("PT01_PHASE stage={:?} scenario={} dir={} tick={} order={} enemy={} player=({:.2},{:.2}) player_dir={} phase_frame={} post_frame={} requested_dx={:.2} shadow_in={:.2} shadow_out={:.2} native_before={} native_block={} native_after={} enemy_xy=({:.2},{:.2}) enemy_dir={} state={:?}->{:?} health={}->{} active={}->{} eligible={} probe_x={:.2} low={} high={}",
            game.active_stage(), scenario, dir, tick, order, enemy.name,
            phase.player.x_game, phase.player.y_game, phase.player.dir, phase.frame,
            game.animation_frame(), phase.dx, incoming, shadow_dx,
            enemy.blocked_before, enemy.blocks, enemy.blocked_after,
            enemy.x, enemy.y, enemy.dir, enemy.before_state, enemy.after_state,
            enemy.before_health, enemy.after_health, enemy.was_active, enemy.after_active,
            eligible, probe_x, low, high);
    }
}

// Select an authored goon and a sampled clear corridor in the real mask.
fn fixture(stage: StageId, ground: &CollisionMask) -> (usize, f32, f32) {
    let mut g = Game::new();
    g.start_stage(stage);
    let (ox, oy) = (g.level_origin_x(), g.level_origin_y());
    for (idx, enemy) in g.bank_goons.as_ref().unwrap().goons.iter().enumerate() {
        let x = enemy.x - ox;
        for dy in -45..=45 {
            let floor = (enemy.y - oy).floor() + dy as f32;
            if (-150..=150).step_by(5).all(|dx| {
                let xx = x + dx as f32;
                ground.solid(xx, floor + 3.0)
                    && !ground.solid(xx, floor - 4.0)
                    && !ground.solid(xx, floor - 40.0)
                    && !ground.solid(xx, floor - 75.0)
                    && !ground.solid(xx, floor - 120.0)
            }) { return (idx, x, floor); }
        }
    }
    panic!("PT01: no clear authored goon corridor on {:?}", stage);
}

fn setup(stage: StageId, f: (usize, f32, f32), dir: i32,
    scenario: &str, initial: GoonState, control: bool) -> Game {
    let (idx, x, floor) = f;
    let mut g = Game::new();
    g.start_stage(stage);
    g.screen = AppScreen::Playing;
    g.player.x = x - dir as f32 * if scenario == "away" { 40.0 } else { 90.0 };
    g.player.y = floor - PLAYER_H;
    g.player.dx = 0.0;
    g.player.dy = 0.0;
    g.player.dir = if scenario == "away" { -dir } else { dir };
    g.player.state = PlayerState::Stand;
    g.player.state_tick = 0;
    g.player.jumping = false;
    g.player.on_ground = true;
    g.player.walk_count = if scenario == "run" { 12 } else { 0 };
    // Isolate body contact from damage and stun; not a playability claim.
    g.player_invincible_ticks = 200;
    g.bank_biker = None;
    g.labs_eagles.clear();
    for (i, enemy) in g.bank_goons.as_mut().unwrap().goons.iter_mut().enumerate() {
        enemy.active = !control && i == idx;
        enemy.visible = enemy.active;
        if i == idx {
            enemy.dir = -(dir as i8);
            enemy.set_state(initial);
            if initial == GoonState::Die { enemy.health = 0; }
            if scenario == "vertical_offset" { enemy.y += 420.0; }
        }
    }
    g
}

#[test]
fn pt01_held_input_contact_trace() {
    let frames = batman_contact_qa_frames();
    assert_eq!(frames.logical_pixel_scale, 1.0);
    for stage in [StageId::Level1B, StageId::Level2A] {
        let ground = CollisionMask::for_stage(stage);
        let f = fixture(stage, &ground);
        for dir in [-1, 1] {
            for (scenario, initial, ticks) in [
                ("walk", GoonState::Stand, 12),
                ("run", GoonState::Stand, 12),
                ("away", GoonState::Stand, 5),
                ("jump", GoonState::Stand, 12),
                ("vertical_offset", GoonState::Stand, 12),
                ("hurt", GoonState::Hurt, 12),
                ("fall", GoonState::Fall, 12),
                ("dead", GoonState::Die, 12),
            ] {
                let mut game = setup(stage, f, dir, scenario, initial, false);
                let mut control = setup(stage, f, dir, scenario, initial, true);
                let key = if game.player.dir < 0 { VK_LEFT } else { VK_RIGHT };
                let mut input = InputState::default();
                let mut ctrl_input = InputState::default();
                input.set(key, true);
                ctrl_input.set(key, true);
                if scenario == "jump" {
                    input.set(VK_SPACE, true);
                    ctrl_input.set(VK_SPACE, true);
                }
                let start_x = game.player.x;
                let mut crossed = false;
                let mut zero_dx = 0;
                let mut raster_hits = 0;
                for tick in 0..ticks {
                    let pre_x = game.player.x;
                    traced_tick(&mut game, &mut input, &ground, &frames, scenario, tick, dir);
                    control.tick(&mut ctrl_input, &ground);
                    input.set(VK_SPACE, false);
                    ctrl_input.set(VK_SPACE, false);
                    let enemy = &game.bank_goons.as_ref().unwrap().goons[f.0];
                    let px = game.player.x + game.level_origin_x();
                    let py = game.player.y + game.level_origin_y();
                    let frame_id = game.animation_frame();
                    let frame = &frames.frames[frame_id];
                    // Post-tick frame and matched control dx are approximations,
                    // NOT captured original/native callback state.
                    let probe_x = enemy.x + 50.0 * enemy.dir as f32 + control.player.dx;
                    let low = raster_hit(frame, px, py, game.player.dir, probe_x, enemy.y - 20.0);
                    let high = !low && raster_hit(frame, px, py, game.player.dir, probe_x, enemy.y - 120.0);
                    if low || high { raster_hits += 1; }
                    if game.player.dx == 0.0 && control.player.dx != 0.0 { zero_dx += 1; }
                    if (px - enemy.x) * dir as f32 > 0.0 { crossed = true; }
                    println!("PT01_TRACE stage={:?} scenario={} dir={} tick={} player=({:.2},{:.2}) step={:.2} dx={:.2} control_dx={:.2} control_x={:.2} frame={} enemy=({:.2},{:.2}) enemy_dir={} enemy_state={:?} low={} high={} on_ground={}",
                        stage, scenario, dir, tick, px, py, game.player.x - pre_x,
                        game.player.dx, control.player.dx, control.player.x + control.level_origin_x(),
                        frame_id, enemy.x, enemy.y, enemy.dir, enemy.state, low, high, game.player.on_ground);
                }
                println!("PT01_SUMMARY stage={:?} scenario={} dir={} fixture={:?} crossed={} zero_dx={} post_raster_hits={} travel={:.2} control_travel={:.2}",
                    stage, scenario, dir, f, crossed, zero_dx, raster_hits,
                    game.player.x - start_x, control.player.x - start_x);
                // Assert control reachability, not an invented contact rule.
                if matches!(scenario, "walk" | "run") {
                    assert!((control.player.x - f.1) * dir as f32 > 15.0,
                        "PT01 control did not cross authored goon x: {:?} {} {}", stage, scenario, dir);
                    assert!(control.fadeout_tick.is_none(), "control left fixture");
                }
            }
        }
    }
    pt01_close_encounter_matrix(&frames);
    pt01_close_walk_retreat_transition();
    pt02_biker_contact_matrix(&frames);
    pt02_held_input_encounters(&frames);
    pt02_delayed_encounters(&frames);
    pt03_damage_cadence(&frames);
}

// PT02: exercise the real Game enemy/event callback with controlled phase
// poses and relative offsets. This is not a held-input or original Flash run.
fn pt02_biker_contact_matrix(frames: &SpriteSet) {
    use crate::bank_biker::{BikerSound, BikerState, BIKER_INITIAL_Y};
    let stage = StageId::Level1B;
    let ground = CollisionMask::for_stage(stage);
    let f = fixture(stage, &ground);
    let mut cases = 0;
    for state in [PlayerState::Stand, PlayerState::Run, PlayerState::Punch] {
        for dir in [-1, 1] {
            for invincible in [false, true] {
                for gap in [-90.0_f32, -50.0, -45.0, -25.0, 0.0, 25.0, 45.0, 50.0, 90.0] {
                    let mut game = Game::new();
                    game.start_stage(stage);
                    game.screen = AppScreen::Playing;
                    game.bank_goons = None;
                    game.labs_eagles.clear();
                    game.shots.clear();
                    game.player.x = f.1;
                    game.player.y = f.2 - PLAYER_H;
                    game.player.dir = dir;
                    game.player.state = state;
                    game.player.state_tick = 0;
                    game.player.dx = if state == PlayerState::Run { 19.0 * dir as f32 } else { 0.0 };
                    game.player.dy = 0.0;
                    game.player_attacking = state == PlayerState::Punch;
                    game.player_invincible_ticks = if invincible { 35 } else { 0 };
                    let px = game.player.x + game.level_origin_x();
                    let py = game.player.y + game.level_origin_y();
                    let dx = game.player.dx;
                    let frame_id = game.animation_frame();
                    let frame = &frames.frames[frame_id];
                    let mut biker = BankBiker::new();
                    // Keep original Y, speed, facing and strength; offset X to
                    // obtain the desired post-drive gap in a real street plane.
                    biker.x = px + gap - biker.speed * biker.dir;
                    let pre_x = biker.x;
                    game.bank_biker = Some(biker);
                    let before_health = game.health;
                    let before_score = game.score;
                    game.tick_stage_enemies(&ground);
                    let biker = game.bank_biker.as_ref().expect("PT02 biker fixture");
                    let probe_x = biker.x + 50.0 * biker.dir + dx;
                    let probe_y = biker.y - 40.0;
                    let shadow_hit = raster_hit(frame, px, py, dir, probe_x, probe_y);
                    let damage = before_health - game.health;
                    let score = game.score - before_score;
                    assert!((biker.x - pre_x - biker.speed * biker.dir).abs() < 0.01,
                        "PT02 fixture must reach ordinary drive branch");
                    assert_eq!(biker.y, BIKER_INITIAL_Y);
                    assert!(damage >= 0 && damage <= biker.strength as i32);
                    assert!(score == 0 || score == 100);
                    assert!(!(damage > 0 && score > 0), "PT02 isolated callback double outcome");
                    if invincible { assert_eq!(damage, 0, "existing invincibility gate"); }
                    println!("PT02_PHASE pose={:?} dir={} invincible={} gap={} player=({:.2},{:.2}) frame={} requested_dx={:.2} result_dx={:.2} biker_pre_x={:.2} biker_post=({:.2},{:.2}) probe=({:.2},{:.2}) shadow_hit={} damage={} score={} biker_state={:?} player_state={:?}",
                        state, dir, invincible, gap, px, py, frame_id, dx, game.player.dx,
                        pre_x, biker.x, biker.y, probe_x, probe_y, shadow_hit, damage, score,
                        biker.state, game.player.state);
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 108);
    // Regression for the four simultaneous-hit witnesses in run45964476100.
    // Contact precedes projectile handling. Preserve the native Fall guard,
    // invulnerability gate and swept projectile geometry.
    for attacking in [false, true] {
        for hurt in [false, true] {
            let mut biker = BankBiker::new();
            biker.x = -biker.speed;
            let mut events = Vec::new();
            let consumed = biker.tick_swept(0.0, 323.25, attacking, hurt,
                &[(-50.0, 50.0, 303.25)], &mut events);
            assert_eq!(biker.state, BikerState::Fall);
            assert_eq!(events.iter().filter(|e| matches!(e, BikerEvent::Score(100))).count(), 1);
            let mut expected = Vec::new();
            if !attacking && !hurt {
                expected.push(BikerEvent::Sound(BikerSound::Kick));
                expected.push(BikerEvent::PlayerHurt { damage: 10 });
            }
            expected.push(BikerEvent::Score(100));
            expected.push(BikerEvent::Sound(BikerSound::Bam));
            assert_eq!(events, expected, "PT02 contact must precede projectile");
            assert_eq!(consumed, if attacking { None } else { Some(0) },
                "PT02 preserve native Fall projectile guard");
            assert!(!biker.alive);
            assert_eq!(biker.frame, 0);
            println!("PT02_PRIORITY attacking={} hurt={} consumed={:?} events={:?}",
                attacking, hurt, consumed, events);
        }
    }
}


#[test]
fn pt01_raster_hit_respects_anchor_and_mirroring() {
    let frame = SpriteFrame {
        image: crate::assets::Image { w: 4, h: 2, pixels: vec![0, 0xff000000, 0, 0, 0, 0, 0, 0] },
        anchor_x: 1.0, anchor_y: 1.0,
    };
    assert!(raster_hit(&frame, 100.0, 200.0, 1, 100.0, 199.0));
    assert!(!raster_hit(&frame, 100.0, 200.0, 1, 99.0, 199.0));
    assert!(raster_hit(&frame, 100.0, 200.0, -1, 99.0, 199.0));
    assert!(!raster_hit(&frame, 100.0, 200.0, -1, 100.0, 199.0));
    assert!(!raster_hit(&frame, 100.0, 200.0, -1, 99.0, 200.0));
}

// Expand only the diagnostic, not the gameplay rules. Initial close-range
// offsets and hurt/fall are controlled stress fixtures, not a human playthrough.
fn pt01_close_encounter_matrix(frames: &SpriteSet) {
    for stage in [StageId::Level1B, StageId::Level2A] {
        let ground = CollisionMask::for_stage(stage);
        let f = fixture(stage, &ground);
        let mut valid_controls = 0;
        let mut cases = 0;
        for dir in [-1, 1] {
            for initial in [GoonState::Stand, GoonState::Hurt, GoonState::Fall] {
                for gap in [30.0_f32, 90.0] {
                    for damage_enabled in [false, true] {
                        cases += 1;
                        let mut game = setup(stage, f, dir, "run", initial, false);
                        let mut control = setup(stage, f, dir, "run", initial, true);
                        game.player.x = f.1 - gap * dir as f32;
                        control.player.x = game.player.x;
                        if damage_enabled {
                            game.player_invincible_ticks = 0;
                            control.player_invincible_ticks = 0;
                        }
                        let key = if dir < 0 { VK_LEFT } else { VK_RIGHT };
                        let mut input = InputState::default();
                        let mut ctrl_input = InputState::default();
                        input.set(key, true);
                        ctrl_input.set(key, true);
                        let mut crossing = false;
                        let mut player_crossing = false;
                        let mut ctrl_crossing = false;
                        let mut witness = false;
                        let scenario = format!("close_{:?}_{}_damage{}", initial, gap, damage_enabled);
                        for tick in 0..12 {
                            let pre_x = game.player.x + game.level_origin_x();
                            let pre_y = game.player.y + game.level_origin_y();
                            let pre_ground = game.player.on_ground;
                            let pre_state = game.player.state;
                            let pre_enemy = &game.bank_goons.as_ref().unwrap().goons[f.0];
                            let (ex, ey, es, alive) = (pre_enemy.x, pre_enemy.y,
                                pre_enemy.state, pre_enemy.active && pre_enemy.health > 0);
                            let pre_health = game.health;
                            traced_tick(&mut game, &mut input, &ground, frames, &scenario, tick, dir);
                            control.tick(&mut ctrl_input, &ground);
                            if game.fadeout_tick.is_some() || control.fadeout_tick.is_some() {
                                break;
                            }
                            let post_x = game.player.x + game.level_origin_x();
                            let post_y = game.player.y + game.level_origin_y();
                            let enemy = &game.bank_goons.as_ref().unwrap().goons[f.0];
                            let relative_cross = (pre_x - ex) * dir as f32 <= 0.0
                                && (post_x - enemy.x) * dir as f32 > 0.0;
                            let crossed_old_center = (pre_x - ex) * dir as f32 <= 0.0
                                && (post_x - ex) * dir as f32 > 0.0;
                            crossing |= relative_cross;
                            player_crossing |= relative_cross && crossed_old_center;
                            ctrl_crossing |= (control.player.x - f.1) * dir as f32 > 15.0;
                            if !witness && relative_cross && alive {
                                witness = true;
                                println!("PT01_CLOSE_WITNESS stage={:?} initial={:?} gap={} damage={} dir={} tick={} player_x={:.2}->{:.2} player_y={:.2}->{:.2} enemy_x={:.2}->{:.2} enemy_y={:.2}->{:.2} player_crossed_old_center={} pre_ground={} post_ground={} player_state={:?}->{:?} enemy_state={:?}->{:?} health={}->{} dx={:.2}",
                                    stage, initial, gap, damage_enabled, dir, tick,
                                    pre_x, post_x, pre_y, post_y, ex, enemy.x, ey, enemy.y,
                                    crossed_old_center, pre_ground, game.player.on_ground,
                                    pre_state, game.player.state, es, enemy.state,
                                    pre_health, game.health, game.player.dx);
                            }
                        }
                        if ctrl_crossing { valid_controls += 1; }
                        // Regression for the 16 player-driven crossings witnessed
                        // in run 45849657061. This guards the current geometric
                        // approximation, not exact Flash shape hitTest parity.
                        if gap == 30.0 && matches!(initial, GoonState::Hurt | GoonState::Fall) {
                            assert!(ctrl_crossing, "PT01 close control did not cross: {:?} {:?} dir={} damage={}", stage, initial, dir, damage_enabled);
                            assert!(!player_crossing, "PT01 living hurt/fall goon crossed: {:?} {:?} dir={} damage={}", stage, initial, dir, damage_enabled);
                        }
                        println!("PT01_CLOSE_SUMMARY stage={:?} initial={:?} gap={} damage={} dir={} control_crossed={} relative_crossed={} player_crossed_old_center={} live_witness={} health={}",
                            stage, initial, gap, damage_enabled, dir, ctrl_crossing, crossing,
                            player_crossing, witness, game.health);
                    }
                }
            }
        }
        assert_eq!(cases, 24);
        assert!(valid_controls > 0, "PT01 close matrix: no reachable control on {:?}", stage);
    }
}



// Isolate enemy-initiated motion on the actual authored floor, with
// Batman stationary. This tests the narrow source transition, not
// whether all original vector-shape contacts prevent relative crossing.
fn pt01_close_walk_retreat_transition() {
    use crate::bank_goons::{GoonRng, check_goon_wall_for_stage, check_goon_edge_for_stage};
    for stage in [StageId::Level1B, StageId::Level2A] {
        let ground = CollisionMask::for_stage(stage);
        let f = fixture(stage, &ground);
        for dir in [-1_i32, 1] {
            for (gap, count, expected_step) in [
                (4.0_f32, 0.0_f32, -1.0_f32),
                (30.0, 6.0, -1.0),
                (49.0, 10.0, -1.0),
                (50.0, 0.0, 1.0),
                (30.0, 11.0, 0.0),
            ] {
                for combat in [false, true] {
                    let game = setup(stage, f, dir, "stand", GoonState::Walk, false);
                    let mut enemy = game.bank_goons.as_ref().unwrap().goons[f.0].clone();
                    let ex = enemy.x;
                    enemy.dir = dir as i8;
                    enemy.attack_count = count;
                    let px = ex + gap * dir as f32;
                    let py = enemy.y - 75.0;
                    let dx = expected_step * enemy.speed * dir as f32;
                    if dx != 0.0 {
                        assert!(!check_goon_wall_for_stage(stage, &ground, ex, enemy.y, dx));
                        assert!(check_goon_edge_for_stage(stage, &ground, ex, enemy.y,
                            50.0 * dx.signum()), "PT01 retreat fixture needs clear ground");
                    }
                    let ctx = PlayerCombatContext {
                        x_game: px, y_game: py, dir: -dir,
                        is_attacking: false, is_invincible: false, state_name: "stand",
                    };
                    let mut rng = GoonRng::new(600);
                    let mut events = Vec::new();
                    if combat {
                        enemy.tick_combat(&ctx, &ground, &mut rng, &mut events);
                    } else {
                        enemy.tick_noncombat(px, py, &ground, &mut rng);
                    }
                    assert!((enemy.x - ex - dx).abs() < 0.01,
                        "PT01 close Walk {:?} dir={} gap={} count={} combat={}",
                        stage, dir, gap, count, combat);
                    if count == 11.0 {
                        assert_eq!(enemy.state, GoonState::Attack);
                        assert_eq!(enemy.attack_count, 0.0);
                    } else if gap < 50.0 && count == 0.0 {
                        assert_eq!(enemy.state, GoonState::Retreat);
                    } else if gap == 50.0 {
                        assert_eq!(enemy.state, GoonState::Walk);
                    }
                    assert!(events.is_empty());
                    println!("PT01_RETREAT_BOUNDARY stage={:?} dir={} gap={} count={} combat={} step={:.2} state={:?}",
                        stage, dir, gap, count, combat, enemy.x - ex, enemy.state);
                }
            }
            for gap in [4.0_f32, 30.0] {
                let mut game = setup(stage, f, -dir, "stand", GoonState::Walk, false);
                game.player.x = f.1 + gap * dir as f32;
                game.player_invincible_ticks = 0;
                let px = game.player.x + game.level_origin_x();
                let (ex, speed) = {
                    let enemy = &mut game.bank_goons.as_mut().unwrap().goons[f.0];
                    enemy.dir = dir as i8;
                    enemy.attack_count = 0.0;
                    (enemy.x, enemy.speed)
                };
                // Exact relative placement in game coordinates, irrespective
                // of the stage-local fixture's world origin.
                assert!((px - ex - gap * dir as f32).abs() < 0.01);
                game.tick(&mut InputState::default(), &ground);
                let post_px = game.player.x + game.level_origin_x();
                let enemy = &game.bank_goons.as_ref().unwrap().goons[f.0];
                assert!((post_px - px).abs() < 0.01);
                assert!((enemy.x - ex + speed * dir as f32).abs() < 0.01);
                assert_eq!(enemy.state, GoonState::Retreat);
                assert_eq!(game.health, 100);
                assert!(game.fadeout_tick.is_none());
                println!("PT01_RETREAT_STATIONARY stage={:?} dir={} gap={} player_step={:.2} enemy_step={:.2} health={}",
                    stage, dir, gap, post_px - px, enemy.x - ex, game.health);
            }
        }
    }
}

// PT02: held-input encounters through the real Game::tick. The existing
// test-only phase hook samples the player before enemy dispatch. With all
// other enemies and pickups isolated, the biker before/after tick brackets
// its sole callback; the matched control uses an unimpeded virtual biker.
fn pt02_held_input_encounters(frames: &SpriteSet) {
    use crate::bank_biker::{BikerState, BIKER_INITIAL_Y, BIKER_SPEED};
    let stage = StageId::Level1B;
    let ground = CollisionMask::for_stage(stage);
    let f = fixture(stage, &ground);
    let mut cases = 0;
    for dir in [-1, 1] {
        for scenario in ["stand", "walk", "run", "jump", "punch"] {
            for gap in [30.0_f32, 48.0] {
                for invincible in [false, true] {
                    let make_game = || {
                        let mut g = setup(stage, f, dir, scenario, GoonState::Stand, true);
                        g.player.x = f.1;
                        g.player.dir = dir;
                        g.bank_goons = None;
                        g.pickups.fill(true);
                        g.shots.clear();
                        g.player_invincible_ticks = if invincible { 35 } else { 0 };
                        g
                    };
                    let mut game = make_game();
                    let mut control = make_game();
                    let start_x = game.player.x + game.level_origin_x();
                    let start_y = game.player.y + game.level_origin_y();
                    let mut biker = BankBiker::new();
                    // Canonical rightward travel: from behind a right-facing
                    // player or in front of a left-facing player. X is staged.
                    biker.x = start_x - gap;
                    let initial_biker_x = biker.x;
                    game.bank_biker = Some(biker);
                    let mut input = InputState::default();
                    let mut ctrl_input = InputState::default();
                    for keys in [&mut input, &mut ctrl_input] {
                        if matches!(scenario, "walk" | "run" | "jump") {
                            keys.set(if dir < 0 { VK_LEFT } else { VK_RIGHT }, true);
                        }
                        if scenario == "jump" { keys.set(VK_SPACE, true); }
                        if scenario == "punch" { keys.set(VK_S, true); }
                    }
                    let mut crossed = false;
                    let mut player_crossed_old_center = false;
                    let mut control_crossed = false;
                    let mut control_pose_seen = false;
                    let mut shadow_hits = 0;
                    let mut native_hits = 0;
                    for tick in 0..8 {
                        let pre_px = game.player.x + game.level_origin_x();
                        let pre_biker = game.bank_biker.as_ref().unwrap().clone();
                        let pre_health = game.health;
                        let pre_score = game.score;
                        CAPTURE.with(|slot| assert!(slot.replace(Some(Capture::default())).is_none()));
                        game.tick(&mut input, &ground);
                        let capture = CAPTURE.with(|slot| slot.replace(None).unwrap());
                        assert!(capture.enemies.is_empty());
                        let phase = capture.phase.expect("PT02 biker callback not reached");
                        CAPTURE.with(|slot| assert!(slot.replace(Some(Capture::default())).is_none()));
                        control.tick(&mut ctrl_input, &ground);
                        let ctrl = CAPTURE.with(|slot| slot.replace(None).unwrap());
                        let cp = ctrl.phase.expect("PT02 control callback not reached");
                        assert!(ctrl.enemies.is_empty());
                        input.set(VK_SPACE, false);
                        ctrl_input.set(VK_SPACE, false);
                        assert!(game.fadeout_tick.is_none() && control.fadeout_tick.is_none());
                        assert!(game.shots.is_empty() && control.shots.is_empty());
                        assert_eq!(control.health, 100);
                        assert_eq!(control.score, 0);
                        let b = game.bank_biker.as_ref().unwrap();
                        assert_eq!(b.y, BIKER_INITIAL_Y);
                        assert_eq!(b.dir, 1.0);
                        assert_eq!(b.speed, BIKER_SPEED);
                        let drive = pre_biker.active && pre_biker.state == BikerState::Drive;
                        if drive {
                            assert!((b.x - pre_biker.x - BIKER_SPEED).abs() < 0.01);
                        }
                        let probe_x = b.x + 50.0 * b.dir + phase.dx;
                        let probe_y = b.y - 40.0;
                        let shadow = drive && raster_hit(&frames.frames[phase.frame],
                            phase.player.x_game, phase.player.y_game, phase.player.dir,
                            probe_x, probe_y);
                        let damage = pre_health - game.health;
                        let score = game.score - pre_score;
                        assert!(damage == 0 || damage == b.strength as i32);
                        assert!(score == 0 || score == 100);
                        assert!(!(damage > 0 && score > 0));
                        if phase.player.is_invincible { assert_eq!(damage, 0); }
                        if !drive { assert_eq!((damage, score), (0, 0)); }
                        if score > 0 { assert_eq!(b.state, BikerState::Fall); }
                        let relative_cross = drive && pre_biker.x < pre_px
                            && b.x >= phase.player.x_game;
                        let old_center_cross = drive && pre_biker.x < pre_px
                            && phase.player.x_game <= pre_biker.x;
                        crossed |= relative_cross;
                        player_crossed_old_center |= old_center_cross;
                        let virtual_x = initial_biker_x + (tick + 1) as f32 * BIKER_SPEED;
                        control_crossed |= virtual_x >= cp.player.x_game;
                        control_pose_seen |= match scenario {
                            "stand" => cp.dx == 0.0,
                            "walk" | "run" => cp.dx * dir as f32 > 0.0,
                            "jump" => cp.player.y_game < start_y - 10.0,
                            "punch" => cp.player.is_attacking,
                            _ => unreachable!(),
                        };
                        shadow_hits += usize::from(shadow);
                        native_hits += usize::from(damage > 0 || score > 0);
                        println!("PT02_HELD_PHASE dir={} scenario={} gap={} invincible={} tick={} player_pre_x={:.2} player=({:.2},{:.2}) player_dir={} state={:?} frame={} requested_dx={:.2} attacking={} hurt_gate={} biker_pre=({:.2},{:.2}) biker_post=({:.2},{:.2}) biker_state={:?}->{:?} probe=({:.2},{:.2}) shadow={} damage={} score={} health={} post_state={:?} relative_cross={} old_center_cross={} control=({:.2},{:.2}) control_dx={:.2} control_frame={} virtual_biker_x={:.2}",
                            dir, scenario, gap, invincible, tick, pre_px,
                            phase.player.x_game, phase.player.y_game, phase.player.dir,
                            phase.player.state_name, phase.frame, phase.dx,
                            phase.player.is_attacking, phase.player.is_invincible,
                            pre_biker.x, pre_biker.y, b.x, b.y, pre_biker.state, b.state,
                            probe_x, probe_y, shadow, damage, score, game.health,
                            game.player.state, relative_cross, old_center_cross,
                            cp.player.x_game, cp.player.y_game, cp.dx, cp.frame, virtual_x);
                    }
                    assert!(control_pose_seen, "PT02 held-input control pose missing: {} {}", scenario, dir);
                    if matches!(scenario, "walk" | "run") {
                        assert!((control.player.x + control.level_origin_x() - start_x) * dir as f32 > 15.0);
                    }
                    // Short encounter, no invulnerability expiration and no
                    // projectile/pickup confounds: at most one damage or defeat.
                    assert!(game.health == 100 || game.health == 90);
                    assert!(game.score == 0 || game.score == 100);
                    if invincible { assert_eq!(game.health, 100); }
                    println!("PT02_HELD_SUMMARY dir={} scenario={} gap={} invincible={} control_crossed={} relative_crossed={} old_center_crossed={} shadow_hits={} native_hits={} health={} score={} player_travel={:.2} control_travel={:.2}",
                        dir, scenario, gap, invincible, control_crossed, crossed,
                        player_crossed_old_center, shadow_hits, native_hits, game.health, game.score,
                        game.player.x + game.level_origin_x() - start_x,
                        control.player.x + control.level_origin_x() - start_x);
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 40);
}


// Delayed encounters are deliberately separate from the verified close matrix.
// Preflight uses the actual no-enemy Game::tick on the source mask, not an
// assumed flat street or a synthetic collision mask.
fn pt02_delayed_setup(f: (usize, f32, f32), dir: i32, scenario: &str,
    invincible: bool) -> (Game, InputState) {
    let mut game = setup(StageId::Level1B, f, dir, scenario, GoonState::Stand, true);
    game.player.x = f.1;
    game.player.dir = dir;
    game.bank_goons = None;
    game.pickups.fill(true);
    game.shots.clear();
    game.player_invincible_ticks = if invincible { 35 } else { 0 };
    let mut input = InputState::default();
    if scenario != "stand" {
        input.set(if dir < 0 { VK_LEFT } else { VK_RIGHT }, true);
    }
    if scenario == "jump" {
        input.set(VK_SPACE, true);
    }
    (game, input)
}

fn pt02_delayed_tick(game: &mut Game, input: &mut InputState,
    ground: &CollisionMask) -> Option<Phase> {
    CAPTURE.with(|slot| assert!(slot.replace(Some(Capture::default())).is_none()));
    game.tick(input, ground);
    let capture = CAPTURE.with(|slot| slot.replace(None).unwrap());
    assert!(capture.enemies.is_empty());
    // One press, then release: do not turn this into a glide experiment.
    input.set(VK_SPACE, false);
    capture.phase
}

fn pt02_delayed_fixture(ground: &CollisionMask, base: (usize, f32, f32),
    dir: i32, scenario: &str, gap: f32) -> ((usize, f32, f32), usize) {
    use crate::bank_biker::BIKER_SPEED;
    const MAX_TICKS: usize = 32;
    // Try the verified corridor first, then nearby starts on the same
    // authored street plane. Actual control traversal qualifies each start.
    for offset in std::iter::once(0).chain((-1000..=1000).step_by(50).filter(|x| *x != 0)) {
        let f = (base.0, base.1 + offset as f32, base.2);
        if !(-20..=20).step_by(5).all(|dx| {
            let x = f.1 + dx as f32;
            ground.solid(x, f.2 + 3.0) && !ground.solid(x, f.2 - 4.0)
                && !ground.solid(x, f.2 - 75.0)
        }) { continue; }
        let (mut g, mut input) = pt02_delayed_setup(f, dir, scenario, false);
        let start_x = g.player.x + g.level_origin_x();
        let start_y = g.player.y + g.level_origin_y();
        let mut airborne_before_window = false;
        let mut first_window = None;
        let mut end_tick = None;
        for tick in 0..MAX_TICKS {
            let pre_x = g.player.x;
            let pre_dx = g.player.dx;
            let Some(p) = pt02_delayed_tick(&mut g, &mut input, ground) else { break; };
            if g.fadeout_tick.is_some() || g.health != 100 || g.score != 0
                || !g.shots.is_empty() || (g.player.x - pre_x - pre_dx).abs() > 0.05 {
                break;
            }
            // Ground scenarios must stay on this street plane; the jump may
            // rise but must not fall to a different floor or pit.
            if p.player.y_game > start_y + 8.0
                || (scenario != "jump" && (p.player.y_game - start_y).abs() > 8.0) {
                break;
            }
            let virtual_x = start_x - gap + (tick + 1) as f32 * BIKER_SPEED;
            let rel = p.player.x_game - virtual_x;
            if first_window.is_none() && rel.abs() <= 45.0 {
                first_window = Some(tick);
                if scenario == "jump" && !airborne_before_window { break; }
            }
            if first_window.is_none() && p.player.y_game < start_y - 10.0
                && g.player.jumping && !g.player.on_ground {
                airborne_before_window = true;
            }
            if end_tick.is_none() && rel < -0.001 {
                // Require two samples after a strict crossing, within the
                // 35-tick native invulnerability period.
                end_tick = Some(tick + 2);
            }
            if end_tick == Some(tick) && first_window.is_some() {
                return (f, tick + 1);
            }
        }
    }
    panic!("PT02 delayed: no qualified street control dir={} scenario={} gap={}", dir, scenario, gap);
}

fn pt02_delayed_encounters(frames: &SpriteSet) {
    use crate::bank_biker::{BikerState, BIKER_INITIAL_Y, BIKER_SPEED};
    let ground = CollisionMask::for_stage(StageId::Level1B);
    let base = fixture(StageId::Level1B, &ground);
    let mut cases = 0;
    for dir in [-1, 1] {
        for scenario in ["stand", "run", "jump"] {
            for gap in [120.0_f32, 144.0] {
                let (f, ticks) = pt02_delayed_fixture(&ground, base, dir, scenario, gap);
                for invincible in [false, true] {
                    let (mut game, mut input) = pt02_delayed_setup(f, dir, scenario, invincible);
                    let (mut control, mut ctrl_input) = pt02_delayed_setup(f, dir, scenario, invincible);
                    let start_x = game.player.x + game.level_origin_x();
                    let start_y = game.player.y + game.level_origin_y();
                    let mut biker = BankBiker::new();
                    biker.x = start_x - gap;
                    game.bank_biker = Some(biker);
                    let mut first_native = None;
                    let mut first_shadow = None;
                    let mut first_eligible_shadow = None;
                    let mut first_window = None;
                    let mut first_control_window = None;
                    let mut first_control_airborne = None;
                    let mut strict_cross = None;
                    let mut equal_center = None;
                    let mut control_cross = None;
                    let mut old_center = None;
                    for tick in 0..ticks {
                        let pre_px = game.player.x + game.level_origin_x();
                        let pre_biker_x = game.bank_biker.as_ref().unwrap().x;
                        let pre_health = game.health;
                        let p = pt02_delayed_tick(&mut game, &mut input, &ground)
                            .expect("PT02 delayed game callback missing");
                        let cp = pt02_delayed_tick(&mut control, &mut ctrl_input, &ground)
                            .expect("PT02 delayed control callback missing");
                        assert!(game.fadeout_tick.is_none() && control.fadeout_tick.is_none());
                        assert_eq!((control.health, control.score), (100, 0));
                        assert_eq!(game.score, 0);
                        assert!(game.shots.is_empty() && control.shots.is_empty());
                        let b = game.bank_biker.as_ref().unwrap();
                        assert!(b.active && b.state == BikerState::Drive);
                        assert_eq!((b.y, b.speed, b.dir), (BIKER_INITIAL_Y, BIKER_SPEED, 1.0));
                        assert!((b.x - pre_biker_x - BIKER_SPEED).abs() < 0.01);
                        let rel = p.player.x_game - b.x;
                        let virtual_x = start_x - gap + (tick + 1) as f32 * BIKER_SPEED;
                        let ctrl_rel = cp.player.x_game - virtual_x;
                        let probe_x = b.x + 50.0 * b.dir + p.dx;
                        let probe_y = b.y - 40.0;
                        let shadow = raster_hit(&frames.frames[p.frame], p.player.x_game,
                            p.player.y_game, p.player.dir, probe_x, probe_y);
                        let damage = pre_health - game.health;
                        assert!(!p.player.is_attacking);
                        assert!(damage == 0 || damage == b.strength as i32);
                        if p.player.is_invincible { assert_eq!(damage, 0); }
                        if tick == 0 {
                            assert!(rel.abs() > 45.0);
                            assert_eq!(damage, 0, "PT02 delayed contact at tick zero");
                        }
                        if damage > 0 { first_native.get_or_insert(tick); }
                        if shadow {
                            first_shadow.get_or_insert(tick);
                            if !p.player.is_invincible { first_eligible_shadow.get_or_insert(tick); }
                        }
                        if rel.abs() <= 45.0 { first_window.get_or_insert(tick); }
                        if ctrl_rel.abs() <= 45.0 { first_control_window.get_or_insert(tick); }
                        if cp.player.y_game < start_y - 10.0 && control.player.jumping
                            && !control.player.on_ground {
                            first_control_airborne.get_or_insert(tick);
                        }
                        if rel < -0.001 { strict_cross.get_or_insert(tick); }
                        if rel.abs() <= 0.001 { equal_center.get_or_insert(tick); }
                        if ctrl_rel < -0.001 { control_cross.get_or_insert(tick); }
                        if pre_px > pre_biker_x && p.player.x_game <= pre_biker_x {
                            old_center.get_or_insert(tick);
                        }
                        println!("PT02_DELAY_PHASE dir={} scenario={} gap={} invincible={} tick={} player_pre_x={:.2} player=({:.2},{:.2}) player_dir={} phase_state={:?} frame={} requested_dx={:.2} attacking={} hurt_gate={} biker_pre_x={:.2} biker_post=({:.2},{:.2}) rel={:.2} probe=({:.2},{:.2}) vertical_probe_delta={:.2} shadow={} damage={} health={} post_state={:?} control=({:.2},{:.2}) control_frame={} control_dx={:.2} control_airborne={} control_rel={:.2}",
                            dir, scenario, gap, invincible, tick, pre_px, p.player.x_game,
                            p.player.y_game, p.player.dir, p.player.state_name, p.frame, p.dx,
                            p.player.is_attacking, p.player.is_invincible, pre_biker_x, b.x, b.y,
                            rel, probe_x, probe_y, probe_y - p.player.y_game, shadow, damage,
                            game.health, game.player.state, cp.player.x_game, cp.player.y_game,
                            cp.frame, cp.dx, control.player.jumping && !control.player.on_ground, ctrl_rel);
                    }
                    let cw = first_control_window.expect("PT02 delayed control never entered horizontal range");
                    assert!(cw > 0);
                    assert!(control_cross.is_some(), "PT02 delayed control failed strict crossing");
                    if scenario == "jump" {
                        assert!(first_control_airborne.expect("PT02 delayed control never rose") < cw,
                            "PT02 delayed jump must rise before horizontal contact window");
                    }
                    if scenario == "run" {
                        assert!((control.player.x + control.level_origin_x() - start_x)
                            * dir as f32 > 15.0);
                    }
                    assert!(game.health == 100 || game.health == 90);
                    if invincible { assert_eq!(game.health, 100); }
                    println!("PT02_DELAY_SUMMARY dir={} scenario={} gap={} invincible={} fixture_x={:.2} fixture_floor={:.2} ticks={} first_native={:?} first_shadow={:?} first_eligible_shadow={:?} first_window={:?} first_control_window={:?} first_control_airborne={:?} strict_cross={:?} equal_center={:?} old_center={:?} control_cross={:?} health={} travel={:.2} control_travel={:.2}",
                        dir, scenario, gap, invincible, f.1, f.2, ticks, first_native, first_shadow,
                        first_eligible_shadow, first_window, first_control_window, first_control_airborne,
                        strict_cross, equal_center, old_center, control_cross, game.health,
                        game.player.x + game.level_origin_x() - start_x,
                        control.player.x + control.level_origin_x() - start_x);
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 24);
}


// PT03: measure native repeated single-goon damage, not an original
// Flash cadence oracle. Real masks, authored goon, real Game::tick and
// matched no-input invincibility controls. Keep previous traces untouched.
fn pt03_damage_cadence(frames: &SpriteSet) {
    let mut cases = 0;
    for stage in [StageId::Level1B, StageId::Level2A] {
        let ground = CollisionMask::for_stage(stage);
        let f = fixture(stage, &ground);
        for dir in [-1, 1] {
            for initial in [GoonState::Stand, GoonState::Attack] {
                for invincible in [false, true] {
                    let mut game = setup(stage, f, dir, "stand", initial, false);
                    game.player.x = f.1 - dir as f32 * 50.0;
                    game.player_invincible_ticks = if invincible { 200 } else { 0 };
                    game.pickups.fill(true);
                    game.labs_health_collected = true;
                    game.shots.clear();
                    let mut input = InputState::default();
                    let mut damage_ticks = Vec::<usize>::new();
                    let mut attacks = 0;
                    let strength = game.bank_goons.as_ref().unwrap().goons[f.0].strength;
                    assert_eq!(strength, if stage == StageId::Level1B { 5 } else { 10 });
                    for tick in 0..96usize {
                        let e = &game.bank_goons.as_ref().unwrap().goons[f.0];
                        let (before_state, before_frame, before_counter) = (e.state, e.frame, e.attack_count);
                        let pre_health = game.health;
                        let pre_invincible = game.player_invincible_ticks;
                        CAPTURE.with(|slot| assert!(slot.replace(Some(Capture::default())).is_none()));
                        game.tick(&mut input, &ground);
                        let capture = CAPTURE.with(|slot| slot.replace(None).unwrap());
                        let p = capture.phase.expect("PT03 fixture did not reach enemy phase");
                        assert_eq!(capture.enemies.len(), 1, "PT03 single authored goon");
                        assert!(game.fadeout_tick.is_none() && game.shots.is_empty());
                        assert_eq!(game.score, 0);
                        let e = &game.bank_goons.as_ref().unwrap().goons[f.0];
                        assert!(e.active && e.health > 0);
                        let damage = pre_health - game.health;
                        assert!(damage == 0 || damage == strength);
                        if invincible || p.player.is_invincible { assert_eq!(damage, 0); }
                        if damage > 0 {
                            if let Some(previous) = damage_ticks.last() {
                                assert!(tick - *previous >= 35, "PT03 damage during native cooldown");
                            }
                            damage_ticks.push(tick);
                            assert_eq!(game.player_invincible_ticks, 35);
                        }
                        if before_state != GoonState::Attack && e.state == GoonState::Attack {
                            attacks += 1;
                        }
                        let probe_x = e.x + 50.0 * e.dir as f32 + p.dx;
                        let shadow = raster_hit(&frames.frames[p.frame], p.player.x_game,
                            p.player.y_game, p.player.dir, probe_x, e.y - 20.0);
                        println!("PT03_CADENCE_PHASE stage={:?} dir={} initial={:?} invincible={} tick={} player=({:.2},{:.2}) frame={} dx={:.2} gate={} inv={}->{} enemy=({:.2},{:.2}) enemy_state={:?}->{:?} child_frame={}->{} counter={:.2}->{:.2} shadow={} damage={} health={}",
                            stage, dir, initial, invincible, tick, p.player.x_game, p.player.y_game,
                            p.frame, p.dx, p.player.is_invincible, pre_invincible,
                            game.player_invincible_ticks, e.x, e.y, before_state, e.state,
                            before_frame, e.frame, before_counter, e.attack_count, shadow, damage, game.health);
                    }
                    assert_eq!(game.health, 100 - strength * damage_ticks.len() as i32);
                    println!("PT03_CADENCE_SUMMARY stage={:?} dir={} initial={:?} invincible={} strength={} attack_entries={} damage_ticks={:?} health={}",
                        stage, dir, initial, invincible, strength, attacks, damage_ticks, game.health);
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(cases, 16);
}

// PT03: isolate the native event-application guard from enemy attack timing.
// Two simultaneous strike-frame goons may enqueue damage from one snapshot;
// Game must recheck invincibility when applying each event.
#[test]
fn pt03_simultaneous_goon_damage_is_not_stacked() {
    for stage in [StageId::Level1B, StageId::Level2A] {
        let ground = CollisionMask::for_stage(stage);
        let f = fixture(stage, &ground);
        for count in [1_usize, 2] {
            for invincible in [false, true] {
                let mut game = setup(stage, f, 1, "stand", GoonState::Attack, false);
                game.player.x = f.1;
                game.player_invincible_ticks = if invincible { 200 } else { 0 };
                game.pickups.fill(true);
                game.labs_health_collected = true;
                game.shots.clear();
                let (px, fy) = (game.player.x + game.level_origin_x(), f.2 + game.level_origin_y());
                let strength = if stage == StageId::Level1B { 5 } else { 10 };
                let squad = game.bank_goons.as_mut().unwrap();
                assert!(squad.goons.len() >= count);
                for (i, enemy) in squad.goons.iter_mut().enumerate() {
                    enemy.active = i < count;
                    enemy.visible = enemy.active;
                    if enemy.active {
                        enemy.x = px + if i == 0 { -40.0 } else { 40.0 };
                        enemy.y = fy;
                        enemy.dir = if i == 0 { 1 } else { -1 };
                        enemy.set_state(GoonState::Attack);
                        enemy.frame = 4;
                        assert_eq!(enemy.strength, strength);
                        assert!(enemy.health > 0);
                    }
                }
                let mut input = InputState::default();
                CAPTURE.with(|slot| assert!(slot.replace(Some(Capture::default())).is_none()));
                game.tick(&mut input, &ground);
                let capture = CAPTURE.with(|slot| slot.replace(None).unwrap());
                let phase = capture.phase.expect("PT03 simultaneous fixture reached combat");
                assert_eq!(capture.enemies.len(), count);
                assert_eq!(phase.player.is_invincible, invincible);
                assert!(!phase.player.is_attacking);
                assert!(capture.enemies.iter().all(|e| e.was_active && e.before_state == GoonState::Attack));
                for enemy in game.bank_goons.as_ref().unwrap().goons.iter().take(count) {
                    assert_eq!(enemy.frame, 5);
                    assert!((enemy.x - phase.player.x_game).abs() <= 82.0);
                    assert!(phase.player.y_game >= enemy.y - 140.0 && phase.player.y_game <= enemy.y + 40.0);
                }
                assert_eq!(game.health, if invincible { 100 } else { 100 - strength },
                    "simultaneous contacts must not stack damage in one game tick");
                assert_eq!(game.player_invincible_ticks, if invincible { 199 } else { 35 });
                assert!(game.fadeout_tick.is_none());
                println!("PT03_SIMULTANEOUS stage={stage:?} count={count} invincible={invincible} health={} cooldown={}",
                    game.health, game.player_invincible_ticks);
            }
        }
    }
}

// PT09 compares source-authored enemy families under matched native inputs
// and RNG seeds. Terrain and authored placement remain stage-specific;
// these measurements are not original Flash playback or a difficulty target.
#[test]
fn pt09_goon_aggression_comparison() {
    let mut cases = 0;
    for (stage, idx, expected_hp, expected_strength, expected_speed) in [
        (StageId::Level1B, 1usize, 32, 5, 9.0f32),
        (StageId::Level1B, 0usize, 32, 5, 9.0f32),
        (StageId::Level2A, 0usize, 70, 10, 6.0f32),
    ] {
        let ground = CollisionMask::for_stage(stage);
        let mut authored = Game::new();
        authored.start_stage(stage);
        let (ox, oy) = (authored.level_origin_x(), authored.level_origin_y());
        let e = &authored.bank_goons.as_ref().unwrap().goons[idx];
        assert_eq!((e.health, e.strength, e.speed), (expected_hp, expected_strength, expected_speed));
        let x = e.x - ox;
        let floor = (-45..=45).find_map(|dy| {
            let floor = (e.y - oy).floor() + dy as f32;
            (-150..=150).step_by(5).all(|dx| {
                let xx = x + dx as f32;
                ground.solid(xx, floor + 3.0)
                    && !ground.solid(xx, floor - 4.0)
                    && !ground.solid(xx, floor - 40.0)
                    && !ground.solid(xx, floor - 75.0)
                    && !ground.solid(xx, floor - 120.0)
            }).then_some(floor)
        }).expect("PT09 authored enemy requires a sampled clear corridor");
        let f = (idx, x, floor);
        for dir in [-1, 1] {
            for distance in [90.0f32, 120.0, 140.0] {
                for initial in [GoonState::Idle, GoonState::Stand] {
                    for seed in [0x1337_BCB1_0000u64, 0x2A00_1365u64] {
                        let mut game = setup(stage, f, dir, "stand", initial, false);
                        game.player.x = x - dir as f32 * distance;
                        game.pickups.fill(true);
                        game.labs_health_collected = true;
                        game.shots.clear();
                        game.bank_goons.as_mut().unwrap().rng = crate::bank_goons::GoonRng::new(seed);
                        let mut input = InputState::default();
                        let mut first_move = None;
                        let mut first_attack = None;
                        let mut attack_entries = 0usize;
                        let mut state_ticks = [0usize; 5]; // Idle, Stand, Walk, Retreat, Attack
                        let mut travel = 0.0f32;
                        let mut min_range = distance;
                        for tick in 0..96usize {
                            let e = &game.bank_goons.as_ref().unwrap().goons[idx];
                            let (before_x, before_state) = (e.x, e.state);
                            game.tick(&mut input, &ground);
                            assert_eq!(game.active_stage(), stage);
                            assert!(game.fadeout_tick.is_none());
                            assert_eq!(game.health, 100, "PT09 invincibility isolates aggression from damage/stun");
                            let e = &game.bank_goons.as_ref().unwrap().goons[idx];
                            assert!(e.active && e.health == expected_hp);
                            let step = (e.x - before_x).abs();
                            travel += step;
                            if step > 0.01 && first_move.is_none() { first_move = Some(tick); }
                            if before_state != GoonState::Attack && e.state == GoonState::Attack {
                                attack_entries += 1;
                                if first_attack.is_none() { first_attack = Some(tick); }
                            }
                            min_range = min_range.min((e.x - (game.player.x + ox)).abs());
                            match e.state {
                                GoonState::Idle => state_ticks[0] += 1,
                                GoonState::Stand => state_ticks[1] += 1,
                                GoonState::Walk => state_ticks[2] += 1,
                                GoonState::Retreat => state_ticks[3] += 1,
                                GoonState::Attack => state_ticks[4] += 1,
                                _ => {}
                            }
                        }
                        let e = &game.bank_goons.as_ref().unwrap().goons[idx];
                        println!("PT09_AGGRESSION stage={:?} idx={} name={} family={:?} dir={} distance={} initial={:?} seed={:016x} speed={} strength={} first_move={:?} first_attack={:?} attack_entries={} state_ticks={:?} travel={:.2} min_range={:.2}",
                            stage, idx, e.name, e.family, dir, distance, initial, seed, e.speed,
                            e.strength, first_move, first_attack, attack_entries, state_ticks, travel, min_range);
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 72);
}
