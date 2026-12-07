//! PT07: opt-in local-only Level2B fixed-step snapshots. No gameplay writes.
use crate::game::{AppScreen, Game, LabsElevatorState, PlayerState};
use crate::stage::StageId;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};

const HEADER: &str = "session_step\tgame_tick\tphase\treason\tstage\tlift_index\tlift_name\tlift_x\tlift_y\tlimit_y\tlift_dy\tactive\tmoving\toverlap\tplayer_x\tplayer_y\tplayer_dx\tplayer_dy\tplayer_state\tjumping\ton_ground\ton_platform\tplatform_index\tcamera_x\tcamera_y\tclock_secs\toverlay_frame";
const MAX_ROWS: usize = 120_000;

#[derive(Clone, Copy)]
struct LiftRow {
    name: &'static str,
    x: f32,
    limit: i32,
    motor: LabsElevatorState,
    overlap: bool,
}

/// Samples a fixed-tick boundary, not the elevatorLogic callback itself.
/// Overlap is recalculated at this sampled pose.
pub(crate) struct Snapshot {
    tick: u64,
    player_x: f32,
    player_y: f32,
    player_dx: f32,
    player_dy: f32,
    player_state: PlayerState,
    jumping: bool,
    on_ground: bool,
    on_platform: bool,
    platform_index: Option<usize>,
    camera_x: f32,
    camera_y: f32,
    clock_secs: u16,
    overlay_frame: usize,
    lifts: [LiftRow; 3],
}

impl Snapshot {
    pub(crate) fn capture(game: &Game) -> Option<Self> {
        if game.active_stage() != StageId::Level2B || game.screen != AppScreen::Playing {
            return None;
        }
        let placements = game.active_stage().labs_elevators();
        if placements.len() != 3 || game.labs_elevators.len() != 3 {
            return None;
        }
        let player_x = game.player.x + game.level_origin_x();
        let player_y = game.player.y + game.level_origin_y();
        let (on_platform, platform_index) = game.qa_platform_state();
        Some(Self {
            tick: game.ticks, player_x, player_y,
            player_dx: game.player.dx, player_dy: game.player.dy,
            player_state: game.player.state, jumping: game.player.jumping,
            on_ground: game.player.on_ground, on_platform, platform_index,
            camera_x: game.camera_x, camera_y: game.camera_y,
            clock_secs: game.clock_secs, overlay_frame: game.overlay_frame,
            lifts: std::array::from_fn(|i| {
                let placement = placements[i];
                let motor = game.labs_elevators[i];
                LiftRow {
                    name: placement.name, x: placement.x, limit: placement.limit_y,
                    motor, overlap: placement.hits_player_at(motor.y, player_x, player_y),
                }
            }),
        })
    }

    fn near_lift(&self) -> bool {
        self.lifts.iter().any(|row|
            (self.player_x - row.x).abs() <= 400.0
                && (self.player_y - row.motor.y).abs() <= 320.0)
    }

    fn changed(&self, other: &Self) -> bool {
        self.on_platform != other.on_platform
            || self.platform_index != other.platform_index
            || self.lifts.iter().zip(other.lifts.iter()).any(|(a, b)|
                a.motor.active != b.motor.active || a.motor.moving != b.motor.moving
                    || a.motor.dy != b.motor.dy || a.overlap != b.overlap)
    }
}

pub(crate) struct LiftTrace<W: Write> {
    writer: W,
    step: u64,
    rows: usize,
    capped: bool,
    in_level: bool,
}

impl LiftTrace<File> {
    /// Explicit path; create-new refuses to destroy any existing file.
    pub(crate) fn from_env() -> Option<Self> {
        let path = std::env::var_os("BCB_LIFT_QA_LOG")?;
        let file = OpenOptions::new().write(true).create_new(true).open(path).ok()?;
        Self::new(file).ok()
    }
}

impl<W: Write> LiftTrace<W> {
    fn new(mut writer: W) -> io::Result<Self> {
        writeln!(writer, "{HEADER}")?;
        writer.flush()?;
        Ok(Self { writer, step: 0, rows: 0, capped: false, in_level: false })
    }

    pub(crate) fn record(&mut self, before: Option<Snapshot>, after: Option<Snapshot>) -> io::Result<()> {
        self.step = self.step.saturating_add(1);
        if self.capped { return Ok(()); }
        let entered = !self.in_level && (before.is_some() || after.is_some());
        let exited = before.is_some() && after.is_none();
        self.in_level = after.is_some();
        if before.is_none() && after.is_none() { return Ok(()); }
        let changed = match (&before, &after) {
            (Some(a), Some(b)) => a.changed(b),
            _ => true,
        };
        let near = before.as_ref().is_some_and(Snapshot::near_lift)
            || after.as_ref().is_some_and(Snapshot::near_lift);
        let reason = if entered { "enter" } else if exited { "exit" }
            else if changed { "change" } else if near { "near" }
            else if self.step % 25 == 0 { "periodic" } else { return Ok(()); };
        let needed = (before.is_some() as usize + after.is_some() as usize) * 3;
        if self.rows + needed > MAX_ROWS {
            self.capped = true;
            writeln!(self.writer, "# row_limit_reached")?;
            return self.writer.flush();
        }
        if let Some(snapshot) = before { self.write_snapshot("pre_tick", reason, &snapshot)?; }
        if let Some(snapshot) = after { self.write_snapshot("post_tick", reason, &snapshot)?; }
        self.writer.flush()
    }

    fn write_snapshot(&mut self, phase: &str, reason: &str, s: &Snapshot) -> io::Result<()> {
        let platform = s.platform_index.map_or(-1, |i| i as i32);
        for (idx, row) in s.lifts.iter().enumerate() {
            writeln!(self.writer,
                "{}\t{}\t{}\t{}\tLevel2B\t{}\t{}\t{:.3}\t{:.3}\t{}\t{:.3}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:?}\t{}\t{}\t{}\t{}\t{:.3}\t{:.3}\t{}\t{}",
                self.step, s.tick, phase, reason, idx, row.name,
                row.x, row.motor.y, row.limit, row.motor.dy, row.motor.active, row.motor.moving,
                row.overlap, s.player_x, s.player_y, s.player_dx, s.player_dy,
                s.player_state, s.jumping, s.on_ground, s.on_platform, platform,
                s.camera_x, s.camera_y, s.clock_secs, s.overlay_frame)?;
            self.rows += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collision::CollisionMask;
    use crate::game::InputState;
    use crate::stage::labs2b;

    fn step(trace: &mut LiftTrace<Vec<u8>>, game: &mut Game, input: &mut InputState, ground: &CollisionMask) {
        let before = Snapshot::capture(game);
        game.tick(input, ground);
        trace.record(before, Snapshot::capture(game)).unwrap();
    }

    #[test]
    fn pt07_lift_trace_natural_boarding_and_terminal_stop() {
        let mut trace = LiftTrace::new(Vec::new()).unwrap();
        let mut game = Game::new();
        let mut input = InputState::default();
        let ground = CollisionMask::for_stage(StageId::Level2B);
        assert!(Snapshot::capture(&game).is_none());
        trace.record(None, None).unwrap();
        assert_eq!(trace.rows, 0);

        game.start_stage(StageId::Level2B);
        game.screen = AppScreen::Playing;
        let elev = labs2b::ELEVATORS[2];
        game.player.x = elev.x - game.level_origin_x();
        game.player.y = elev.y - 120.0 - 75.0 - game.level_origin_y();
        game.player.dy = 0.0;
        game.player.jumping = false;
        game.player.on_ground = false;
        for _ in 0..25 {
            step(&mut trace, &mut game, &mut input, &ground);
            if game.labs_elevators[2].moving { break; }
        }
        assert!(game.labs_elevators[2].moving);
        assert_eq!(game.active_platform_idx(), Some(2));
        let mounted_y = game.labs_elevators[2].y;
        for _ in 0..10 { step(&mut trace, &mut game, &mut input, &ground); }
        assert!(game.labs_elevators[2].y < mounted_y - 95.0);
        // Exercise the real terminal callback from near its authored limit;
        // this deliberately does not claim a complete natural route.
        let limit = elev.limit_y as f32;
        game.labs_elevators[2].y = limit + 12.0;
        game.player.x = elev.x - game.level_origin_x();
        game.player.y = limit + 12.0 - 75.0 - 40.0 - game.level_origin_y();
        game.player.jumping = false;
        for _ in 0..3 {
            step(&mut trace, &mut game, &mut input, &ground);
            if !game.labs_elevators[2].active { break; }
        }
        assert_eq!(game.labs_elevators[2].y, limit);
        assert!(!game.labs_elevators[2].active);
        assert!(!game.labs_elevators[2].moving);
        assert_eq!(game.labs_elevators[2].dy, 0.0);
        let output = String::from_utf8(trace.writer).unwrap();
        let lines: Vec<_> = output.lines().collect();
        assert_eq!(lines[0], HEADER);
        let columns = HEADER.split('\t').count();
        let rows: Vec<Vec<&str>> = lines[1..].iter().map(|line| line.split('\t').collect()).collect();
        let limit_text = format!("{limit:.3}");
        assert!(rows.iter().all(|row| row.len() == columns && row[4] == "Level2B"));
        assert!(rows.iter().any(|r| r[5] == "2" && r[2] == "pre_tick" && r[11] == "true" && r[12] == "false"));
        assert!(rows.iter().any(|r| r[5] == "2" && r[2] == "post_tick" && r[11] == "true" && r[12] == "true" && r[22] == "2"));
        assert!(rows.iter().any(|r| r[5] == "2" && r[2] == "post_tick" && r[11] == "false" && r[12] == "false" && r[8] == limit_text.as_str() && r[10] == "0.000"));
        for row in rows.iter().filter(|r| r[5] == "2" && (r[3] == "enter" || r[3] == "change")) {
            println!("PT07_LIFT_TRACE {}", row.join("\t"));
        }
    }

    #[test]
    fn pt07_lift_trace_bounded_local_sampling() {
        let mut trace = LiftTrace::new(Vec::new()).unwrap();
        let mut game = Game::new();
        game.start_stage(StageId::Level2B);
        game.screen = AppScreen::Playing;
        game.player.x = -100_000.0;
        game.player.y = -100_000.0;
        trace.record(Snapshot::capture(&game), Snapshot::capture(&game)).unwrap();
        assert_eq!(trace.rows, 6);
        for _ in 0..23 {
            trace.record(Snapshot::capture(&game), Snapshot::capture(&game)).unwrap();
        }
        assert_eq!(trace.rows, 6);
        trace.record(Snapshot::capture(&game), Snapshot::capture(&game)).unwrap();
        assert_eq!(trace.rows, 12);
        trace.rows = MAX_ROWS - 1;
        trace.step = 49;
        trace.record(Snapshot::capture(&game), Snapshot::capture(&game)).unwrap();
        assert!(trace.capped);
        assert_eq!(trace.rows, MAX_ROWS - 1);
        trace.record(Snapshot::capture(&game), Snapshot::capture(&game)).unwrap();
        assert_eq!(String::from_utf8(trace.writer).unwrap().matches("# row_limit_reached").count(), 1);
    }
}
