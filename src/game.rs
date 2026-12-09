use crate::bank_biker::{BankBiker, BikerEvent, BikerSound};
use crate::bank_goons::{BankGoonSquad, GoonCombatEvent, GoonCombatSound, GoonRng, PlayerCombatContext};
use crate::collision::CollisionMask;
use crate::labs_bird::{BirdEvent, LabsEagle};
use crate::penguin::{
    PenguinBoss, PenguinCombatEvent, PenguinPlayerContext, PenguinPlayerHurtKind, PenguinRng,
    PenguinSound, PenguinState, LEVEL1C_PICKUP_POINTS,
};
use crate::stage::{labs2a, LabsCameraMode, LabsTriggerPlacement, PendingStageEntry, RootProgress, StageId, StoryCard};

pub const LOGICAL_W:usize=600;
pub const LOGICAL_H:usize=400;
pub const FIXED_STEP:f32=1.0/25.0;
/// User-authorized development playtest allowance (2026-11-26); original AVM1 starts at 80:99.
/// Restore source timing and the authored tutorial together before claiming original timing parity.
pub const LEVEL2B_PLAYTEST_CLOCK_SECONDS:u16=600;

pub const VK_LEFT:usize=37; pub const VK_UP:usize=38; pub const VK_RIGHT:usize=39; pub const VK_DOWN:usize=40;
pub const VK_SPACE:usize=32; pub const VK_ENTER:usize=13; pub const VK_ESCAPE:usize=27; pub const VK_I:usize=73;
pub const VK_A:usize=65; pub const VK_D:usize=68; pub const VK_S:usize=83;

const PLAYER_W:f32=50.0;
const PLAYER_H:f32=75.0;
const CEILING_HEIGHT:f32=50.0;
const PLAYER_SPEED:f32=19.0;
const INITIAL_WALK_SLOWDOWN:f32=6.0;
const JUMP_VELOCITY:f32=-42.0;
const GLOBAL_GRAVITY:f32=5.0;
const GLIDE_GRAVITY:f32=1.0;

pub const LEVEL_X:f32=2467.65;
pub const LEVEL_Y:f32=239.25;
const GAME_ROOT_X:f32=26.1;
const GAME_ROOT_Y:f32=15.95;
const BG_INITIAL_Y:f32=-13.1;
#[allow(dead_code)]
const CAM_HEIGHT:f32=150.0;
#[allow(dead_code)]
const CAM_JUMP:f32=1.25;
#[allow(dead_code)]
const CAM_MIN:f32=-1350.0;
#[allow(dead_code)]
const CAM_MAX:f32=7650.0;
const CAM_OFFSET:f32=0.0;

pub const PICKUPS:[(f32,f32);7]=[
    (-803.05,19.85),(873.3,-9.0),(1682.9,73.45),(2546.5,62.35),
    (3396.0,112.3),(4448.1,133.4),(5534.95,162.25)
];

pub const LEVEL1B_PICKUPS:[(f32,f32);4]=[
    (-2068.1,138.5),(-1026.6,187.3),(-234.35,197.9),(732.15,182.45)
];

const CHECKPOINT_1B_01:CheckpointRect=CheckpointRect{min_x:98.152,min_y:102.475,max_x:364.689,max_y:398.098};
const CHECKPOINT_1B_02:CheckpointRect=CheckpointRect{min_x:364.689,min_y:110.725,max_x:969.362,max_y:406.348};
const CHECKPOINT_1B_03:CheckpointRect=CheckpointRect{min_x:-8243.564,min_y:124.725,max_x:-6683.608,max_y:420.348};

const OVERLAY_GO_LEFT:usize=10;
const OVERLAY_FIGHT_BTNS:usize=75;

#[derive(Copy,Clone)]
struct CheckpointRect{min_x:f32,min_y:f32,max_x:f32,max_y:f32}
impl CheckpointRect{
    fn hits_player(self,x:f32,y:f32)->bool{
        let p_min_x=x-PLAYER_W*0.5;
        let p_max_x=x+PLAYER_W*0.5;
        let p_min_y=y;
        let p_max_y=y+PLAYER_H;
        p_max_x>=self.min_x&&p_min_x<=self.max_x&&p_max_y>=self.min_y&&p_min_y<=self.max_y
    }
}

// Exact world-space bounds of the original symbol-153 checkpoint instances.
// They are gameplay controls only and are intentionally excluded from scenery.
const CP_WRONG:CheckpointRect=CheckpointRect{min_x:-1551.231,min_y:-35.775,max_x:-1389.000,max_y:259.848};
const CP_GLIDE1:CheckpointRect=CheckpointRect{min_x:3603.937,min_y:-51.791,max_x:3863.156,max_y:341.848};
const CP_NEXT:CheckpointRect=CheckpointRect{min_x:7556.890,min_y:484.575,max_x:11288.258,max_y:780.198};
const CP_GLIDE3:CheckpointRect=CheckpointRect{min_x:6818.906,min_y:-22.791,max_x:7120.649,max_y:370.848};
const CP_JUMP1:CheckpointRect=CheckpointRect{min_x:-611.231,min_y:-133.575,max_x:-449.000,max_y:162.048};
const CP_JUMP2:CheckpointRect=CheckpointRect{min_x:527.019,min_y:-133.575,max_x:689.250,max_y:162.048};
const CP_WALK:CheckpointRect=CheckpointRect{min_x:128.644,min_y:-129.575,max_x:401.112,max_y:166.048};

// Exact bounds of level-local pit symbol 149 after its original placement
// matrix (sx=2.1762237549, sy=5.7515563965, tx=-392.1, ty=1025.6).
const PIT_1A:CheckpointRect=CheckpointRect{
    min_x:-5246.276,min_y:450.444,max_x:4461.967,max_y:1601.043
};

// Original overlay (symbol 737) label starts, converted to zero-based frames.
const OVERLAY_BLANK:usize=0;
const OVERLAY_GO_RIGHT:usize=1;
const OVERLAY_JUMP:usize=20;
const OVERLAY_WRONGWAY:usize=30;
const OVERLAY_GLIDE_DOWN:usize=39;
const OVERLAY_WALK:usize=58;
const OVERLAY_FIND_LAB:usize=66;
const OVERLAY_ESCAPE_LAB:usize=84;
const OVERLAY_USE_SHAFT:usize=93;
const OVERLAY_TO_STREET:usize=140;
const ESCAPE_CARD_TERMINAL_FRAME:u16=224;
const TV_CARD_AUTO_FADE_FRAME:u16=151;
const TV_CARD_TERMINAL_FRAME:u16=184;
const KABUKI_CARD_AUTO_FADE_FRAME:u16=159;
const KABUKI_CARD_TERMINAL_FRAME:u16=165;
const ESCAPE_CARD_SOUND_ID:u16=130;

#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub enum AppScreen{Title,Instructions,Intro,Playing,EscapeCard,TvCard,KabukiCard}

#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub enum AudioEvent{
    IntroStart,
    IntroStop,
    StageTrack(StageId),
    MusicStart,
    MusicStop,
    Jump,
    Item,
    DoorOpen,
    Swish,
    Punch,
    Punch2,
    Bam,
    Explode,
    Metal,
}

/// Runtime state of a single Labs sliding door (`#1325`/`#1324`), matching AVM1
/// 0-based timeline frames `0..=19` (`Stop()` at `0` closed & `9` open; sound `#1323` on `1`).
#[derive(Copy,Clone,Debug,PartialEq,Eq,Default)]
pub struct LabsDoorState {
    pub frame: u8,
    pub playing: bool,
}

/// Runtime state of a single Labs elevator (`#1328`/`#1330`), matching AVM1 `_global.elevatorLogic`.
#[derive(Copy,Clone,Debug,PartialEq)]
pub struct LabsElevatorState {
    pub y: f32,
    pub dy: f32,
    pub moving: bool,
    pub active: bool,
}

#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub enum PlayerState{
    Stand,Walk,Run,Jump,Fall,Glide,Land,Duck,Up,
    Punch,HighPunch,LowPunch,JumpPunch,
    Kick,HighKick,LowKick,JumpKick,
    Batarang,DuckBatarang,JumpBatarang,
    GrapplingUp,Grappling,CapeSpin,Hurt2,Hurt,Electro,Die,
}
impl PlayerState{
    pub fn range(self)->(usize,usize){match self{
        // These are the true child-movie timelines under outer Batman sprite
        // 691, not the outer label spans. Total native player frames = 279.
        Self::Stand=>(0,9),Self::Walk=>(9,21),Self::Run=>(21,31),
        Self::Jump=>(31,35),Self::Fall=>(35,40),Self::Glide=>(40,42),
        Self::Land=>(42,44),Self::Duck=>(44,49),Self::Up=>(49,51),
        Self::Punch=>(51,62),Self::HighPunch=>(62,73),Self::LowPunch=>(73,82),
        Self::JumpPunch=>(82,91),Self::Kick=>(91,99),Self::HighKick=>(99,107),
        Self::LowKick=>(107,122),Self::JumpKick=>(122,132),
        Self::Batarang=>(132,141),Self::DuckBatarang=>(141,153),Self::JumpBatarang=>(153,160),
        Self::GrapplingUp=>(160,170),Self::Grappling=>(170,198),Self::CapeSpin=>(198,207),
        Self::Hurt2=>(207,224),Self::Hurt=>(224,235),Self::Electro=>(235,256),Self::Die=>(256,279),
    }}

    fn loops(self)->bool{matches!(self,Self::Stand|Self::Walk|Self::Run)}

    fn timeline_completion(self)->Option<PlayerState>{match self{
        // Recovered from DoAction blocks at the final frames of the child clips.
        Self::Land=>Some(Self::Run),
        Self::Punch|Self::HighPunch|Self::Kick|Self::HighKick|
        Self::Batarang|Self::CapeSpin|Self::Hurt2|Self::Hurt|Self::Electro=>Some(Self::Stand),
        Self::LowPunch|Self::LowKick|Self::DuckBatarang=>Some(Self::Duck),
        Self::JumpPunch|Self::JumpKick|Self::JumpBatarang=>Some(Self::Fall),
        _=>None,
    }}

    fn display_tick(self,tick:u16)->usize{
        let(s,e)=self.range();
        let count=e-s;
        if self.loops(){
            s+tick as usize%count
        }else if self==Self::Grappling{
            // The original grappling child explicitly Stop()s on local frame 10
            // until swing logic advances it.
            s+(tick as usize).min(10)
        }else{
            s+(tick as usize).min(count-1)
        }
    }

    fn melee_ground_lock(self)->bool{
        matches!(self,Self::Punch|Self::LowPunch|Self::HighPunch|Self::Kick|Self::LowKick|Self::HighKick)
    }
    fn airborne_attack(self)->bool{
        matches!(self,Self::JumpPunch|Self::JumpKick|Self::JumpBatarang)
    }
    fn is_stunned_or_dead(self)->bool{
        matches!(self,Self::Hurt|Self::Hurt2|Self::Electro|Self::Die)
    }
    fn blocks_new_attack(self)->bool{
        matches!(
            self,
            Self::Batarang
                | Self::JumpBatarang
                | Self::DuckBatarang
                | Self::CapeSpin
                | Self::Grappling
                | Self::Glide
                | Self::Hurt
                | Self::Hurt2
                | Self::Electro
                | Self::Die
        )
    }
}

#[derive(Clone)]
pub struct InputState{held:[bool;256],pressed:[bool;256]}
impl Default for InputState{fn default()->Self{Self{held:[false;256],pressed:[false;256]}}}
impl InputState{
    pub fn set(&mut self,key:usize,down:bool){
        if key>=256{return;}
        if down&&!self.held[key]{self.pressed[key]=true;}
        self.held[key]=down;
    }
    pub fn held(&self,key:usize)->bool{key<256&&self.held[key]}
    pub fn pressed(&self,key:usize)->bool{key<256&&self.pressed[key]}
    pub fn clear_pressed(&mut self){self.pressed.fill(false)}
    pub fn release_all(&mut self){self.held.fill(false);self.pressed.fill(false)}
}

pub struct Player{
    pub x:f32,pub y:f32,
    pub dx:f32,pub dy:f32,
    pub dir:i32,
    pub state:PlayerState,
    pub state_tick:u16,
    pub jumping:bool,
    pub on_ground:bool,
    walk_count:u16,
    walk_slowdown:f32,
    run_left:i16,
    run_right:i16,
}

pub struct Shot{pub prev_x:f32,pub x:f32,pub y:f32,pub dir:i32}
impl Shot{
    #[inline]
    pub const fn new(x:f32,y:f32,dir:i32)->Self{Self{prev_x:x,x,y,dir}}
}

pub struct Game{
    // B04: real runtime remains 1A; the next scene is only a pending intent.
    stage:StageId,
    pending_stage_entry:Option<PendingStageEntry>,
    pub screen:AppScreen,
    /// Original root frame 18 intro sequence, 0-based at 25 fps.
    pub intro_tick:u16,
    /// The 41 original frames of Flash fadeout sprite #34, started by SKIP.
    pub intro_fadeout_tick:Option<u16>,
    intro_sound_stopped:bool,
    pub player:Player,
    pub camera_x:f32,pub camera_y:f32,
    pub background_x:f32,pub background_y:f32,
    labs_camera_mode:LabsCameraMode,
    cam_height:f32,
    on_platform:bool,
    current_platform_x:f32,
    current_platform_idx:Option<usize>,
    gravity:f32,
    pub batarangs:i32,
    pub score:i32,
    pub lives:i32,
    pub health:i32,
    pub player_invincible_ticks:u8,
    pub player_attacking:bool,
    pub overlay_frame:usize,
    overlay_playing:bool,
    overlay_active_start:Option<usize>,
    overlay_hold_ticks:u16,
    level1b_fight_prompt_shown:bool,
    level2a_find_lab_shown:bool,
    walk_checkpoint_started_tick:Option<u64>,
    pub hit_count:u32,
    combo_ticks:u16,
    pub level1a_exit_reached:bool,
    pub fadeout_tick:Option<u16>,
    pub level1a_complete:bool,
    pub level1b_exit_reached:bool,
    pub level1b_complete:bool,
    pub level1c_exit_reached:bool,
    pub level1c_complete:bool,
    /// Original root frame 22 (`card:escape`) story sequence (`0..=224` at 25 fps).
    pub escape_card_tick:u16,
    /// Original 41-frame fadeout sprite `#34` started from `#1267` terminal frame or SKIP `#1268`.
    pub escape_card_fadeout_tick:Option<u16>,
    escape_card_sound_stopped:bool,
    pub escape_card_complete:bool,
    pub level2a_exit_reached:bool,
    /// Original root frame 24 (`card:tv`, `#1479`) story sequence (`0..=184` at 25 fps).
    pub tv_card_tick:u16,
    /// Original 41-frame fadeout sprite `#34` started at `#1479` frame `151` or SKIP `#1480`.
    pub tv_card_fadeout_tick:Option<u16>,
    tv_card_sound_stopped:bool,
    pub tv_card_complete:bool,
    pub level2b_exit_reached:bool,
    /// Original root frame 26 (`card:kabuki`, `#1569`) story sequence (`0..=165` active at 25 fps).
    pub kabuki_card_tick:u16,
    /// Original 41-frame fadeout sprite `#34` started at `#1569` frame `159` or SKIP `#1570`.
    pub kabuki_card_fadeout_tick:Option<u16>,
    kabuki_card_sound_stopped:bool,
    pub kabuki_card_complete:bool,
    kabuki_post_complete_ticks:u16,
    pub bank_goons:Option<BankGoonSquad>,
    pub labs_eagles:Vec<LabsEagle>,
    pub labs_bird_rng:GoonRng,
    pub bank_biker:Option<BankBiker>,
    pub penguin_boss:Option<PenguinBoss>,
    penguin_rng:PenguinRng,
    pub pickups:Vec<bool>,
    pub labs_health_collected:bool,
    pub shots:Vec<Shot>,
    pub labs_doors:Vec<LabsDoorState>,
    pub labs_elevators:Vec<LabsElevatorState>,
    /// Development playtest countdown in whole seconds (600 -> 0); u16 prevents overflow above 255.
    pub clock_secs:u16,
    pub clock_millisecs:u8,
    clock_elapsed_ms:u32,
    clock_last_ms:u32,
    pub clock_exploded:bool,
    /// Original `#1495` (`halo`) timeline frame (`0..=19` loop, `21..=29` `"fire"`).
    pub halo_frame:u8,
    pub halo_fire:bool,
    lava_done:bool,
    pub ticks:u64,
    audio_events:Vec<AudioEvent>,
    pit_done:bool,
    respawn_after_fade:bool,
    gameover_after_fade:bool,
}

impl Game{
    pub fn new()->Self{
        Self{
            stage:StageId::Level1A,
            pending_stage_entry:None,
            screen:AppScreen::Title,
            intro_tick:0,
            intro_fadeout_tick:None,
            intro_sound_stopped:false,
            // Runtime collision uses level-local coordinates. The original
            // player transform is game-local, so subtract the level placement.
            player:Player{
                x:284.95-LEVEL_X,y:-661.5-LEVEL_Y,
                dx:0.0,dy:0.0,dir:1,
                state:PlayerState::Fall,state_tick:0,
                jumping:true,on_ground:false,
                walk_count:0,walk_slowdown:INITIAL_WALK_SLOWDOWN,
                run_left:0,run_right:0,
            },
            camera_x:GAME_ROOT_X,camera_y:GAME_ROOT_Y,
            background_x:0.0,background_y:BG_INITIAL_Y,
            labs_camera_mode:LabsCameraMode::CameraLogic2,
            cam_height:CAM_HEIGHT,
            on_platform:false,
            current_platform_x:0.0,
            current_platform_idx:None,
            gravity:GLOBAL_GRAVITY,
            batarangs:0,score:0,lives:5,health:100,player_invincible_ticks:0,player_attacking:false,
            overlay_frame:OVERLAY_BLANK,overlay_playing:false,overlay_active_start:None,overlay_hold_ticks:0,level1b_fight_prompt_shown:false,level2a_find_lab_shown:false,walk_checkpoint_started_tick:None,hit_count:0,combo_ticks:0,level1a_exit_reached:false,fadeout_tick:None,level1a_complete:false,
            level1b_exit_reached:false,level1b_complete:false,
            level1c_exit_reached:false,level1c_complete:false,
            escape_card_tick:0,escape_card_fadeout_tick:None,escape_card_sound_stopped:false,escape_card_complete:false,
            level2a_exit_reached:false,
            tv_card_tick:0,tv_card_fadeout_tick:None,tv_card_sound_stopped:false,tv_card_complete:false,
            level2b_exit_reached:false,
            kabuki_card_tick:0,kabuki_card_fadeout_tick:None,kabuki_card_sound_stopped:false,kabuki_card_complete:false,kabuki_post_complete_ticks:0,
            bank_goons:None,labs_eagles:Vec::new(),labs_bird_rng:GoonRng::new(0x2A00_1393),bank_biker:None,penguin_boss:None,penguin_rng:PenguinRng::new(0x1C00_1250),
            pickups:vec![false;PICKUPS.len()],labs_health_collected:false,shots:Vec::new(),labs_doors:Vec::new(),labs_elevators:Vec::new(),
            clock_secs:LEVEL2B_PLAYTEST_CLOCK_SECONDS,clock_millisecs:99,clock_elapsed_ms:0,clock_last_ms:0,clock_exploded:false,
            halo_frame:0,halo_fire:false,lava_done:false,
            ticks:0,audio_events:Vec::new(),pit_done:false,respawn_after_fade:false,gameover_after_fade:false,
        }
    }

    #[inline]
    pub fn level_origin_x(&self)->f32{
        self.stage.descriptor().level_origin_game_local.x
    }

    #[inline]
    pub fn level_origin_y(&self)->f32{
        self.stage.descriptor().level_origin_game_local.y
    }

    pub fn start_stage(&mut self,stage:StageId){
        self.stage=stage;
        self.pending_stage_entry=None;
        let desc=stage.descriptor();
        let (spawn_x,spawn_y)=desc.player_spawn_level_local();
        self.player.x=spawn_x;
        self.player.y=spawn_y;
        self.player.dir=desc.source_player_direction as i32;
        self.player.dx=0.0;
        self.player.dy=if matches!(stage,StageId::Level2A|StageId::Level2B){3.0}else{0.0};
        self.player.state=PlayerState::Fall;
        self.player.state_tick=0;
        self.player.jumping=true;
        self.player.on_ground=false;
        self.player.walk_count=0;
        self.player.walk_slowdown=INITIAL_WALK_SLOWDOWN;
        self.player.run_left=0;
        self.player.run_right=0;
        self.health=100;
        self.player_invincible_ticks=0;
        self.player_attacking=false;
        self.hit_count=0;
        self.combo_ticks=0;
        self.fadeout_tick=None;
        self.camera_x=GAME_ROOT_X;
        self.camera_y=GAME_ROOT_Y;
        self.background_x=0.0;
        self.background_y=BG_INITIAL_Y;
        self.labs_camera_mode=LabsCameraMode::CameraLogic2;
        self.cam_height=desc.camera.height;
        self.on_platform=false;
        self.current_platform_x=0.0;
        self.overlay_frame=OVERLAY_BLANK;
        self.overlay_playing=false;
        self.overlay_active_start=None;
        self.overlay_hold_ticks=0;
        self.level1b_fight_prompt_shown=false;
        self.level2a_find_lab_shown=false;
        self.walk_checkpoint_started_tick=None;
        self.pit_done=false;
        self.respawn_after_fade=false;
        self.gameover_after_fade=false;
        self.level1a_exit_reached=false;
        self.level1a_complete=false;
        self.level1b_exit_reached=false;
        self.level1b_complete=false;
        self.level1c_exit_reached=false;
        self.level1c_complete=false;
        self.escape_card_complete=false;
        self.level2a_exit_reached=false;
        self.tv_card_complete=false;
        self.level2b_exit_reached=false;
        self.kabuki_card_complete=false;
        self.kabuki_post_complete_ticks=0;
        let pickup_count = match stage {
            StageId::Level1A => PICKUPS.len(),
            StageId::Level1B => LEVEL1B_PICKUPS.len(),
            StageId::Level1C => LEVEL1C_PICKUP_POINTS.len(),
            StageId::Level2A | StageId::Level2B => stage.labs_batarang_pickups().len(),
        };
        self.pickups=vec![false;pickup_count];
        self.labs_health_collected=false;

        match stage{
            StageId::Level1A=>{
                self.bank_goons=None;
                self.bank_biker=None;
                self.penguin_boss=None;
            },
            StageId::Level1B=>{
                self.bank_goons=Some(BankGoonSquad::new());
                self.bank_biker=Some(BankBiker::new());
                self.penguin_boss=None;
            },
            StageId::Level1C=>{
                self.bank_goons=None;
                self.bank_biker=None;
                self.penguin_boss=Some(PenguinBoss::new());
                self.penguin_rng=PenguinRng::new(0x1C00_1250);
            },
            StageId::Level2A=>{
                self.bank_goons=Some(BankGoonSquad::new_labs2a());
                self.bank_biker=None;
                self.penguin_boss=None;
            },
            _=>{
                self.bank_goons=None;
                self.bank_biker=None;
                self.penguin_boss=None;
            }
        }
        self.labs_eagles=if stage==StageId::Level2A{
            vec![LabsEagle::from_labs2a(labs2a::EAGLES[0],false)]
        }else{
            Vec::new()
        };
        self.labs_bird_rng=GoonRng::new(0x2A00_1393);
        self.labs_doors=vec![LabsDoorState::default();stage.labs_doors().len()];
        self.labs_elevators=stage.labs_elevators()
            .iter()
            .map(|e|LabsElevatorState{y:e.y,dy:0.0,moving:false,active:true})
            .collect();
        self.clock_secs=LEVEL2B_PLAYTEST_CLOCK_SECONDS;
        self.clock_millisecs=99;
        self.clock_elapsed_ms=0;
        self.clock_last_ms=0;
        self.clock_exploded=false;
        self.halo_frame=0;
        self.halo_fire=false;
        self.lava_done=false;
        self.current_platform_idx=None;
        self.gravity=GLOBAL_GRAVITY;
        self.update_camera();
    }

    #[cfg_attr(not(test), allow(dead_code))]
    #[inline]
    pub fn labs_camera_mode(&self)->LabsCameraMode{self.labs_camera_mode}

    #[cfg_attr(not(test), allow(dead_code))]
    #[inline]
    pub fn cam_height(&self)->f32{self.cam_height}

    #[cfg_attr(not(test), allow(dead_code))]
    #[inline]
    pub fn set_platform_state(&mut self,on_platform:bool,current_platform_x:f32){
        self.on_platform=on_platform;
        self.current_platform_x=current_platform_x;
    }

    /// The only loaded stage is 1A until its full successor pack is ready.
    pub fn active_stage(&self)->StageId{self.stage}

    /// B04 readonly handoff; does not make Stage1B playable or start its audio.
    pub fn pending_stage_entry(&self)->Option<PendingStageEntry>{self.pending_stage_entry}

    /// Consumes an implemented playable stage handoff (`Level1B`, `Level1C`, `Level2A`, or `Level2B`),
    /// resetting stage actors while preserving carried `RootProgress` and restarting music.
    pub fn consume_pending_stage_entry(&mut self)->Option<StageId>{
        let entry=self.pending_stage_entry?;
        if !matches!(entry.to,StageId::Level1B|StageId::Level1C|StageId::Level2A|StageId::Level2B) {
            return None;
        }
        self.start_stage(entry.to);
        self.score=entry.progress.score;
        self.lives=entry.progress.lives;
        self.batarangs=entry.progress.batarangs;
        self.shots.clear();
        self.ticks=0;
        self.screen=AppScreen::Playing;
        if entry.to != StageId::Level1A {
            self.audio_events.push(AudioEvent::StageTrack(entry.to));
        }
        self.audio_events.push(AudioEvent::MusicStart);
        Some(entry.to)
    }

    pub fn animation_frame(&self)->usize{
        self.player.state.display_tick(self.player.state_tick)
    }

    pub fn take_audio_events(&mut self)->Vec<AudioEvent>{
        std::mem::take(&mut self.audio_events)
    }

    fn enter(&mut self,state:PlayerState){
        if self.player.state!=state{
            self.player.state=state;
            self.player.state_tick=0;
        }
        self.player_attacking = matches!(
            state,
            PlayerState::Punch
                | PlayerState::HighPunch
                | PlayerState::LowPunch
                | PlayerState::JumpPunch
                | PlayerState::Kick
                | PlayerState::HighKick
                | PlayerState::LowKick
                | PlayerState::JumpKick
                | PlayerState::CapeSpin
        );
    }

    fn restart_action(&mut self, state: PlayerState) {
        self.player.state = state;
        self.player.state_tick = 0;
        self.player_attacking = matches!(
            state,
            PlayerState::Punch
                | PlayerState::HighPunch
                | PlayerState::LowPunch
                | PlayerState::JumpPunch
                | PlayerState::Kick
                | PlayerState::HighKick
                | PlayerState::LowKick
                | PlayerState::JumpKick
                | PlayerState::CapeSpin
        );
    }

    fn stop_intro_sound_once(&mut self){
        if !self.intro_sound_stopped {
            self.intro_sound_stopped=true;
            self.audio_events.push(AudioEvent::IntroStop);
        }
    }

    fn advance_intro_story(&mut self){
        if self.intro_tick<179 {
            self.intro_tick+=1;
            // Source sprite #123 frame179 stops its audio independently.
            if self.intro_tick==179 { self.stop_intro_sound_once(); }
        }
    }

    fn begin_level1a(&mut self){
        self.screen=AppScreen::Playing;
        self.intro_tick=0;
        self.intro_fadeout_tick=None;
        self.stop_intro_sound_once();
        self.audio_events.push(AudioEvent::MusicStart);
        // Original level entry has playerJumping=true and snaps the camera.
        self.update_camera();
    }

    /// Developer-only F7 target: use the same level-entry and neutral 25 Hz
    /// simulation as a normal player who enters Level 1A and waits six seconds.
    /// Called only from the Win32 --qa-navigation path; never used by the
    /// original intro / SKIP transition or normal gameplay.
    pub fn prepare_level1a_for_qa(&mut self,ground:&CollisionMask){
        self.begin_level1a();
        let mut neutral=InputState::default();
        for _ in 0..150 {
            self.tick(&mut neutral,ground);
        }
    }

    /// Source button129's release-inside event starts the original fadeout.
    /// No keyboard or mouse path may bypass its 41-frame transition.
    pub fn skip_intro(&mut self)->bool{
        if self.screen!=AppScreen::Intro || self.intro_fadeout_tick.is_some(){return false;}
        self.intro_fadeout_tick=Some(0);
        true
    }

    pub fn active_platform_idx(&self)->Option<usize>{
        if self.on_platform { self.current_platform_idx } else { None }
    }

    /// Raw platform ownership for opt-in fixed-tick QA; never mutates state.
    pub(crate) fn qa_platform_state(&self)->(bool,Option<usize>){
        (self.on_platform,self.current_platform_idx)
    }

    fn story_card_spec(card:StoryCard)->(AppScreen,u16,u16){
        match card {
            StoryCard::Escape=>(AppScreen::EscapeCard,ESCAPE_CARD_TERMINAL_FRAME,ESCAPE_CARD_TERMINAL_FRAME),
            StoryCard::Tv=>(AppScreen::TvCard,TV_CARD_AUTO_FADE_FRAME,TV_CARD_TERMINAL_FRAME),
            StoryCard::Kabuki=>(AppScreen::KabukiCard,KABUKI_CARD_AUTO_FADE_FRAME,KABUKI_CARD_TERMINAL_FRAME),
        }
    }

    fn story_card_slots_mut(&mut self,card:StoryCard)->(&mut u16,&mut Option<u16>,&mut bool,&mut bool){
        match card {
            StoryCard::Escape=>(
                &mut self.escape_card_tick,
                &mut self.escape_card_fadeout_tick,
                &mut self.escape_card_sound_stopped,
                &mut self.escape_card_complete,
            ),
            StoryCard::Tv=>(
                &mut self.tv_card_tick,
                &mut self.tv_card_fadeout_tick,
                &mut self.tv_card_sound_stopped,
                &mut self.tv_card_complete,
            ),
            StoryCard::Kabuki=>(
                &mut self.kabuki_card_tick,
                &mut self.kabuki_card_fadeout_tick,
                &mut self.kabuki_card_sound_stopped,
                &mut self.kabuki_card_complete,
            ),
        }
    }

    fn begin_story_card(&mut self,card:StoryCard){
        let (screen,_,_)=Self::story_card_spec(card);
        self.screen=screen;
        self.fadeout_tick=None;
        match card {
            StoryCard::Escape=>self.level1c_complete=true,
            StoryCard::Tv=>self.level2a_complete_mark(),
            StoryCard::Kabuki=>self.level2b_exit_reached=true,
        }
        let (tick,fadeout_tick,sound_stopped,complete)=self.story_card_slots_mut(card);
        *tick=0;
        *fadeout_tick=None;
        *sound_stopped=false;
        *complete=false;
        // Root frames 22/24 both execute `StartSound 130` (same looping track as frame 18).
        self.audio_events.push(AudioEvent::IntroStart);
    }

    #[inline]
    fn level2a_complete_mark(&mut self){
        self.level2a_exit_reached=true;
    }

    fn skip_story_card(&mut self,card:StoryCard)->bool{
        let (expected_screen,_,_)=Self::story_card_spec(card);
        if self.screen!=expected_screen {
            return false;
        }
        let (_,fadeout_tick,_,complete)=self.story_card_slots_mut(card);
        if fadeout_tick.is_some() || *complete {
            return false;
        }
        *fadeout_tick=Some(0);
        true
    }

    /// Resets the entire campaign state back to a fresh `Title` screen (`Level1A`,
    /// `lives=5`, `health=100`, `score=0`, `batarangs=0`) without leaking prior-stage entities or stats.
    fn reset_to_title_fresh(&mut self,emit_music_stop:bool){
        let mut events=std::mem::take(&mut self.audio_events);
        if emit_music_stop {
            events.push(AudioEvent::MusicStop);
        }
        events.push(AudioEvent::StageTrack(StageId::Level1A));
        let mut fresh=Game::new();
        fresh.audio_events=events;
        *self=fresh;
    }

    /// Returns a finished `KabukiCard` end-of-episode screen cleanly to `Title` on click/input.
    pub fn dismiss_completed_kabuki_card(&mut self)->bool{
        if self.screen!=AppScreen::KabukiCard || !self.kabuki_card_complete {
            return false;
        }
        self.reset_to_title_fresh(false);
        true
    }

    fn tick_story_card(&mut self,card:StoryCard,from_stage:StageId,input:&mut InputState){
        let (_,auto_fade_frame,terminal_frame)=Self::story_card_spec(card);
        let skip_pressed=input.pressed(VK_ENTER)||input.pressed(VK_SPACE)||input.pressed(VK_ESCAPE);
        let mut finished=false;
        let mut stop_sound=false;
        let mut return_to_title=false;
        {
            let (tick,fadeout_tick,sound_stopped,complete)=self.story_card_slots_mut(card);
            if !*complete {
                if let Some(frame)=*fadeout_tick {
                    if *tick<terminal_frame { *tick+=1; }
                    if frame>=40 {
                        *fadeout_tick=Some(40);
                        *complete=true;
                        finished=true;
                        if !*sound_stopped { *sound_stopped=true; stop_sound=true; }
                    }else{
                        let next=frame+1;
                        *fadeout_tick=Some(next);
                        if next==39 && !*sound_stopped {
                            *sound_stopped=true;
                            stop_sound=true;
                        }
                    }
                }else if skip_pressed {
                    *fadeout_tick=Some(0);
                }else{
                    if *tick<terminal_frame { *tick+=1; }
                    if *tick>=auto_fade_frame {
                        *fadeout_tick=Some(0);
                    }
                }
            }else if card==StoryCard::Kabuki {
                return_to_title=true;
            }
        }
        if stop_sound {
            self.audio_events.push(AudioEvent::IntroStop);
        }
        if finished {
            self.pending_stage_entry=PendingStageEntry::after_story_card(
                card,
                from_stage,
                ESCAPE_CARD_SOUND_ID,
                RootProgress{score:self.score,lives:self.lives,batarangs:self.batarangs},
            );
        }else if return_to_title {
            self.kabuki_post_complete_ticks=self.kabuki_post_complete_ticks.saturating_add(1);
            if skip_pressed || self.kabuki_post_complete_ticks>=25 {
                self.reset_to_title_fresh(false);
            }
        }
        input.clear_pressed();
    }

    /// Source button #1268's release-inside event sets `gotoNext="level2a"` and plays fadeout `#34`.
    pub fn skip_escape_card(&mut self)->bool{
        self.skip_story_card(StoryCard::Escape)
    }

    /// Source button #1480's release-inside event sets `gotoNext="level2b"` and plays fadeout `#34`.
    pub fn skip_tv_card(&mut self)->bool{
        self.skip_story_card(StoryCard::Tv)
    }

    /// Source button #1570's release-inside event sets `gotoNext="level3a"` and plays fadeout `#34`.
    pub fn skip_kabuki_card(&mut self)->bool{
        self.skip_story_card(StoryCard::Kabuki)
    }

    fn begin_escape_card(&mut self){
        self.begin_story_card(StoryCard::Escape);
    }

    fn begin_tv_card(&mut self){
        self.begin_story_card(StoryCard::Tv);
    }

    fn begin_kabuki_card(&mut self){
        self.begin_story_card(StoryCard::Kabuki);
    }

    pub fn tick(&mut self,input:&mut InputState,ground:&CollisionMask){
        match self.screen{
            AppScreen::Title=>{
                if input.pressed(VK_I){self.screen=AppScreen::Instructions}
                else if input.pressed(VK_ENTER)||input.pressed(VK_SPACE){
                    self.screen=AppScreen::Intro;
                    self.intro_tick=0;
                    self.intro_fadeout_tick=None;
                    self.intro_sound_stopped=false;
                    // StartSound id 130 is on original SWF root frame 18.
                    self.audio_events.push(AudioEvent::IntroStart);
                }
                input.clear_pressed();
                return
            },
            AppScreen::Instructions=>{
                if input.pressed(VK_ESCAPE){self.screen=AppScreen::Title}
                else if input.pressed(VK_ENTER)||input.pressed(VK_SPACE){
                    self.screen=AppScreen::Intro;
                    self.intro_tick=0;
                    self.intro_fadeout_tick=None;
                    self.intro_sound_stopped=false;
                    // StartSound id 130 is on original SWF root frame 18.
                    self.audio_events.push(AudioEvent::IntroStart);
                }
                input.clear_pressed();
                return
            },
            AppScreen::Intro=>{
                // Root frame18 is stopped; button129 release-inside starts
                // fadeout sprite34. Its frame39 StopSounds precedes the
                // frame40 dispatcher jump to level1a.
                if let Some(frame)=self.intro_fadeout_tick{
                    self.advance_intro_story();
                    if frame>=40 {
                        self.begin_level1a();
                    }else{
                        let next=frame+1;
                        self.intro_fadeout_tick=Some(next);
                        if next==39 { self.stop_intro_sound_once(); }
                    }
                }else if input.pressed(VK_ENTER)||input.pressed(VK_SPACE)||
                         input.pressed(VK_ESCAPE) {
                    let _=self.skip_intro();
                }else{
                    // Source sprite123's final frame is almost entirely black.
                    // Do not trap the user there indefinitely: display the
                    // terminal frame for one tick, then enter Level 1A. This
                    // native auto-completion is a user-requested usability
                    // correction; the original scripted auto-route is not
                    // established by the recovered Stop action alone.
                    let was_at_end=self.intro_tick==179;
                    self.advance_intro_story();
                    if was_at_end { self.begin_level1a(); }
                }
                input.clear_pressed();
                return
            },
            AppScreen::EscapeCard=>{
                // Root frame 22 plays #1267 (`225` frames, `0..=224`); frame 224 starts `#34`.
                self.tick_story_card(StoryCard::Escape,StageId::Level1C,input);
                return
            },
            AppScreen::TvCard=>{
                // Root frame 24 plays #1479 (`185` frames, `0..=184`); frame 151 starts `#34`
                // while `#1479` continues animating through terminal `Stop()` at frame 184.
                self.tick_story_card(StoryCard::Tv,StageId::Level2A,input);
                return
            },
            AppScreen::KabukiCard=>{
                // Root frame 26 plays #1569 (`0..=165` active before `Stop()` at frame 165);
                // frame 159 starts `#34` for `level3a`.
                self.tick_story_card(StoryCard::Kabuki,StageId::Level2B,input);
                return
            },
            AppScreen::Playing=>{}
        }

        self.ticks+=1;
        self.update_level2b_halo();
        if self.advance_level_exit(){input.clear_pressed();return;}
        if self.level1a_complete{input.clear_pressed();return;}
        if self.level1b_complete{input.clear_pressed();return;}
        if self.level1c_complete{input.clear_pressed();return;}
        if self.player_invincible_ticks>0{
            self.player_invincible_ticks-=1;
        }
        self.advance_tutorial_overlay();
        let state_at_tick_start=self.player.state;

        // Child movie clips in the Flash file normally return action states to
        // stand/fall. Until each child clip's embedded ActionScript is mapped
        // individually, use each recovered child movie's true timeline and final-frame action as
        // the completion clock instead of letting locomotion overwrite it.
        self.finish_timeline_action_if_needed(input);

        // Flash playerLogic applies LAST frame's dx/dy before reading this
        // frame's keys. This one-frame ordering is important to the feel.
        self.apply_previous_motion_and_collision(ground);

        // playerLogic zeros horizontal velocity after collision, except for
        // grappling and the 3px high-attack lunge.
        self.prepare_motion_for_input(ground);

        // Match the original input order: look -> horizontal -> combat ->
        // gadget -> jump/glide.
        self.process_look(input);
        self.process_horizontal(input);
        self.process_combat(input);
        self.process_gadget(input);
        self.process_jump_and_glide(input);

        match self.stage {
            StageId::Level1B | StageId::Level2A => self.tick_stage_enemies(ground),
            StageId::Level1C => self.tick_level1c_boss(ground),
            _ => {}
        }
        self.tick_combo_counter();

        self.collect_pickups();
        self.update_shots();
        self.update_pit_logic();
        self.update_level2b_lava();
        self.update_level2b_clock();
        self.update_tutorial_checkpoints();
        self.update_labs_elevators();
        self.update_labs_camera_triggers();
        self.update_labs_doors();
        self.update_camera();

        if self.player.state==state_at_tick_start{
            self.player.state_tick=self.player.state_tick.saturating_add(1);
        }
        // Sprite 262 contains StartSound 248 on local frame 1.
        if self.player.state==PlayerState::Jump&&self.player.state_tick==1{
            self.audio_events.push(AudioEvent::Jump);
        }
        input.clear_pressed();
    }

    fn finish_timeline_action_if_needed(&mut self,input:&InputState){
        let state=self.player.state;

        // Original punch child (332) has a frame-4 action:
        // if _root.key_x is no longer latched (S was released), Stop(),
        // return to stand, and clear playerAttacking. Holding S lets the
        // remaining punch frames play through to the normal frame-10 exit.
        if state==PlayerState::Punch
            && self.player.state_tick>=4
            && !input.held(VK_S)
        {
            self.player_attacking=false;
            self.enter(PlayerState::Stand);
            return;
        }

        let Some(next)=state.timeline_completion() else{return;};
        let(s,e)=state.range();
        if (self.player.state_tick as usize)<(e-s).saturating_sub(1){return;}

        if matches!(state,
            PlayerState::Punch|PlayerState::HighPunch|PlayerState::LowPunch|PlayerState::JumpPunch|
            PlayerState::Kick|PlayerState::HighKick|PlayerState::LowKick|PlayerState::JumpKick|
            PlayerState::CapeSpin)
        {
            self.player_attacking=false;
        }
        self.enter(next);
    }

    fn apply_previous_motion_and_collision(&mut self,ground:&CollisionMask){
        let labs_stage = matches!(self.stage, StageId::Level2A | StageId::Level2B);
        let labs_rising_jump = labs_stage && self.player.jumping && self.player.dy < 0.0;

        // Horizontal movement first, exactly as playerLogic (Labs rising jumps pass thin slabs cleanly).
        if ground.check_wall_clear(self.player.x,self.player.y,PLAYER_H,self.player.dx)
            || (labs_rising_jump && ground.is_thin_platform(self.player.x+self.player.dx,self.player.y+PLAYER_H*0.5,76.0))
        {
            self.player.x+=self.player.dx;
        }

        // Vertical movement uses a 50px ceiling probe in the original, while
        // floor and wall probes use playerHeight=75.
        if self.player.jumping{
            let hit_ceiling = if labs_stage {
                ground.check_ceiling_allowing_thin(
                    self.player.x,&mut self.player.y,CEILING_HEIGHT,&mut self.player.dy,76.0
                )
            } else {
                ground.check_ceiling(
                    self.player.x,&mut self.player.y,CEILING_HEIGHT,&mut self.player.dy,0
                )
            };
            if !hit_ceiling {
                self.player.y+=self.player.dy;
            }
        }else if !self.on_platform{
            self.player.y+=self.player.dy;
        }

        let grounded = if labs_rising_jump {
            self.on_platform
        } else {
            ground.check_ground(
                self.player.x,&mut self.player.y,PLAYER_H,&mut self.player.dy,0
            ) || self.on_platform
        };
        self.player.on_ground=grounded;

        if !grounded{
            self.player.dy+=self.gravity;

            // The original lets Batman drift off a ledge for several frames
            // before playerJumping flips once downward speed exceeds 24.
            if !self.player.jumping
                && self.player.dy>24.0
                && !self.player.state.airborne_attack()
                && self.player.state!=PlayerState::Grappling
            {
                self.player.jumping=true;
                self.enter(PlayerState::Fall);
            }

            // Crucial glide behavior: every descending frame first returns to
            // fall and restores gravity=5. Held Space later in the SAME tick
            // can re-enter glide, halve dy again, and set gravity=1.
            if self.player.jumping
                && self.player.state!=PlayerState::Grappling
                && self.player.dy>5.0
                && !self.player.state.airborne_attack()
            {
                self.enter(PlayerState::Fall);
                self.gravity=GLOBAL_GRAVITY;
            }
        }else if self.player.jumping{
            self.player.jumping=false;
            self.enter(PlayerState::Land);
            self.player.walk_count=12;
            self.player.dx=0.0;
            self.player.dy=0.0;
            self.gravity=GLOBAL_GRAVITY;
        }else if matches!(
            self.player.state,
            PlayerState::Fall
                | PlayerState::Glide
                | PlayerState::Jump
                | PlayerState::JumpPunch
                | PlayerState::JumpKick
                | PlayerState::JumpBatarang
        ){
            self.gravity=GLOBAL_GRAVITY;
            self.enter(PlayerState::Stand);
        }
    }

    fn prepare_motion_for_input(&mut self,ground:&CollisionMask){
        if self.player.state!=PlayerState::Grappling
            && self.player.state!=PlayerState::HighPunch
            && self.player.state!=PlayerState::HighKick
        {
            self.player.dx=0.0;
        }

        if matches!(self.player.state,PlayerState::HighPunch|PlayerState::HighKick){
            let lunge=self.player.dir as f32*3.0;
            if ground.check_wall_clear(self.player.x,self.player.y,PLAYER_H,lunge){
                self.player.dx=lunge;
            }
        }
    }

    fn process_look(&mut self,input:&InputState){
        if self.player.state.is_stunned_or_dead() || self.health<=0{return;}
        let look_blocked = self.player.jumping
            || self.player.state.melee_ground_lock()
            || matches!(
                self.player.state,
                PlayerState::CapeSpin
                    | PlayerState::Batarang
                    | PlayerState::JumpBatarang
                    | PlayerState::DuckBatarang
                    | PlayerState::Hurt
                    | PlayerState::Hurt2
                    | PlayerState::Electro
                    | PlayerState::Die
            );
        if input.held(VK_UP){
            if !look_blocked {
                self.enter(PlayerState::Up);
            }
        }else if self.player.state==PlayerState::Up{
            self.enter(PlayerState::Stand);
        }

        if input.held(VK_DOWN){
            if !look_blocked {
                self.enter(PlayerState::Duck);
            }
        }else if self.player.state==PlayerState::Duck{
            self.enter(PlayerState::Stand);
        }
    }

    fn process_horizontal(&mut self,input:&InputState){
        if self.player.state.is_stunned_or_dead() || self.health<=0{return;}
        let left=input.held(VK_LEFT)&&!input.held(VK_RIGHT);
        let right=input.held(VK_RIGHT)&&!input.held(VK_LEFT);

        if left{
            if self.player.run_left>15&&self.player.run_left<20{
                self.player.walk_count=12;
            }
            self.player.run_left=20;
            self.horizontal_direction(-1);
        }else{
            self.player.run_left=(self.player.run_left-1).max(0);
        }

        if right{
            if self.player.run_right>15&&self.player.run_right<20{
                self.player.walk_count=12;
            }
            self.player.run_right=20;
            self.horizontal_direction(1);
        }else{
            self.player.run_right=(self.player.run_right-1).max(0);
        }

        if !left&&!right{
            self.player.walk_count=0;
            self.player.walk_slowdown=INITIAL_WALK_SLOWDOWN;
            if !self.player.jumping&&matches!(self.player.state,PlayerState::Walk|PlayerState::Run){
                self.enter(PlayerState::Stand);
            }
        }
    }

    fn horizontal_direction(&mut self,dir:i32){
        // The original blocks ground melee locomotion (and active CapeSpin / DuckBatarang)
        // while still permitting airborne punch/kick movement.
        if self.player.state.melee_ground_lock()
            || matches!(
                self.player.state,
                PlayerState::CapeSpin
                    | PlayerState::DuckBatarang
                    | PlayerState::Hurt
                    | PlayerState::Hurt2
                    | PlayerState::Electro
                    | PlayerState::Die
            )
        {
            return;
        }

        if !self.player.jumping
            && self.player.state!=PlayerState::Batarang
            && self.player.state!=PlayerState::JumpBatarang
            && self.player.state!=PlayerState::Grappling
            && self.player.state!=PlayerState::Glide
        {
            if self.player.walk_count<8{
                self.enter(PlayerState::Walk);
                self.player.walk_count+=1;
            }else{
                self.enter(PlayerState::Run);
            }
        }

        let restricted=matches!(
            self.player.state,
            PlayerState::Batarang|PlayerState::JumpBatarang|PlayerState::Grappling
        );
        if !restricted||(restricted&&self.player.jumping){
            if self.player.state==PlayerState::Walk{
                self.player.dx=dir as f32*(PLAYER_SPEED-self.player.walk_slowdown);
                self.player.walk_slowdown-=0.5;
            }else{
                self.player.dx=dir as f32*PLAYER_SPEED;
                self.player.walk_slowdown=INITIAL_WALK_SLOWDOWN;
            }
        }
        if self.player.dir!=dir && self.hit_count>0 {
            self.score+=(self.hit_count as i32)*10;
            self.hit_count=0;
            self.combo_ticks=0;
        }
        self.player.dir=dir;
    }

    fn process_combat(&mut self,input:&InputState){
        if self.player.state.is_stunned_or_dead() || self.health<=0{return;}
        let spin_chord=(input.pressed(VK_D)&&input.pressed(VK_S))
            || (input.pressed(VK_D)
                && matches!(self.player.state,PlayerState::Punch|PlayerState::HighPunch|PlayerState::LowPunch)
                && self.player.state_tick<=2)
            || (input.pressed(VK_S)
                && matches!(self.player.state,PlayerState::Kick|PlayerState::HighKick|PlayerState::LowKick)
                && self.player.state_tick<=2);
        if spin_chord&&!self.player.jumping&&!self.player.state.blocks_new_attack(){
            if self.player.state != PlayerState::CapeSpin {
                self.audio_events.push(AudioEvent::Swish);
                self.restart_action(PlayerState::CapeSpin);
            } else {
                self.enter(PlayerState::CapeSpin);
            }
            self.player.walk_count=0;
            self.player.walk_slowdown=INITIAL_WALK_SLOWDOWN;
            return;
        }

        let melee_busy = self.player.state.melee_ground_lock() && self.player.state_tick < 4;

        if input.pressed(VK_D){
            self.player.walk_slowdown=INITIAL_WALK_SLOWDOWN;
            if !self.player.state.blocks_new_attack() && !melee_busy{
                let state=if self.player.jumping{PlayerState::JumpKick}
                else if input.held(VK_UP){PlayerState::HighKick}
                else if input.held(VK_DOWN){PlayerState::LowKick}
                else{PlayerState::Kick};
                self.restart_action(state);
                self.audio_events.push(AudioEvent::Swish);
            }
            self.player.walk_count=0;
        }

        if input.pressed(VK_S){
            self.player.walk_slowdown=INITIAL_WALK_SLOWDOWN;
            if !self.player.state.blocks_new_attack() && !melee_busy{
                let state=if self.player.jumping{PlayerState::JumpPunch}
                else if input.held(VK_UP){PlayerState::HighPunch}
                else if input.held(VK_DOWN){PlayerState::LowPunch}
                else{PlayerState::Punch};
                self.restart_action(state);
                self.audio_events.push(AudioEvent::Swish);
            }
            self.player.walk_count=0;
        }
    }

    fn process_gadget(&mut self,input:&InputState){
        if self.player.state.is_stunned_or_dead() || self.health<=0{return;}
        if !input.pressed(VK_A){return;}
        self.player.walk_slowdown=INITIAL_WALK_SLOWDOWN;
        let throw_blocked = matches!(
            self.player.state,
            PlayerState::Batarang
                | PlayerState::JumpBatarang
                | PlayerState::DuckBatarang
                | PlayerState::CapeSpin
                | PlayerState::Grappling
        ) || (self.player.state.melee_ground_lock() && self.player.state_tick < 4);
        if throw_blocked||self.batarangs<=0{
            self.player.walk_count=0;
            return;
        }

        let game_x=self.player.x+self.level_origin_x();
        let game_y=self.player.y+self.level_origin_y();
        let (state,shot_y)=if self.player.jumping{
            (PlayerState::JumpBatarang,game_y-20.0+self.player.dy)
        }else if self.player.state==PlayerState::Duck{
            (PlayerState::DuckBatarang,game_y+20.0)
        }else{
            (PlayerState::Batarang,game_y-20.0)
        };

        self.shots.push(Shot::new(game_x,shot_y,self.player.dir));
        self.batarangs-=1;
        self.enter(state);
        self.audio_events.push(AudioEvent::Swish);
        if !self.player.jumping{self.player.dx=0.0;}
        self.player.walk_count=0;
    }

    fn process_jump_and_glide(&mut self,input:&InputState){
        if self.player.state.is_stunned_or_dead() || self.health<=0{return;}
        if input.pressed(VK_SPACE){
            if !self.player.jumping{
                self.player.jumping=true;
                self.enter(PlayerState::Jump);
                // PT-05: the source #1484 lava-room right podium is 212px above
                // its floor (game Y 3627 vs 3839), but the stock jump rises 198px.
                // User-authorized playtest reachability assist, only from that floor.
                // Do not change the source tile/mask or jumps in other rooms.
                let gx=self.player.x+self.level_origin_x();
                let feet_y=self.player.y+self.level_origin_y()+PLAYER_H;
                let right_podium_launch=self.stage==StageId::Level2B
                    && !self.on_platform
                    && (7380.0..7694.0).contains(&gx)
                    && (3833.0..=3840.0).contains(&feet_y);
                self.player.dy=if right_podium_launch{-48.0}else{JUMP_VELOCITY};
                self.gravity=GLOBAL_GRAVITY;
                self.player.walk_count=12;
            }
        }else if input.held(VK_SPACE)
            && self.player.jumping
            && self.player.state!=PlayerState::Glide
            && self.player.dy>5.0
        {
            self.enter(PlayerState::Glide);
            self.player.dy*=0.5;
            self.gravity=GLIDE_GRAVITY;
        }else if !self.player.jumping && self.player.state==PlayerState::Glide {
            self.enter(PlayerState::Stand);
            self.gravity=GLOBAL_GRAVITY;
        }
    }

    fn advance_level_exit(&mut self)->bool{
        let Some(t)=self.fadeout_tick else{return false;};
        if self.level1c_exit_reached && !self.respawn_after_fade && !self.gameover_after_fade {
            let state_name = self.player_combat_state_name();
            if let Some(boss) = &mut self.penguin_boss {
                if boss.state == PenguinState::Die {
                    boss.step_child_frame(state_name, &mut self.penguin_rng);
                }
            }
        }
        if t<40{
            let next=t+1;
            self.fadeout_tick=Some(next);
            // SWF fadeout sprite #34 (zero-based frame 39) dispatches
            // StopSounds before root's destination-frame jump at frame 40.
            // Change only the completed exits: pit/continue paths retain
            // their established native behavior and regression contract.
            if next==39 && (self.level1a_exit_reached || self.level1b_exit_reached || self.level1c_exit_reached || self.level2a_exit_reached || self.level2b_exit_reached) {
                self.audio_events.push(AudioEvent::MusicStop);
            }
            return false;
        }

        self.fadeout_tick=Some(40);
        if self.respawn_after_fade{
            // pitLogic routes through root "continue" with gotoLast="start".
            // Restart the same stage while preserving root values.
            let stage=self.stage;
            let lives=self.lives;
            let score=self.score;
            let batarangs=self.batarangs;
            let events=std::mem::take(&mut self.audio_events);
            let mut fresh=Game::new();
            fresh.screen=AppScreen::Playing;
            if stage!=StageId::Level1A {
                fresh.start_stage(stage);
            }
            fresh.lives=lives;
            fresh.score=score;
            fresh.batarangs=batarangs;
            fresh.audio_events=events;
            fresh.update_camera();
            *self=fresh;
            return true;
        }
        if self.gameover_after_fade{
            self.reset_to_title_fresh(true);
            return true;
        }

        if self.level1a_exit_reached {
            // Original root19 sets gotoNext=level1b, then plays #34.
            self.pending_stage_entry=PendingStageEntry::after_source_fade(
                self.stage,
                RootProgress{score:self.score,lives:self.lives,batarangs:self.batarangs},
            );
            self.level1a_complete=true;
        }else if self.level1b_exit_reached {
            // Original root20 sets gotoNext=level1c, then plays #34.
            self.pending_stage_entry=PendingStageEntry::after_source_fade(
                self.stage,
                RootProgress{score:self.score,lives:self.lives,batarangs:self.batarangs},
            );
            self.level1b_complete=true;
        }else if self.level1c_exit_reached {
            // Original penguinAI sets gotoNext="card:escape", then plays #34.
            self.begin_escape_card();
        }else if self.level2a_exit_reached {
            // Original checkpoint_2a_tv sets gotoNext="card:tv", then plays #34.
            self.begin_tv_card();
        }else if self.level2b_exit_reached {
            // Original checkpoint_2b_end sets gotoNext="card:kabuki", then plays #34.
            self.begin_kabuki_card();
        }else{
            // Other non-pit terminal fades preserve the old sound behavior.
            self.audio_events.push(AudioEvent::MusicStop);
            self.level1a_complete=true;
        }
        true
    }

    fn overlay_goto_and_play(&mut self,frame:usize){
        self.overlay_frame=frame;
        self.overlay_playing=true;
        if self.stage!=StageId::Level1A {
            self.overlay_active_start=Some(frame);
            self.overlay_hold_ticks=75;
        }
    }

    fn advance_tutorial_overlay(&mut self){
        if !self.overlay_playing{return;}
        if self.stage!=StageId::Level1A && self.overlay_hold_ticks>0 {
            self.overlay_hold_ticks-=1;
            return;
        }
        // Frame scripts on the last frame of each original tutorial segment
        // jump back to label "blank". The game-over segment is not used in
        // Level 1A and is therefore deliberately left out of this list.
        if matches!(self.overlay_frame,9|19|29|38|47|65|74|83|92|101|139|148){
            self.overlay_frame=OVERLAY_BLANK;
            self.overlay_playing=false;
            self.overlay_active_start=None;
        }else{
            self.overlay_frame=(self.overlay_frame+1).min(148);
        }
    }

    fn tick_combo_counter(&mut self){
        if self.combo_ticks>0 {
            self.combo_ticks-=1;
            if self.combo_ticks==0 && self.hit_count>0 {
                self.score+=(self.hit_count as i32)*10;
                self.hit_count=0;
            }
        }
    }

    fn level_title_finished(&self)->bool{
        // Native frame 99 is Flash _currentframe 100 and Stop()s there.
        self.ticks>=99
    }

    fn player_combat_state_name(&self) -> &'static str {
        match self.player.state {
            PlayerState::Punch => "punch",
            PlayerState::HighPunch => "highpunch",
            PlayerState::LowPunch => "lowpunch",
            PlayerState::JumpPunch => "jumppunch",
            PlayerState::Kick => "kick",
            PlayerState::HighKick => "highkick",
            PlayerState::LowKick => "lowkick",
            PlayerState::JumpKick => "jumpkick",
            PlayerState::CapeSpin => "capespin",
            PlayerState::Hurt | PlayerState::Hurt2 => "hurt",
            PlayerState::Electro => "electro",
            PlayerState::Fall => "fall",
            PlayerState::Die => "die",
            _ => "other",
        }
    }

    fn remove_shot_indices(&mut self, mut indices: Vec<usize>) {
        if indices.is_empty() {
            return;
        }
        indices.sort_unstable();
        indices.dedup();
        for index in indices.into_iter().rev() {
            if index < self.shots.len() {
                self.shots.remove(index);
            }
        }
    }

    fn tick_stage_enemies(&mut self, ground: &CollisionMask) {
        let player_x_game = self.player.x + self.level_origin_x();
        let player_y_game = self.player.y + self.level_origin_y();
        let is_hurt = self.player.state.is_stunned_or_dead()
            || self.player_invincible_ticks > 0
            || self.fadeout_tick.is_some();
        let state_name = self.player_combat_state_name();
        let player_ctx = PlayerCombatContext {
            x_game: player_x_game,
            y_game: player_y_game,
            dir: self.player.dir,
            is_attacking: self.player_attacking,
            is_invincible: is_hurt,
            state_name,
        };

        let batarang_segments: Vec<(f32, f32, f32)> =
            self.shots.iter().map(|s| (s.prev_x, s.x, s.y)).collect();
        let mut hidden_indices = Vec::new();
        let mut goon_events = Vec::new();
        #[cfg(test)]
        pt01_contact_tests::record_phase(player_ctx, self.animation_frame(), self.player.dx);
        if let Some(squad) = &mut self.bank_goons {
            hidden_indices.extend(squad.tick_combat_swept(
                &player_ctx,
                &batarang_segments,
                ground,
                &mut goon_events,
            ));
            let (combo_hits, kill_resets, dx_blocked) = squad.take_combat_modifiers();
            if dx_blocked {
                self.player.dx = 0.0;
            }
            if kill_resets > 0 {
                self.hit_count = 0;
                self.combo_ticks = 0;
            } else if combo_hits > 0 {
                self.hit_count += combo_hits;
                self.combo_ticks = 40;
            }
        }

        let mut biker_events = Vec::new();
        if let Some(biker) = &mut self.bank_biker {
            if let Some(hit_idx) = biker.tick_swept(
                player_x_game,
                player_y_game,
                self.player_attacking,
                is_hurt,
                &batarang_segments,
                &mut biker_events,
            ) {
                hidden_indices.push(hit_idx);
            }
        }

        let mut bird_events = Vec::new();
        for eagle in &mut self.labs_eagles {
            hidden_indices.extend(eagle.tick_swept(
                &player_ctx,
                &batarang_segments,
                &mut self.labs_bird_rng,
                &mut bird_events,
            ));
        }
        self.remove_shot_indices(hidden_indices);

        for ev in goon_events {
            match ev {
                GoonCombatEvent::Sound(snd) => match snd {
                    GoonCombatSound::Punch => self.audio_events.push(AudioEvent::Punch),
                    GoonCombatSound::Punch2 => self.audio_events.push(AudioEvent::Punch2),
                    GoonCombatSound::Bam => self.audio_events.push(AudioEvent::Bam),
                    GoonCombatSound::Metal(_) => self.audio_events.push(AudioEvent::Metal),
                    GoonCombatSound::Kick => {}
                },
                GoonCombatEvent::PlayerHurt { damage } => {
                    self.apply_player_damage(damage);
                }
                GoonCombatEvent::Score(pts) => {
                    self.score += pts as i32;
                }
                GoonCombatEvent::StageComplete => {
                    if !self.level1b_exit_reached && self.fadeout_tick.is_none() {
                        self.level1b_exit_reached = true;
                        self.fadeout_tick = Some(0);
                        self.player.dx = 0.0;
                        self.player.dy = 0.0;
                    }
                }
                GoonCombatEvent::Wave2Spawned { .. } => {}
            }
        }

        for ev in biker_events {
            match ev {
                BikerEvent::Sound(BikerSound::Bam) => self.audio_events.push(AudioEvent::Bam),
                BikerEvent::Sound(_) => {}
                BikerEvent::PlayerHurt { damage } => {
                    self.apply_player_damage(damage as i32);
                }
                BikerEvent::Score(pts) => {
                    self.score += pts as i32;
                }
            }
        }

        for ev in bird_events {
            match ev {
                BirdEvent::PlayerHurt { damage } => {
                    self.apply_player_damage(damage);
                }
                BirdEvent::Score(pts) => {
                    self.score += pts as i32;
                }
                BirdEvent::EagleSfx | BirdEvent::KickSfx => {}
            }
        }
    }

    fn tick_level1c_boss(&mut self, ground: &CollisionMask) {
        let player_x_game = self.player.x + self.level_origin_x();
        let player_y_game = self.player.y + self.level_origin_y();
        let is_hurt = self.player.state.is_stunned_or_dead()
            || self.player_invincible_ticks > 0
            || self.fadeout_tick.is_some();
        let state_name = self.player_combat_state_name();
        let player_ctx = PenguinPlayerContext {
            x_game: player_x_game,
            y_game: player_y_game,
            dx: self.player.dx,
            dir: self.player.dir.clamp(-1, 1) as i8,
            width: PLAYER_W,
            attacking: self.player_attacking,
            invincible: is_hurt,
            state_name,
        };

        let mut boss_events = Vec::new();
        if let Some(boss) = &mut self.penguin_boss {
            let batarang_segments: Vec<(f32, f32, f32)> =
                self.shots.iter().map(|s| (s.prev_x, s.x, s.y)).collect();
            boss.tick_combat_swept(
                &player_ctx,
                &batarang_segments,
                ground,
                &mut self.penguin_rng,
                &mut boss_events,
            );
        }

        let mut hidden_indices = Vec::new();
        for ev in boss_events {
            match ev {
                PenguinCombatEvent::ZeroPlayerDx => {
                    self.player.dx = 0.0;
                }
                PenguinCombatEvent::HideBatarang { index } => {
                    hidden_indices.push(index);
                }
                PenguinCombatEvent::Score(pts) => {
                    self.score += pts;
                }
                PenguinCombatEvent::PlayerHit { damage, kind } => {
                    let hurt_state = match kind {
                        PenguinPlayerHurtKind::MeleeHurt => PlayerState::Hurt,
                        PenguinPlayerHurtKind::LaserElectro => PlayerState::Electro,
                    };
                    self.apply_player_damage_with_state(damage, hurt_state);
                }
                PenguinCombatEvent::DefeatedTrigger => {
                    if !self.level1c_exit_reached && self.fadeout_tick.is_none() {
                        self.level1c_exit_reached = true;
                        self.fadeout_tick = Some(0);
                        self.player.dx = 0.0;
                        self.player.dy = 0.0;
                    }
                }
                PenguinCombatEvent::Sound(snd) => match snd {
                    PenguinSound::Punch => self.audio_events.push(AudioEvent::Punch),
                    PenguinSound::Punch2 => self.audio_events.push(AudioEvent::Punch2),
                    PenguinSound::Bam => self.audio_events.push(AudioEvent::Bam),
                    PenguinSound::Kick => {}
                },
                PenguinCombatEvent::ComboHit { .. } => {}
            }
        }
        self.remove_shot_indices(hidden_indices);
    }

    fn apply_player_damage(&mut self, damage: i32) {
        self.apply_player_damage_with_options(damage, PlayerState::Hurt, true);
    }

    fn apply_player_damage_with_state(&mut self, damage: i32, hurt_state: PlayerState) {
        self.apply_player_damage_with_options(damage, hurt_state, true);
    }

    fn apply_player_damage_with_options(
        &mut self,
        damage: i32,
        hurt_state: PlayerState,
        respect_invincibility: bool,
    ) {
        if self.fadeout_tick.is_some()
            || self.player.state == PlayerState::Die
            || (respect_invincibility
                && (self.player.state.is_stunned_or_dead() || self.player_invincible_ticks > 0))
        {
            return;
        }
        self.health = self.health.saturating_sub(damage);
        if self.health <= 0 {
            self.health = 0;
            self.player_invincible_ticks = 0;
            self.enter(PlayerState::Die);
            if self.lives > 0 {
                self.lives -= 1;
                self.respawn_after_fade = true;
            } else {
                self.gameover_after_fade = true;
            }
            self.fadeout_tick = Some(0);
            self.player.dx = 0.0;
            self.player.dy = 0.0;
        } else {
            if respect_invincibility {
                self.player_invincible_ticks = 35;
            }
            self.enter(hurt_state);
            self.player.walk_count = 0;
            self.player.walk_slowdown = INITIAL_WALK_SLOWDOWN;
        }
    }

    fn update_pit_logic(&mut self){
        let hit = match self.stage {
            StageId::Level1A => PIT_1A.hits_player(self.player.x, self.player.y),
            StageId::Level1B => (self.player.y + self.level_origin_y()) > 400.0,
            _ => false,
        };
        if !hit{
            self.pit_done=false;
            return;
        }
        if self.pit_done||self.fadeout_tick.is_some(){return;}

        // Exact pitLogic routing recovered from AVM1:
        // if (_root.lives > 0) { lives--; gotoNext="continue"; }
        // else { gotoNext="gameover"; }
        // gotoLast="start"; fadeout.play();
        self.pit_done=true;
        if self.lives>0{
            self.lives-=1;
            self.respawn_after_fade=true;
        }else{
            self.gameover_after_fade=true;
        }
        self.fadeout_tick=Some(0);
        self.player.dx=0.0;
        self.player.dy=0.0;
    }

    fn update_tutorial_checkpoints(&mut self){
        let x=self.player.x+self.level_origin_x();
        let y=self.player.y+self.level_origin_y();

        match self.stage {
            StageId::Level1A => {
                let title_done=self.level_title_finished();

                if title_done&&CP_WRONG.hits_player(x,y){
                    self.overlay_goto_and_play(OVERLAY_WRONGWAY);
                }

                if title_done&&CP_WALK.hits_player(x,y){
                    let started=*self.walk_checkpoint_started_tick.get_or_insert(self.ticks);
                    let elapsed_ms=self.ticks.saturating_sub(started)*40;
                    if elapsed_ms<3000{
                        self.overlay_goto_and_play(OVERLAY_GO_RIGHT);
                    }else if elapsed_ms>3000&&elapsed_ms<6000{
                        self.overlay_goto_and_play(OVERLAY_WALK);
                    }
                }

                if title_done&&(CP_JUMP1.hits_player(x,y)||CP_JUMP2.hits_player(x,y)){
                    self.overlay_goto_and_play(OVERLAY_JUMP);
                }

                if CP_GLIDE1.hits_player(x,y){
                    self.overlay_goto_and_play(OVERLAY_GLIDE_DOWN);
                }
                if CP_GLIDE3.hits_player(x,y){
                    self.overlay_goto_and_play(OVERLAY_TO_STREET);
                }

                if CP_NEXT.hits_player(x,y)&&self.fadeout_tick.is_none(){
                    // Source gotoNext="level1b" starts fadeout sprite #34. B04
                    // snapshots a pending entry only AFTER the complete 41 frames;
                    // renderer/collision still show the final 1A frame.
                    self.level1a_exit_reached=true;
                    self.fadeout_tick=Some(0);
                    self.player.dx=0.0;
                    self.player.dy=0.0;
                }
            }
            StageId::Level1B => {
                if CHECKPOINT_1B_01.hits_player(x, y) {
                    self.level1b_fight_prompt_shown = true;
                    self.overlay_goto_and_play(OVERLAY_FIGHT_BTNS);
                } else if !self.level1b_fight_prompt_shown
                    && self.level_title_finished()
                    && (-1100.0..=600.0).contains(&x)
                {
                    self.level1b_fight_prompt_shown = true;
                    self.overlay_goto_and_play(OVERLAY_FIGHT_BTNS);
                } else if CHECKPOINT_1B_02.hits_player(x, y) {
                    if !(self.level_title_finished() && self.overlay_active_start == Some(OVERLAY_FIGHT_BTNS)) {
                        self.overlay_goto_and_play(OVERLAY_GO_LEFT);
                    }
                } else if CHECKPOINT_1B_03.hits_player(x, y)
                    || (x <= -6350.0 && self.bank_goons.as_ref().is_some_and(|s| s.alive_count() > 0))
                {
                    self.overlay_goto_and_play(OVERLAY_GO_RIGHT);
                }
            }
            StageId::Level2A | StageId::Level2B => {
                if self.stage == StageId::Level2A
                    && x < 650.0
                    && y > 250.0
                    && y < 1440.0
                    && self.player.state == PlayerState::Fall
                    && self.player.dy > 15.0
                {
                    self.overlay_goto_and_play(OVERLAY_GLIDE_DOWN);
                    return;
                }
                // Root frame 23 (`level2a`) gates `checkpoint_2a_01` on `levelTitle` finish; root frame 25 (`level2b`) omits `levelTitle`.
                let title_done = self.stage != StageId::Level2A || self.level_title_finished();
                if self.stage == StageId::Level2A
                    && title_done
                    && !self.level2a_find_lab_shown
                    && x <= 950.0
                    && y >= 1400.0
                {
                    self.level2a_find_lab_shown = true;
                    self.overlay_goto_and_play(OVERLAY_FIND_LAB);
                }
                for &cp in self.stage.labs_checkpoints() {
                    if !cp.hits_player(x, y) { continue; }
                    match cp.name {
                        "checkpoint_2a_01" if title_done => {
                            self.level2a_find_lab_shown = true;
                            self.overlay_goto_and_play(OVERLAY_FIND_LAB);
                        }
                        "checkpoint_2a_02" | "checkpoint_2b_03" => {
                            self.overlay_goto_and_play(OVERLAY_GLIDE_DOWN);
                        }
                        "checkpoint_2b_01" => {
                            self.overlay_goto_and_play(OVERLAY_ESCAPE_LAB);
                        }
                        "checkpoint_2b_02" => {
                            self.overlay_goto_and_play(OVERLAY_USE_SHAFT);
                        }
                        "checkpoint_2a_tv" if !self.level2a_exit_reached && self.fadeout_tick.is_none() => {
                            // SWF checkpoint_2a_tv sets `_root.gotoNext = "card:tv"; _root.fadeout.play();`.
                            self.level2a_exit_reached = true;
                            self.fadeout_tick = Some(0);
                            self.player.dx = 0.0;
                            self.player.dy = 0.0;
                        }
                        "checkpoint_2b_end" if !self.level2b_exit_reached && self.fadeout_tick.is_none() => {
                            // SWF checkpoint_2b_end: `_root.camHeight += 15; _root.gotoNext = "card:kabuki"; _root.fadeout.play(); _root.game.halo.gotoAndPlay("fire");`.
                            self.level2b_exit_reached = true;
                            self.cam_height += 15.0;
                            self.trigger_halo_fire();
                            self.fadeout_tick = Some(0);
                            self.player.dx = 0.0;
                            self.player.dy = 0.0;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn try_collect_batarang(&mut self, i: usize, px: f32, py: f32, x: f32, y: f32) {
        if i < self.pickups.len() && self.pickups[i] { return; }
        let (rx, dy_min, dy_max) = if self.stage == StageId::Level1A {
            (48.0, -65.0, 65.0)
        } else {
            (54.0, -78.0, 84.0)
        };
        let dy = py - y;
        if (px - x).abs() < rx && dy >= dy_min && dy <= dy_max {
            if i < self.pickups.len() {
                self.pickups[i] = true;
            }
            self.batarangs += 5;
            self.score += 5;
            self.audio_events.push(AudioEvent::Item);
        }
    }

    fn collect_pickups(&mut self){
        let px=self.player.x+self.level_origin_x();
        let py=self.player.y+self.level_origin_y();
        match self.stage {
            StageId::Level1A => {
                for (i, &(x, y)) in PICKUPS.iter().enumerate() {
                    self.try_collect_batarang(i, px, py, x, y);
                }
            }
            StageId::Level1B => {
                for (i, &(x, y)) in LEVEL1B_PICKUPS.iter().enumerate() {
                    self.try_collect_batarang(i, px, py, x, y);
                }
            }
            StageId::Level1C => {
                for (i, &(x, y)) in LEVEL1C_PICKUP_POINTS.iter().enumerate() {
                    self.try_collect_batarang(i, px, py, x, y);
                }
            }
            StageId::Level2A | StageId::Level2B => {
                for (i, &p) in self.stage.labs_batarang_pickups().iter().enumerate() {
                    self.try_collect_batarang(i, px, py, p.x, p.y);
                }
                if !self.labs_health_collected {
                    if let Some(&h) = self.stage.labs_health_pickups().first() {
                        if (px - h.x).abs() < 55.0 && (py - h.y).abs() < 65.0 {
                            self.labs_health_collected = true;
                            self.health = 100;
                            self.score += 50;
                            self.audio_events.push(AudioEvent::Item);
                        }
                    }
                }
            }
        }
    }

    fn update_shots(&mut self){
        let px=self.player.x+self.level_origin_x();
        for shot in &mut self.shots{
            shot.prev_x=shot.x;
            shot.x+=shot.dir as f32*50.0;
        }
        // Original shootWeapon callback stops only beyond 500 px.
        self.shots.retain(|shot|(shot.x-px).abs()<=500.0);
    }

    fn labs_camera_triggers(&self)->&'static [LabsTriggerPlacement]{
        self.stage.labs_cameras()
    }

    fn update_labs_elevators(&mut self){
        let placements=self.stage.labs_elevators();
        if placements.is_empty()||self.labs_elevators.len()!=placements.len(){return;}

        let origin_x=self.level_origin_x();
        let origin_y=self.level_origin_y();
        for (idx,(state,&elev)) in self.labs_elevators.iter_mut().zip(placements.iter()).enumerate(){
            if !state.active{continue;}
            let player_x=self.player.x+origin_x;
            let player_y=self.player.y+origin_y;
            let hits=elev.hits_player_at(state.y,player_x,player_y);
            let limit=elev.limit_y as f32;

            // Exact AVM1 _global.elevatorLogic (root frame 15): mount, lockstep carry,
            // jump-off (-36 + dy/3), and limit reach with `delete this.onEnterFrame`.
            // PT07: the original Level2B collision mask has walkable floors
            // immediately above the boarding sensor (roughly 7–12 game px
            // after native floor resolution at the three lower approaches).
            // A grounded Batman walking onto that floor can never touch the
            // native 75px proxy, even though the visual lift is right below him.
            // Bridge only this measured feet-to-sensor gap for a fresh rising
            // motor; retain exact overlap for all airborne/descending/moving
            // cases and never rearm a completed one-way lift.
            // The additional grounded-gap admission must occur inside the
            // shaft, not on its outer lip: actual mask samples show solid
            // upper wall above the earlier edge-mounted x coordinates.
            // The central +/-140px strip has clear initial 180px ascent
            // and terminal mid-body/feet probes in all three authored shafts.
            let grounded_entry = self.stage==StageId::Level2B
                && !self.on_platform && self.player.on_ground && !self.player.jumping
                && !state.moving && state.dy==0.0 && state.y==elev.y && state.y>limit
                && {
                    let (bx0,by0,bx1,_)=elev.hitbox_bounds_at(state.y);
                    let gap=by0-(player_y+PLAYER_H);
                    player_x+PLAYER_W*0.5>=bx0 && player_x-PLAYER_W*0.5<=bx1
                        && gap>0.0 && gap<=16.0
                        && (player_x-elev.x).abs()<=140.0
                };
            if !self.on_platform{
                if (hits || grounded_entry) && self.player.dy>=0.0{
                    if (state.y-limit).abs()>f32::EPSILON{
                        state.moving=true;
                    }
                    if state.y<limit{
                        state.dy=12.0;
                        // Keep slow-gliding feet inside #1327 hitBox on mount tick before elevator descends.
                        self.player.y+=state.dy;
                    }else{
                        self.player.y-=32.0;
                        state.dy=-12.0;
                    }
                    self.current_platform_idx=Some(idx);
                    self.current_platform_x=elev.x;
                    self.on_platform=true;
                }
            }else if self.current_platform_idx==Some(idx){
                if hits{
                    self.on_platform=true;
                    self.current_platform_x=elev.x;
                    if !self.player.jumping{
                        self.player.dy=state.dy;
                        self.gravity=0.0;
                        let snap=if state.dy>0.0{20.0}else{40.0};
                        self.player.y=(state.y-PLAYER_H-snap)-origin_y;
                    }else{
                        self.on_platform=false;
                        self.current_platform_idx=None;
                        self.player.dy=-36.0+state.dy/3.0;
                        self.gravity=GLOBAL_GRAVITY;
                    }
                }else{
                    let (bx0,_,bx1,_)=elev.hitbox_bounds_at(state.y);
                    let on_x_span=player_x+25.0>=bx0 && player_x-25.0<=bx1;
                    if state.dy>=0.0 || (player_y-state.y).abs()>160.0 || self.player.jumping || !on_x_span{
                        self.on_platform=false;
                        self.current_platform_idx=None;
                        self.gravity=GLOBAL_GRAVITY;
                    }else{
                        // Keep lockstep on rising mounts before platform catches up with -32px step.
                        self.on_platform=true;
                        self.current_platform_x=elev.x;
                        self.player.dy=state.dy;
                        self.gravity=0.0;
                        let snap=if state.dy>0.0{20.0}else{40.0};
                        self.player.y=(state.y-PLAYER_H-snap)-origin_y;
                    }
                }
            }

            if (state.dy>0.0 && state.y>=limit) || (state.dy<0.0 && state.y<=limit){
                state.dy=0.0;
                state.y=limit;
                state.moving=false;
                state.active=false;
                if self.current_platform_idx==Some(idx){
                    self.on_platform=false;
                    self.current_platform_idx=None;
                    self.player.dy=0.0;
                    self.gravity=GLOBAL_GRAVITY;
                }
            }

            if (state.dy<0.0 && state.y>limit) || (state.dy>0.0 && state.y<limit){
                state.y+=state.dy;
            }
        }
    }

    fn update_labs_doors(&mut self){
        let placements=self.stage.labs_doors();
        if placements.is_empty()||self.labs_doors.len()!=placements.len(){return;}

        let player_x=self.player.x+self.level_origin_x();
        let player_y=self.player.y+self.level_origin_y();
        for (state,&door) in self.labs_doors.iter_mut().zip(placements.iter()){
            // AVM1 _global.doorOpen: overlapping #1325 opens closed doors (frame 0 -> "open");
            // leaving #1325 closes open doors (frame 9 -> "close"). While overlapping, the jump
            // past the close branch keeps the door open even if the player lingers inside.
            if door.hits_player(player_x,player_y){
                if state.frame==0 && !state.playing{
                    state.playing=true;
                }
            }else if state.frame==9 && !state.playing{
                state.playing=true;
            }

            if state.playing{
                state.frame=(state.frame+1)%20;
                if state.frame==1{
                    self.audio_events.push(AudioEvent::DoorOpen);
                }
                if state.frame==0 || state.frame==9{
                    state.playing=false;
                }
            }
        }
    }

    /// Enters the `#1495` (`halo`) `"fire"` frame sequence (`21..=29`, `Stop()` at `29`).
    #[inline]
    pub fn trigger_halo_fire(&mut self){
        self.halo_fire=true;
        self.halo_frame=21;
    }

    fn update_level2b_halo(&mut self){
        if self.stage!=StageId::Level2B{return;}
        if !self.halo_fire{
            // Frame 20 executes `GotoFrame(0); Play`, cycling `0..=19` red alarm glow.
            self.halo_frame=(self.halo_frame+1)%20;
        }else if self.halo_frame<29{
            self.halo_frame+=1;
        }
    }

    fn update_level2b_clock(&mut self){
        // Original AVM1 clockTimer (action[21]) starts at 80:99. For this explicitly
        // authorized playtest build, count exactly 600 fixed-step seconds, retaining
        // the original one-shot explosion, halo fire, player death and reset behavior.
        if self.stage!=StageId::Level2B || self.clock_exploded || self.fadeout_tick.is_some(){return;}
        if self.clock_secs>0{
            self.clock_elapsed_ms=self.clock_elapsed_ms.saturating_add(40);
            if self.clock_elapsed_ms-self.clock_last_ms>=1000{
                self.clock_last_ms=self.clock_elapsed_ms;
                self.clock_secs-=1;
                self.clock_millisecs=(self.clock_elapsed_ms%100) as u8;
            }
        }
        if self.clock_secs==0{
            self.clock_exploded=true;
            self.clock_secs=0;
            self.clock_millisecs=0;
            self.audio_events.push(AudioEvent::Explode);
            self.trigger_halo_fire();
            self.apply_player_damage_with_state(self.health.max(100),PlayerState::Die);
        }
    }

    fn update_level2b_lava(&mut self){
        // AVM1 `_global.lavaLogic` (`action[22]`): overlapping `lava1` (`#1486`) while
        // `!done` plays `punch2.start()`, sets `playerState = "hurt"`, `playerHealth -= 10`,
        // `done = true`; leaving `lava1` clears `done = false`.
        let lavas=self.stage.labs_lavas();
        if lavas.is_empty(){return;}
        let player_x=self.player.x+self.level_origin_x();
        let player_y=self.player.y+self.level_origin_y();
        let mut hit_any=false;
        for &lava in lavas{
            if lava.hits_player(player_x,player_y){
                hit_any=true;
                break;
            }
        }
        if hit_any{
            if !self.lava_done{
                self.lava_done=true;
                self.audio_events.push(AudioEvent::Punch2);
                self.apply_player_damage_with_options(10,PlayerState::Hurt,false);
            }
        }else{
            self.lava_done=false;
        }
    }

    fn update_labs_camera_triggers(&mut self){
        // Original frame 23/25 camera_01..10 triggers switch game.onEnterFrame only
        // when grounded (!playerJumping) and overlapping the #153 trigger box.
        if self.player.jumping{return;}
        let triggers=self.labs_camera_triggers();
        if triggers.is_empty(){return;}

        let player_x=self.player.x+self.level_origin_x();
        let player_y=self.player.y+self.level_origin_y();
        let cam3_offset=if self.stage==StageId::Level2B{550.0}else{500.0};

        for &trigger in triggers{
            if trigger.hits_player(player_x,player_y){
                match trigger.camera_mode(){
                    LabsCameraMode::CameraLogic2=>{
                        self.labs_camera_mode=LabsCameraMode::CameraLogic2;
                        self.cam_height=self.stage.descriptor().camera.height;
                    },
                    LabsCameraMode::CameraLogic3=>{
                        self.labs_camera_mode=LabsCameraMode::CameraLogic3;
                        self.cam_height=self.camera_y-player_y+cam3_offset;
                    },
                }
            }
        }
    }

    fn apply_camera_horizontal_ease(&mut self,cam:crate::stage::SourceCamera,player_x:f32,target_x:f32){
        let player_position_x=player_x+self.camera_x;
        if player_x>cam.min_x&&player_x<cam.max_x{
            let delta=player_position_x-target_x;
            if delta.abs()>4.0{
                let ease=(delta/10.0).trunc();
                self.camera_x-=ease;
                self.background_x+=ease/2.0;
            }
        }
    }

    fn update_camera(&mut self){
        let cam=self.stage.descriptor().camera;
        let bg_width=2472.0_f32;
        let bg_diff=self.background_x+self.camera_x;
        if bg_diff>0.0{
            self.background_x-=bg_width/2.0;
        }else if bg_diff< -(bg_width/2.0){
            self.background_x+=bg_width/2.0;
        }

        let player_x=self.player.x+self.level_origin_x();
        let player_y=self.player.y+self.level_origin_y();

        if matches!(self.stage,StageId::Level2A|StageId::Level2B){
            match self.labs_camera_mode{
                LabsCameraMode::CameraLogic2=>{
                    let target_x=if self.on_platform{
                        300.0+(player_x-self.current_platform_x)
                    }else if self.player.dir>0{
                        125.0
                    }else{
                        475.0
                    };
                    self.apply_camera_horizontal_ease(cam,player_x,target_x);
                    self.camera_y=self.cam_height-player_y;
                },
                LabsCameraMode::CameraLogic3=>{
                    let target_x=if self.player.dir>0{150.0}else{450.0};
                    self.apply_camera_horizontal_ease(cam,player_x,target_x);
                    let target=(self.cam_height-player_y)/cam.jump;
                    if !self.player.jumping{
                        self.camera_y=target;
                    }else if (self.camera_y+player_y-150.0).abs()>1.0{
                        self.camera_y+=((target-self.camera_y)/4.0).trunc();
                    }
                },
            }
            return;
        }

        // Exact translation of the original cameraLogic() recovered from the
        // decompiled ActionScript for Bank stages (1A/1B/1C).
        let target_x=if self.player.dir>0{125.0}else{475.0};
        self.apply_camera_horizontal_ease(cam,player_x,target_x);

        if self.player.jumping{
            self.camera_y=(cam.height-player_y)/cam.jump;
            self.background_y=(player_y/2.0-cam.height/1.5)/cam.jump-CAM_OFFSET;
        }else if (self.camera_y+player_y-150.0).abs()>1.0{
            let target=(cam.height-player_y)/cam.jump;
            self.camera_y+=((target-self.camera_y)/4.0).trunc();
            self.background_y=((player_y/2.0-cam.height/1.5)/cam.jump).trunc()-CAM_OFFSET;
        }
    }
}


#[cfg(test)]
mod b04_pending_transition_tests {
    use super::{AppScreen,AudioEvent,Game,InputState,LEVEL_X,LEVEL_Y};
    use crate::collision::CollisionMask;
    use crate::stage::{PendingStageEntry,RootProgress,StageId};

    #[test]
    fn level1a_exit_has_exact_fade_stop_cue_and_frozen_root_handoff() {
        let ground=CollisionMask::level1a();
        let mut game=Game::new();
        let mut input=InputState::default();
        game.screen=AppScreen::Playing;
        game.score=1234;
        game.lives=3;
        game.batarangs=17;
        game.health=42; // Stage-local health MUST NOT travel with the root stats.
        game.player.x=7600.0-LEVEL_X;
        game.player.y=520.0-LEVEL_Y;
        game.tick(&mut input,&ground);
        assert_eq!(game.fadeout_tick,Some(0));
        assert!(game.level1a_exit_reached);
        assert_eq!(game.pending_stage_entry(),None);
        assert!(game.take_audio_events().is_empty());
        for i in 1..=38 {
            game.tick(&mut input,&ground);
            assert_eq!(game.fadeout_tick,Some(i));
            assert_eq!(game.pending_stage_entry(),None);
            assert!(game.take_audio_events().is_empty());
        }
        game.tick(&mut input,&ground); // sprite34 frame39 StopSounds
        assert_eq!(game.fadeout_tick,Some(39));
        assert_eq!(game.take_audio_events(),vec![AudioEvent::MusicStop]);
        game.tick(&mut input,&ground); // sprite34 frame40 still draws
        assert_eq!(game.fadeout_tick,Some(40));
        assert!(!game.level1a_complete);
        assert_eq!(game.pending_stage_entry(),None);
        assert!(game.take_audio_events().is_empty());
        game.tick(&mut input,&ground); // dispatcher latches next scene
        assert!(game.level1a_complete);
        assert_eq!(game.screen,AppScreen::Playing);
        assert_eq!(game.active_stage(),StageId::Level1A);
        assert_eq!(game.pending_stage_entry(),Some(PendingStageEntry {
            from:StageId::Level1A,
            to:StageId::Level1B,
            progress:RootProgress{score:1234,lives:3,batarangs:17},
            outgoing_root_sound_id:751,
            incoming_root_sound_id:1076,
        }));
        assert!(game.take_audio_events().is_empty()); // no premature 1B start
        for _ in 0..5 {game.tick(&mut input,&ground);}
        assert_eq!(game.active_stage(),StageId::Level1A);
        assert_eq!(game.fadeout_tick,Some(40));
        assert_eq!(game.health,42);
        assert!(game.take_audio_events().is_empty());
    }

    #[test]
    fn death_restart_does_not_schedule_a_new_stage_or_stop_1a_music() {
        let ground=CollisionMask::level1a();
        let mut game=Game::new();
        let mut input=InputState::default();
        game.screen=AppScreen::Playing;
        game.lives=2;
        game.score=77;
        game.batarangs=9;
        game.fadeout_tick=Some(38);
        game.respawn_after_fade=true;
        game.tick(&mut input,&ground);
        assert_eq!(game.fadeout_tick,Some(39));
        assert!(game.take_audio_events().is_empty());
        game.tick(&mut input,&ground);
        game.tick(&mut input,&ground);
        assert_eq!(game.fadeout_tick,None);
        assert_eq!(game.active_stage(),StageId::Level1A);
        assert_eq!(game.pending_stage_entry(),None);
        assert_eq!((game.score,game.lives,game.batarangs),(77,2,9));
        assert!(game.take_audio_events().is_empty());
    }
}

#[cfg(test)]
mod qa_navigation_tests {
    use super::{AppScreen,Game,InputState,LEVEL_X,LEVEL_Y,LOGICAL_H,VK_ENTER};
    use crate::collision::CollisionMask;

    #[test]
    fn qa_f7_matches_normal_level_entry_after_neutral_gameplay() {
        let ground=CollisionMask::level1a();
        let mut natural=Game::new();
        let mut input=InputState::default();

        // Follow the public title-to-intro and source-derived 41-frame
        // SKIP path rather than forcing the normal game's screen state.
        input.set(VK_ENTER,true);
        natural.tick(&mut input,&ground);
        input.set(VK_ENTER,false);
        assert_eq!(natural.screen,AppScreen::Intro);
        assert!(natural.skip_intro());
        for _ in 0..41 { natural.tick(&mut input,&ground); }
        assert_eq!(natural.screen,AppScreen::Playing);
        assert_eq!(natural.ticks,0);
        for _ in 0..150 { natural.tick(&mut input,&ground); }

        let mut qa=Game::new();
        qa.prepare_level1a_for_qa(&ground);
        assert_eq!(qa.screen,AppScreen::Playing);
        assert_eq!(qa.ticks,150);
        assert_eq!(qa.ticks,natural.ticks);
        assert_eq!(qa.player.state,natural.player.state);
        assert_eq!(qa.player.jumping,natural.player.jumping);
        assert_eq!(qa.player.on_ground,natural.player.on_ground);
        assert_eq!(qa.overlay_frame,natural.overlay_frame);
        assert!((qa.player.x-natural.player.x).abs()<0.001);
        assert!((qa.player.y-natural.player.y).abs()<0.001);
        assert!((qa.camera_x-natural.camera_x).abs()<0.001);
        assert!((qa.camera_y-natural.camera_y).abs()<0.001);

        // These are the same logical stage coordinates used by the legacy
        // and HQ Batman renderers, not guessed screen-space spawn offsets.
        let stage_y=qa.player.y+LEVEL_Y+qa.camera_y;
        let stage_x=qa.player.x+LEVEL_X+qa.camera_x;
        assert!(stage_y>=0.0 && stage_y<LOGICAL_H as f32,
                "QA actor origin offscreen: stage_y={stage_y}");
        assert!(stage_x>=0.0 && stage_x<super::LOGICAL_W as f32,
                "QA actor origin offscreen: stage_x={stage_x}");
    }
}

#[cfg(test)]
mod b13_level1b_stage_activation_tests {
    use super::{
        AppScreen, AudioEvent, Game, InputState, LEVEL1B_PICKUPS,
        OVERLAY_FIGHT_BTNS, OVERLAY_GO_LEFT, OVERLAY_GO_RIGHT,
    };
    use crate::collision::CollisionMask;
    use crate::stage::{PendingStageEntry, RootProgress, StageId};

    #[test]
    fn level1b_start_stage_initializes_state_and_enemies() {
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1B);

        assert_eq!(game.active_stage(), StageId::Level1B);
        assert_eq!(game.pending_stage_entry(), None);
        assert_eq!(game.player.dir, -1);
        assert!((game.player.x - (-506.5)).abs() < 0.001);
        assert!((game.player.y - (-258.0)).abs() < 0.001);
        assert_eq!(game.health, 100);
        assert!(game.bank_goons.is_some());
        assert!(game.bank_biker.is_some());
        assert!(!game.level1b_exit_reached);
        assert!(!game.level1b_complete);
    }

    #[test]
    fn level1b_camera_bounds_and_parameters() {
        let mut game = Game::new();
        game.start_stage(StageId::Level1B);
        let cam = game.stage.descriptor().camera;
        assert_eq!(cam.min_x, -6220.0);
        assert_eq!(cam.max_x, 600.0);
        assert_eq!(cam.height, 125.0);
        assert_eq!(cam.jump, 3.0);
    }

    #[test]
    fn level1b_collects_pickups() {
        let ground = CollisionMask::level1b();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1B);
        let mut input = InputState::default();

        // Position player at pickup 0: (-2068.1, 138.5) in game space
        let origin_x = game.level_origin_x();
        let origin_y = game.level_origin_y();
        game.player.x = LEVEL1B_PICKUPS[0].0 - origin_x;
        game.player.y = LEVEL1B_PICKUPS[0].1 - origin_y;

        let prev_batarangs = game.batarangs;
        let prev_score = game.score;
        game.tick(&mut input, &ground);

        assert!(game.pickups[0]);
        assert_eq!(game.batarangs, prev_batarangs + 5);
        assert_eq!(game.score, prev_score + 5);
        assert!(game.take_audio_events().contains(&AudioEvent::Item));
    }

    #[test]
    fn level1b_checkpoints_trigger_overlays() {
        let ground = CollisionMask::level1b();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1B);
        let mut input = InputState::default();
        let origin_x = game.level_origin_x();
        let origin_y = game.level_origin_y();

        // Checkpoint 01: min_x:98.152, min_y:102.475, max_x:364.689, max_y:398.098 -> OVERLAY_FIGHT_BTNS (75)
        game.player.x = 200.0 - origin_x;
        game.player.y = 200.0 - origin_y;
        game.tick(&mut input, &ground);
        assert_eq!(game.overlay_frame, OVERLAY_FIGHT_BTNS);

        // Checkpoint 02: min_x:364.689, min_y:110.725, max_x:969.362, max_y:406.348 -> OVERLAY_GO_LEFT (10)
        game.player.x = 500.0 - origin_x;
        game.player.y = 200.0 - origin_y;
        game.tick(&mut input, &ground);
        assert_eq!(game.overlay_frame, OVERLAY_GO_LEFT);

        // Checkpoint 03: min_x:-8243.564, min_y:124.725, max_x:-6683.608, max_y:420.348 -> OVERLAY_GO_RIGHT (1)
        game.player.x = -7000.0 - origin_x;
        game.player.y = 200.0 - origin_y;
        game.tick(&mut input, &ground);
        assert_eq!(game.overlay_frame, OVERLAY_GO_RIGHT);
    }

    #[test]
    fn level1b_pit_fall_triggers_fade_and_respawns_at_1b_start() {
        let ground = CollisionMask::level1b();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1B);
        let mut input = InputState::default();

        // Void fall: player y in game space > 400.0
        let origin_y = game.level_origin_y();
        game.player.y = 450.0 - origin_y;
        game.lives = 3;

        game.tick(&mut input, &ground);
        assert_eq!(game.fadeout_tick, Some(0));
        assert_eq!(game.lives, 2);
        assert!(game.respawn_after_fade);

        // Advance through 40-frame fadeout
        for _ in 0..40 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.fadeout_tick, Some(40));

        // Tick 41: advance_level_exit resets game to start of Level 1B
        game.tick(&mut input, &ground);
        assert_eq!(game.fadeout_tick, None);
        assert_eq!(game.active_stage(), StageId::Level1B);
        assert_eq!(game.lives, 2);
        assert!((game.player.x - (-506.5)).abs() < 0.001);
        assert!((game.player.y - (-258.0)).abs() < 0.001);
        assert_eq!(game.health, 100);
    }

    #[test]
    fn level1b_stage_completion_transitions_to_level1c() {
        let ground = CollisionMask::level1b();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1B);
        let mut input = InputState::default();
        game.score = 5000;
        game.lives = 4;
        game.batarangs = 25;

        // Simulate squad completing wave 2
        if let Some(squad) = &mut game.bank_goons {
            squad.respawned = 1;
            squad.e_kills = 8;
        }

        // Next tick routes StageComplete from goon squad
        game.tick(&mut input, &ground);
        assert!(game.level1b_exit_reached);
        assert_eq!(game.fadeout_tick, Some(0));

        // Advance through fadeout to tick 39
        for i in 1..=38 {
            game.tick(&mut input, &ground);
            assert_eq!(game.fadeout_tick, Some(i));
            assert_eq!(game.pending_stage_entry(), None);
        }

        // Tick 39: MusicStop emitted
        game.tick(&mut input, &ground);
        assert_eq!(game.fadeout_tick, Some(39));
        assert_eq!(game.take_audio_events(), vec![AudioEvent::MusicStop]);

        // Tick 40: terminal frame
        game.tick(&mut input, &ground);
        assert_eq!(game.fadeout_tick, Some(40));

        // Tick 41: pending_stage_entry latched targeting Level 1C
        game.tick(&mut input, &ground);
        assert!(game.level1b_complete);
        assert_eq!(game.active_stage(), StageId::Level1B);
        assert_eq!(game.pending_stage_entry(), Some(PendingStageEntry {
            from: StageId::Level1B,
            to: StageId::Level1C,
            progress: RootProgress { score: 5000, lives: 4, batarangs: 25 },
            outgoing_root_sound_id: 1076,
            incoming_root_sound_id: 1252,
        }));
    }
}

#[cfg(test)]
mod b18_penguin_escape_card_tests {
    use super::{AppScreen, AudioEvent, Game, InputState, PlayerState, Shot, VK_SPACE};
    use crate::collision::CollisionMask;
    use crate::penguin::{
        PenguinBoss, PenguinState, LEVEL1C_PICKUP_POINTS, PENGUIN_KILL_SCORE,
    };
    use crate::stage::{PendingStageEntry, RootProgress, StageId};

    #[test]
    fn level1c_boss_defeat_enters_escape_card_with_preserved_progress_and_audio() {
        let ground = CollisionMask::level1c();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1C);
        game.score = 1230;
        game.lives = 4;
        game.batarangs = 12;

        // Collect one Level 1C pickup (+5 batarangs, +5 score, AudioEvent::Item).
        let (px, py) = LEVEL1C_PICKUP_POINTS[0];
        game.player.x = px - game.level_origin_x();
        game.player.y = py - game.level_origin_y();
        let mut input = InputState::default();
        game.tick(&mut input, &ground);
        assert!(game.pickups[0]);
        assert_eq!(game.batarangs, 17);
        assert_eq!(game.score, 1235);
        assert!(game.take_audio_events().contains(&AudioEvent::Item));

        // Put Penguin at 10 HP right in front of Batman and land a punch for +500 & defeat.
        let origin_x = game.level_origin_x();
        let origin_y = game.level_origin_y();
        let (boss_x, boss_y) = {
            let boss = game.penguin_boss.as_mut().expect("boss initialized in Level1C");
            boss.health = 10;
            boss.set_state(PenguinState::Stand);
            boss.dir = -1;
            (boss.x, boss.y)
        };
        game.player.jumping = false;
        game.player.on_ground = true;
        game.player.dx = 0.0;
        game.player.dy = 0.0;
        game.player.x = boss_x - 30.0 - origin_x;
        game.player.y = boss_y - origin_y;
        game.player.dir = 1;
        game.player.state = PlayerState::Punch;
        game.player.state_tick = 1;
        game.player_attacking = true;

        game.tick(&mut input, &ground);
        {
            let boss = game.penguin_boss.as_ref().unwrap();
            assert_eq!(boss.state, PenguinState::Die);
        }
        assert!(game.score >= 1235 + PENGUIN_KILL_SCORE);
        // On the subsequent frame, penguinAI's `health <= 0` branch sets
        // `gotoNext = "card:escape"` and plays `#34` fadeout (`DefeatedTrigger`).
        game.tick(&mut input, &ground);
        assert!(game.level1c_exit_reached);
        assert_eq!(game.fadeout_tick, Some(0));
        assert_eq!(game.take_audio_events(), vec![AudioEvent::Punch, AudioEvent::Bam]);

        // 41-frame fadeout runs before entering card:escape; MusicStop fires on frame 39.
        for i in 1..=38 {
            game.tick(&mut input, &ground);
            assert_eq!(game.fadeout_tick, Some(i));
            assert_eq!(game.screen, AppScreen::Playing);
        }
        game.tick(&mut input, &ground);
        assert_eq!(game.fadeout_tick, Some(39));
        assert_eq!(game.take_audio_events(), vec![AudioEvent::MusicStop]);

        game.tick(&mut input, &ground);
        assert_eq!(game.fadeout_tick, Some(40));
        assert_eq!(game.screen, AppScreen::Playing);

        let expected_score = game.score;
        game.tick(&mut input, &ground);
        assert!(game.level1c_complete);
        assert_eq!(game.screen, AppScreen::EscapeCard);
        assert_eq!(game.escape_card_tick, 0);
        assert_eq!(game.escape_card_fadeout_tick, None);
        assert_eq!(game.score, expected_score);
        assert_eq!(game.lives, 4);
        assert_eq!(game.batarangs, 17);
        assert_eq!(game.take_audio_events(), vec![AudioEvent::IntroStart]);
    }

    #[test]
    fn escape_card_plays_225_frame_timeline_never_loops_and_ends_at_level2a() {
        let ground = CollisionMask::level1c();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1C);
        game.score = 4321;
        game.lives = 3;
        game.batarangs = 9;
        game.level1c_exit_reached = true;
        game.fadeout_tick = Some(40);
        let mut input = InputState::default();
        game.tick(&mut input, &ground);
        assert_eq!(game.screen, AppScreen::EscapeCard);
        let _ = game.take_audio_events();

        // Advance #1267 from frame 0 through frame 224 (225 frames total).
        for tick in 1..224 {
            game.tick(&mut input, &ground);
            assert_eq!(game.escape_card_tick, tick);
            assert_eq!(game.escape_card_fadeout_tick, None);
            assert!(!game.escape_card_complete);
        }

        // Frame 224 triggers `#1267` DoAction: `stop(); _root.gotoNext = "level2a"; _root.fadeout.play();`.
        game.tick(&mut input, &ground);
        assert_eq!(game.escape_card_tick, 224);
        assert_eq!(game.escape_card_fadeout_tick, Some(0));

        // During the 41-frame fadeout, #1267 remains at frame 224 (never loops to 0).
        for f in 1..=38 {
            game.tick(&mut input, &ground);
            assert_eq!(game.escape_card_tick, 224);
            assert_eq!(game.escape_card_fadeout_tick, Some(f));
        }
        game.tick(&mut input, &ground);
        assert_eq!(game.escape_card_fadeout_tick, Some(39));
        assert_eq!(game.take_audio_events(), vec![AudioEvent::IntroStop]);

        game.tick(&mut input, &ground);
        assert_eq!(game.escape_card_fadeout_tick, Some(40));

        // Final fade tick latches end-to-2A with all progress intact and holds.
        game.tick(&mut input, &ground);
        assert!(game.escape_card_complete);
        assert_eq!(game.escape_card_tick, 224);
        assert_eq!(
            game.pending_stage_entry(),
            Some(PendingStageEntry {
                from: StageId::Level1C,
                to: StageId::Level2A,
                progress: RootProgress {
                    score: 4321,
                    lives: 3,
                    batarangs: 9,
                },
                outgoing_root_sound_id: 130,
                incoming_root_sound_id: 1409,
            })
        );

        // Extra ticks must never loop back to frame 0 or re-emit IntroStart.
        for _ in 0..10 {
            game.tick(&mut input, &ground);
            assert_eq!(game.screen, AppScreen::EscapeCard);
            assert_eq!(game.escape_card_tick, 224);
            assert!(game.take_audio_events().is_empty());
        }
    }

    #[test]
    fn escape_card_skip_requires_41_frame_fade_and_routes_laser_electro_plus_batarang_hide() {
        let ground = CollisionMask::level1c();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1C);
        let mut input = InputState::default();

        // Laser hitBox active local frame 9 -> Batman enters PlayerState::Electro (`damage = 5`).
        let boss = game.penguin_boss.as_mut().unwrap();
        boss.set_state(PenguinState::Attack2);
        boss.child_frame = 9;
        boss.dir = -1;
        let hb = boss.laser_game_aabb();
        game.player.x = (hb.0 + hb.2) * 0.5 - game.level_origin_x();
        game.player.y = (hb.1 + hb.3) * 0.5 - game.level_origin_y();
        game.tick(&mut input, &ground);
        assert_eq!(game.player.state, PlayerState::Electro);
        assert_eq!(game.health, 95);

        // Deflected batarang in Attack range removes shot from active projectiles.
        let mut boss2 = PenguinBoss::new();
        boss2.health = 200;
        game.penguin_boss = Some(boss2);
        let bx = game.penguin_boss.as_ref().unwrap().x;
        let by = game.penguin_boss.as_ref().unwrap().y;
        game.shots.push(Shot::new(
            bx + 5.0,
            by - 35.0,
            -1,
        ));
        // Seed until EvaluateBatarang returns Blocked (deterministic RNG trial).
        game.penguin_rng = super::PenguinRng::new(7);
        game.tick(&mut input, &ground);
        assert!(
            game.shots.is_empty() || game.penguin_boss.as_ref().unwrap().health < 200,
            "batarang either blocked & removed or damaged boss"
        );

        // Test EscapeCard skip (#1268 / Space): never bypasses the 41-frame fadeout.
        game.score = 777;
        game.lives = 2;
        game.batarangs = 3;
        game.level1c_exit_reached = true;
        game.fadeout_tick = Some(40);
        game.tick(&mut input, &ground);
        assert_eq!(game.screen, AppScreen::EscapeCard);
        let _ = game.take_audio_events();

        input.set(VK_SPACE, true);
        game.tick(&mut input, &ground);
        input.set(VK_SPACE, false);
        assert_eq!(game.escape_card_fadeout_tick, Some(0));
        assert!(!game.escape_card_complete);

        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        assert!(game.escape_card_complete);
        assert_eq!(
            game.pending_stage_entry().map(|p| (p.to, p.progress.score)),
            Some((StageId::Level2A, 777))
        );
    }
}

#[cfg(test)]
mod b19_bank_milestone_tests {
    use super::{AppScreen, AudioEvent, Game, InputState, LOGICAL_H, LOGICAL_W, PICKUPS, VK_A, VK_ENTER, LEVEL_X, LEVEL_Y};
    use crate::assets::Assets;
    use crate::collision::CollisionMask;
    use crate::render::{self, HQ_H, HQ_W};
    use crate::stage::StageId;
    use crate::surface::RenderSurface;

    #[test]
    fn integrated_bank_chapter_1a_to_1b_to_1c_to_escape_card_and_level2a_handoff() {
        let mut ground = CollisionMask::for_stage(StageId::Level1A);
        let mut game = Game::new();
        let mut input = InputState::default();

        // Title -> Intro -> SKIP fadeout -> Level 1A
        input.set(VK_ENTER, true);
        game.tick(&mut input, &ground);
        input.set(VK_ENTER, false);
        assert_eq!(game.screen, AppScreen::Intro);
        assert!(game.skip_intro());
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.screen, AppScreen::Playing);
        assert_eq!(game.active_stage(), StageId::Level1A);
        let _ = game.take_audio_events();

        // Collect one batarang pickup and trigger Level 1A exit
        game.player.x = PICKUPS[0].0 - LEVEL_X;
        game.player.y = PICKUPS[0].1 - LEVEL_Y;
        game.tick(&mut input, &ground);
        assert!(game.score >= 5);
        assert!(game.batarangs >= 5);
        game.lives = 4;

        game.level1a_exit_reached = true;
        game.fadeout_tick = Some(0);
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        let next = game.consume_pending_stage_entry();
        assert_eq!(next, Some(StageId::Level1B));
        ground = CollisionMask::for_stage(StageId::Level1B);
        assert_eq!(game.active_stage(), StageId::Level1B);
        assert!(game.bank_goons.is_some());
        assert!(game.bank_biker.is_some());
        assert_eq!((game.lives, game.batarangs), (4, 5));
        assert!(game.score >= 5);
        assert!(game.take_audio_events().contains(&AudioEvent::MusicStart));

        // Defeat Wave 1 + Wave 2 goons in Level 1B to trigger Level 1C handoff
        if let Some(squad) = &mut game.bank_goons {
            squad.e_kills = 10;
        }
        game.tick(&mut input, &ground);
        {
            let squad = game.bank_goons.as_ref().expect("1B squad active");
            assert_eq!(squad.respawned, 1);
            assert!(squad.active_count() >= 8);
        }
        if let Some(squad) = &mut game.bank_goons {
            squad.e_kills = 8;
        }
        game.tick(&mut input, &ground);
        assert!(game.level1b_exit_reached);
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        let next_1c = game.consume_pending_stage_entry();
        assert_eq!(next_1c, Some(StageId::Level1C));
        ground = CollisionMask::for_stage(StageId::Level1C);
        assert_eq!(game.active_stage(), StageId::Level1C);
        assert!(game.penguin_boss.is_some());
        assert!(game.bank_goons.is_none());
        assert!(game.bank_biker.is_none());
        assert_eq!((game.lives, game.batarangs), (4, 5));
        assert!(game.take_audio_events().contains(&AudioEvent::MusicStart));

        // Defeat Penguin boss -> EscapeCard -> Level2A pending handoff
        game.player.jumping = false;
        game.player.on_ground = true;
        game.player.dy = 0.0;
        let (bx, by) = {
            let boss = game.penguin_boss.as_mut().expect("1C boss");
            boss.health = 1;
            boss.state = crate::penguin::PenguinState::Stand;
            (boss.x, boss.y)
        };
        let d1c = StageId::Level1C.descriptor();
        game.player.x = bx - d1c.level_origin_game_local.x - 20.0;
        game.player.y = by - d1c.level_origin_game_local.y;
        game.player.dir = 1;
        game.player.state = crate::game::PlayerState::Punch;
        game.player.state_tick = 1;
        game.player_attacking = true;
        let _ = VK_A;
        for _ in 0..45 {
            game.tick(&mut input, &ground);
            if game.fadeout_tick.is_some() {
                break;
            }
        }
        assert!(game.level1c_exit_reached, "Penguin defeat should trigger exit fade");
        for _ in 0..42 {
            game.tick(&mut input, &ground);
            if game.screen == AppScreen::EscapeCard {
                break;
            }
        }
        assert_eq!(game.screen, AppScreen::EscapeCard);
        let score_at_escape = game.score;
        assert!(score_at_escape >= 505);

        assert!(game.skip_escape_card());
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        assert!(game.escape_card_complete);
        let handoff = game.pending_stage_entry().expect("Level2A handoff latched");
        assert_eq!(handoff.from, StageId::Level1C);
        assert_eq!(handoff.to, StageId::Level2A);
        assert_eq!(handoff.progress.score, score_at_escape);
        assert_eq!(handoff.progress.lives, 4);
        // B26+: Level 2A is live: consuming EscapeCard handoff enters StageId::Level2A
        // cleanly while carrying RootProgress and queueing Level2A music.
        let _ = game.take_audio_events();
        assert_eq!(game.consume_pending_stage_entry(), Some(StageId::Level2A));
        assert_eq!(game.stage, StageId::Level2A);
        assert_eq!(game.screen, AppScreen::Playing);
        assert_eq!(game.score, score_at_escape);
        assert_eq!(game.lives, 4);
        assert_eq!(
            game.take_audio_events(),
            vec![AudioEvent::StageTrack(StageId::Level2A), AudioEvent::MusicStart]
        );
    }

    #[test]
    fn integrated_bank_chapter_renders_legacy_and_hq_across_1b_1c_and_escape_card() {
        let mut assets = Assets::load();
        let mut legacy = RenderSurface::new(LOGICAL_W, LOGICAL_H);
        let mut base = RenderSurface::new(LOGICAL_W, LOGICAL_H);
        let mut hq = RenderSurface::new(HQ_W, HQ_H);

        let mut game_1a = Game::new();
        game_1a.screen = AppScreen::Playing;
        game_1a.ticks = 10;
        render::render(&mut legacy, &game_1a, &assets);
        let pixels_1a = legacy.pixels.clone();

        // Stage 1B render check (Legacy + HQ)
        let mut game_1b = Game::new();
        game_1b.start_stage(StageId::Level1B);
        game_1b.screen = AppScreen::Playing;
        game_1b.ticks = 10;
        assets.load_stage(StageId::Level1B);
        render::render(&mut legacy, &game_1b, &assets);
        assert_ne!(legacy.pixels, pixels_1a, "Level 1B must differ visually from Level 1A");
        assert!(legacy.pixels.iter().any(|&p| (p & 0x00ff_ffff) != 0));
        render::render_high_quality(&mut base, &mut hq, &game_1b, &assets);
        assert!(hq.pixels.iter().any(|&p| (p & 0x00ff_ffff) != 0));

        // Stage 1C render check (Legacy + HQ)
        let mut game_1c = Game::new();
        game_1c.start_stage(StageId::Level1C);
        game_1c.screen = AppScreen::Playing;
        game_1c.ticks = 10;
        assets.load_stage(StageId::Level1C);
        render::render(&mut legacy, &game_1c, &assets);
        assert_ne!(legacy.pixels, pixels_1a);
        assert!(legacy.pixels.iter().any(|&p| (p & 0x00ff_ffff) != 0));
        render::render_high_quality(&mut base, &mut hq, &game_1c, &assets);
        assert!(hq.pixels.iter().any(|&p| (p & 0x00ff_ffff) != 0));

        // Escape card render check across frames 0 and 112 (HQ + Legacy)
        let mut game_esc = Game::new();
        game_esc.screen = AppScreen::EscapeCard;
        game_esc.escape_card_tick = 0;
        render::render(&mut legacy, &game_esc, &assets);
        let esc0 = legacy.pixels.clone();
        game_esc.escape_card_tick = 112;
        render::render(&mut legacy, &game_esc, &assets);
        assert_ne!(legacy.pixels, esc0, "Escape card must animate between frame 0 and 112");
        render::render_high_quality(&mut base, &mut hq, &game_esc, &assets);
        assert!(hq.pixels.iter().any(|&p| (p & 0x00ff_ffff) != 0));
    }
}

#[cfg(test)]
mod b21_labs2a_camera_ground_tests {
    use super::{AppScreen, Game, InputState, VK_LEFT, VK_RIGHT, VK_SPACE};
    use crate::collision::CollisionMask;
    use crate::stage::{labs2a, LabsCameraMode, StageId};

    #[test]
    fn labs2a_spawn_camera_logic2_tracks_shaft_descent_and_clamps_left_wall() {
        let ground = CollisionMask::for_stage(StageId::Level2A);
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2A);

        assert_eq!(game.labs_camera_mode(), LabsCameraMode::CameraLogic2);
        assert_eq!(game.cam_height(), 275.0);
        assert_eq!(game.player.dir, -1);
        assert_eq!(game.player.dy, 3.0);

        let desc = StageId::Level2A.descriptor();
        let gx0 = game.player.x + desc.level_origin_game_local.x;
        let gy0 = game.player.y + desc.level_origin_game_local.y;
        assert!((gx0 - 227.2).abs() < 0.01);
        assert!((gy0 - 115.4).abs() < 0.01);
        assert!((game.camera_y - (275.0 - gy0)).abs() < 0.01);

        // Glide straight down inside the entry elevator shaft while steering left against wall/camMin=200.
        let mut input = InputState::default();
        for _ in 0..800 {
            input.held[VK_SPACE] = true;
            input.held[VK_LEFT] = true;
            game.tick(&mut input, &ground);
            if !game.on_platform && game.player.on_ground && !game.player.jumping {
                break;
            }
        }
        assert!(game.player.on_ground && !game.player.jumping, "Batman should land cleanly at bottom of entry shaft");

        let landed_gx = game.player.x + desc.level_origin_game_local.x;
        let landed_gy = game.player.y + desc.level_origin_game_local.y;
        assert!(landed_gx >= 162.0 && landed_gx <= 240.0, "left shaft wall should hold Batman around 162..240, got {landed_gx}");
        assert!((landed_gy - (2648.2 - 75.0)).abs() <= 5.0, "expected landing atop 2648.2 shaft floor, got {landed_gy}");
        assert!((game.camera_y - (275.0 - landed_gy)).abs() < 0.01, "cameraLogic2 must follow vertical floor depth across 2500px shaft");

        // At landed_gx <= cam_min (200), further horizontal camera ease must freeze.
        let cam_before = game.camera_x;
        input.held[VK_SPACE] = false;
        for _ in 0..5 {
            input.held[VK_LEFT] = true;
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.camera_x, cam_before, "camera_x must clamp when player_x <= camMin(200)");
    }

    #[test]
    fn labs2a_camera_triggers_switch_camera_logic2_and_3_and_respect_airborne_gate() {
        let ground = CollisionMask::for_stage(StageId::Level2A);
        let desc = StageId::Level2A.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2A);

        // Place Batman grounded inside camera_01 (gx=400, gy=2573.2).
        game.player.x = 400.0 - desc.level_origin_game_local.x;
        game.player.y = 2573.2 - desc.level_origin_game_local.y;
        game.player.dy = 0.0;
        game.player.jumping = false;
        game.player.on_ground = true;

        let mut input = InputState::default();
        game.tick(&mut input, &ground);
        assert_eq!(game.labs_camera_mode(), LabsCameraMode::CameraLogic2);
        assert_eq!(game.cam_height(), 275.0);

        // Jump right across camera_02 boundary while truly airborne inside its Y box -> trigger must NOT fire while jumping!
        game.player.x = 620.0 - desc.level_origin_game_local.x;
        game.player.y = 2450.0 - desc.level_origin_game_local.y;
        game.player.dy = -10.0;
        game.player.jumping = true;
        game.player.on_ground = false;
        game.tick(&mut input, &ground);
        assert_eq!(game.labs_camera_mode(), LabsCameraMode::CameraLogic2, "camera_02 must ignore overlapping airborne player");

        // Land and walk right grounded inside camera_02 -> switches to cameraLogic3 with targetX=150 and converges camera_y+player_y -> 250.
        game.player.y = 2573.2 - desc.level_origin_game_local.y;
        game.player.dy = 0.0;
        game.player.jumping = false;
        game.player.on_ground = true;
        for _ in 0..10 {
            input.held[VK_RIGHT] = true;
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.labs_camera_mode(), LabsCameraMode::CameraLogic3);
        let gy = game.player.y + desc.level_origin_game_local.y;
        assert!((game.camera_y + gy - 250.0).abs() < 0.25, "cameraLogic3 settled screen Y should converge to ~250, got {}", game.camera_y + gy);

        // Airborne inside cameraLogic3 eases camera_y by 1/4 only when |(camera_y + player_y) - 150| > 1.
        let cam_y_before = game.camera_y;
        game.player.y -= 120.0;
        game.player.jumping = true;
        input.held[VK_RIGHT] = false;
        game.tick(&mut input, &ground);
        assert_ne!(game.camera_y, cam_y_before);

        // Walking grounded into camera_04 (gx ~ 2650) switches back to cameraLogic2 (camHeight = 275).
        game.player.x = 2650.0 - desc.level_origin_game_local.x;
        game.player.y = 2573.2 - desc.level_origin_game_local.y;
        game.player.dy = 0.0;
        game.player.jumping = false;
        game.tick(&mut input, &ground);
        assert_eq!(game.labs_camera_mode(), LabsCameraMode::CameraLogic2);
        assert_eq!(game.cam_height(), 275.0);

        // Platform mode in cameraLogic2 centers on 300 + (player_x - currentPlatform_x).
        game.set_platform_state(true, 2600.0);
        game.camera_x = -2300.0;
        game.tick(&mut input, &ground);
        // With player_x=2650 and platform_x=2600, targetX=350; screen x = 350 -> delta=0.
        assert!((game.camera_x - (-2300.0)).abs() < 1.0);

        // Verify all 10 camera zones match alternating source assignment.
        let mut l2 = 0usize;
        let mut l3 = 0usize;
        for c in labs2a::CAMERAS {
            match c.camera_mode() {
                LabsCameraMode::CameraLogic2 => l2 += 1,
                LabsCameraMode::CameraLogic3 => l3 += 1,
            }
        }
        assert_eq!((l2, l3), (5, 5));
    }
}

#[cfg(test)]
mod b22_labs2a_door_tests {
    use super::{AppScreen, AudioEvent, Game, InputState};
    use crate::collision::CollisionMask;
    use crate::stage::{labs2a, StageId};

    #[test]
    fn labs2a_initializes_18_closed_doors_and_leaves_bank_stages_empty() {
        let mut game = Game::new();
        assert!(game.labs_doors.is_empty());

        game.start_stage(StageId::Level2A);
        assert_eq!(game.labs_doors.len(), 18);
        assert!(game.labs_doors.iter().all(|d| d.frame == 0 && !d.playing));

        game.start_stage(StageId::Level1A);
        assert!(game.labs_doors.is_empty());
    }

    #[test]
    fn labs2a_door_opens_emits_sound_holds_open_and_closes_on_exit() {
        let ground = CollisionMask::for_stage(StageId::Level2A);
        let mut game = Game::new();
        game.start_stage(StageId::Level2A);
        game.screen = AppScreen::Playing;

        // Place Batman directly centered on doorway gx=614, gy=2573 where BOTH
        // door_01 (gx<=725.41) and door_02 (gx>=503.34) sensors overlap Batman simultaneously!
        game.player.x = 614.0 - game.level_origin_x();
        game.player.y = 2573.0 - game.level_origin_y();
        game.player.jumping = false;
        game.player.on_ground = true;

        let mut input = InputState::default();
        game.tick(&mut input, &ground);
        assert_eq!(game.labs_doors[0].frame, 1);
        assert_eq!(game.labs_doors[1].frame, 1);
        assert!(game.labs_doors[0].playing);
        let door_sounds = game
            .take_audio_events()
            .into_iter()
            .filter(|e| *e == AudioEvent::DoorOpen)
            .count();
        assert_eq!(door_sounds, 2, "paired doors 0 & 1 must both emit DoorOpen sound #1323 on frame 1");

        // Advance 8 ticks -> frame reaches 9 (open) and Stop() halts playback.
        for _ in 0..8 {
            game.tick(&mut input, &ground);
        }
        assert_eq!((game.labs_doors[0].frame, game.labs_doors[0].playing), (9, false));
        assert_eq!((game.labs_doors[1].frame, game.labs_doors[1].playing), (9, false));

        // While still overlapping the doorway sensor, doors must stay open at frame 9.
        for _ in 0..4 {
            game.tick(&mut input, &ground);
        }
        assert_eq!((game.labs_doors[0].frame, game.labs_doors[0].playing), (9, false));

        // Move Batman away outside all door sensors; doors advance 10..19 -> 0 (closed).
        game.player.x = 200.0 - game.level_origin_x();
        game.player.y = 2573.0 - game.level_origin_y();
        game.tick(&mut input, &ground);
        assert_eq!((game.labs_doors[0].frame, game.labs_doors[0].playing), (10, true));

        for _ in 0..10 {
            game.tick(&mut input, &ground);
        }
        assert_eq!((game.labs_doors[0].frame, game.labs_doors[0].playing), (0, false));
        assert_eq!((game.labs_doors[1].frame, game.labs_doors[1].playing), (0, false));
        assert_eq!(labs2a::DOOR_JAMBS.len(), 18);
    }
}

#[cfg(test)]
mod b23_labs2a_elevator_tests {
    use super::{AppScreen, Game, GLOBAL_GRAVITY, InputState, VK_SPACE};
    use crate::collision::CollisionMask;
    use crate::stage::{labs2a, StageId};

    #[test]
    fn labs2a_initializes_3_elevators_and_drives_downward_ride_to_limit() {
        let ground = CollisionMask::for_stage(StageId::Level2A);
        let mut game = Game::new();
        game.start_stage(StageId::Level2A);
        game.screen = AppScreen::Playing;

        assert_eq!(game.labs_elevators.len(), 3);
        assert_eq!(labs2a::ELEVATORS[0].limit_y, 2685);
        assert!(game.labs_elevators.iter().all(|e| e.active && !e.moving && e.dy == 0.0));

        // Let Batman drop onto elevator_01_2685 (y=429.90, x=308.95) and verify lockstep ride.
        let mut input = InputState::default();
        let mut rode_down = false;
        for _ in 0..25 {
            game.tick(&mut input, &ground);
            if game.on_platform && !game.player.jumping && (game.labs_elevators[0].dy - 12.0).abs() < 0.01 {
                rode_down = true;
                assert_eq!(game.gravity, 0.0, "gravity must zero out while lockstep riding elevator");
                assert!((game.current_platform_x - 308.95).abs() < 0.01);
                break;
            }
        }
        assert!(rode_down, "Batman must board elevator_01_2685 at spawn shaft and descend at dy=12");

        // Ride until limit=2685 stops the elevator (`delete onEnterFrame` -> active=false).
        for _ in 0..220 {
            game.tick(&mut input, &ground);
            if !game.labs_elevators[0].active {
                break;
            }
        }
        let e0 = game.labs_elevators[0];
        assert!(!e0.active && !e0.moving && e0.dy == 0.0);
        assert!((e0.y - 2685.0).abs() < 0.01);
        assert!(!game.on_platform);
        assert_eq!(game.gravity, GLOBAL_GRAVITY);
    }

    #[test]
    fn labs2a_elevator_jump_off_and_upward_branch_match_avm1_formulas() {
        let ground = CollisionMask::for_stage(StageId::Level2A);
        let mut game = Game::new();
        game.start_stage(StageId::Level2A);
        game.screen = AppScreen::Playing;

        // Place Batman directly atop elevator_02_3480 (x=2863.1, y=2706.25, limit=3480).
        let e1 = labs2a::ELEVATORS[1];
        game.player.x = e1.x - game.level_origin_x();
        game.player.y = (e1.y - 95.0) - game.level_origin_y();
        game.player.jumping = false;
        game.player.on_ground = true;

        let mut input = InputState::default();
        game.tick(&mut input, &ground);
        assert!(game.on_platform && (game.labs_elevators[1].dy - 12.0).abs() < 0.01);

        // Press Jump -> triggers `-36 + dy/3 == -32` launch velocity and restores globalGravity.
        input.pressed[VK_SPACE] = true;
        input.held[VK_SPACE] = true;
        game.tick(&mut input, &ground);
        assert!(!game.on_platform);
        assert_eq!(game.gravity, GLOBAL_GRAVITY);
        assert!((game.player.dy - (-36.0 + 12.0 / 3.0)).abs() < 0.01);

        // Verify upward branch (`y >= limit` -> player._y -= 32, dy = -12, jump-off = -40):
        // Simulate starting elevator_01 below limit=2685 in unobstructed air (Level 2A ground is
        // solid beneath shaft 1's y=2685 floor, whereas Level 2B has upward shafts in open air).
        let open_air = CollisionMask::level1b(); // max y = 527, so y~2700 is empty air
        let mut up_game = Game::new();
        up_game.start_stage(StageId::Level2A);
        up_game.screen = AppScreen::Playing;
        up_game.labs_elevators[0].y = 2750.0;
        up_game.player.x = 308.95 - up_game.level_origin_x();
        up_game.player.y = (2750.0 - 75.0) - up_game.level_origin_y();
        up_game.player.dy = 0.0;
        up_game.player.jumping = false;
        let mut neutral = InputState::default();
        up_game.tick(&mut neutral, &open_air);
        assert!(up_game.on_platform && (up_game.labs_elevators[0].dy - (-12.0)).abs() < 0.01);
        up_game.tick(&mut neutral, &open_air);
        let expected_gy = (up_game.labs_elevators[0].y + 12.0) - 75.0 - 40.0;
        assert!(((up_game.player.y + up_game.level_origin_y()) - expected_gy).abs() < 0.01);

        let mut jump = InputState::default();
        jump.pressed[VK_SPACE] = true;
        up_game.tick(&mut jump, &open_air);
        assert!(!up_game.on_platform);
        assert!((up_game.player.dy - (-36.0 + (-12.0) / 3.0)).abs() < 0.01);
    }
}

#[cfg(test)]
mod b24_labs2a_enemies_tests {
    use super::*;
    use crate::bank_goons::{GoonFamily, GoonState};
    use crate::collision::CollisionMask;
    use crate::labs_bird::BirdState;
    use crate::stage::{labs2a, StageId};

    #[test]
    fn labs2a_initializes_9_goons_1365_and_inert_eagle1_with_stage_collision() {
        let ground = CollisionMask::for_stage(StageId::Level2A);
        let mut game = Game::new();
        game.start_stage(StageId::Level2A);
        game.screen = AppScreen::Playing;

        let squad = game.bank_goons.as_ref().expect("Labs 2A must spawn 9 goons");
        assert_eq!(squad.goons.len(), 9);
        assert!(!squad.enable_wave2_respawn);
        for (idx, goon) in squad.goons.iter().enumerate() {
            assert_eq!(goon.family, GoonFamily::LabsC);
            assert_eq!(goon.stage_id, StageId::Level2A);
            assert_eq!((goon.health, goon.strength, goon.dir), (70, 10, 1));
            assert!((goon.speed - 6.0).abs() < 0.01);
            assert!((goon.scale - labs2a::GOONS[idx].sx).abs() < 1e-4);
        }

        assert_eq!(game.labs_eagles.len(), 1);
        let eagle = &game.labs_eagles[0];
        assert!(!eagle.ai_attached);
        assert_eq!(eagle.state, BirdState::Fly);
        assert_eq!((eagle.x, eagle.y), (1388.0, -163.8));

        // Position Batman next to goon2 (1574.85, 2656.35) at range=74.85 (>=50) and verify combat + zero wave2 respawn
        game.player.x = 1500.0 - game.level_origin_x();
        game.player.y = (2656.35 - 75.0) - game.level_origin_y();
        game.player.jumping = false;
        game.player.on_ground = true;

        let mut neutral = InputState::default();
        game.tick(&mut neutral, &ground);
        assert_eq!(game.bank_goons.as_ref().unwrap().goons[0].state, GoonState::Stand);

        // Defeat goon2 with batarang shots (`5` dmg x 14 = 70 HP; tick_stage_enemies runs before update_shots)
        for _ in 0..14 {
            let g0 = game.bank_goons.as_ref().unwrap().goons[0].clone();
            game.bank_goons.as_mut().unwrap().goons[0].set_state(GoonState::Stand);
            game.shots.clear();
            game.shots.push(Shot::new(g0.x, g0.y - 30.0, 1));
            game.tick(&mut neutral, &ground);
        }
        let g0_after = &game.bank_goons.as_ref().unwrap().goons[0];
        assert_eq!(g0_after.state, GoonState::Die);
        assert_eq!(g0_after.health, 0);
        assert!(game.score >= 100);
        assert!(!game.bank_goons.as_ref().unwrap().is_wave2_active());
        assert!(game.fadeout_tick.is_none());
    }

    #[test]
    fn b25_labs2a_pickups_health_and_checkpoints_match_avm1() {
        let mut game = Game::new();
        let ground = CollisionMask::for_stage(StageId::Level2A);
        let desc = StageId::Level2A.descriptor();
        game.start_stage(StageId::Level2A);
        game.screen = AppScreen::Playing;
        assert_eq!(game.pickups.len(), 9);
        assert!(!game.labs_health_collected);

        // 1. Collect all 9 item_br* batarang pickups (+5 batarangs, +5 score, AudioEvent::Item each).
        for (i, &p) in crate::stage::labs2a::BATARANG_PICKUPS.iter().enumerate() {
            game.player.x = p.x - desc.level_origin_game_local.x;
            game.player.y = p.y - desc.level_origin_game_local.y;
            game.collect_pickups();
            assert!(game.pickups[i], "item_br {} must collect on overlap", p.name);
        }
        assert_eq!(game.batarangs, 45);
        assert_eq!(game.score, 45);
        let item_count = game
            .take_audio_events()
            .into_iter()
            .filter(|e| *e == AudioEvent::Item)
            .count();
        assert_eq!(item_count, 9);

        // 2. Collect health01 (`lifeLogic`): sets health = 100, score += 50, plays AudioEvent::Item once.
        let h = crate::stage::labs2a::HEALTH_PICKUPS[0];
        game.health = 40;
        game.player.x = h.x - desc.level_origin_game_local.x;
        game.player.y = h.y - desc.level_origin_game_local.y;
        game.collect_pickups();
        assert!(game.labs_health_collected);
        assert_eq!(game.health, 100);
        assert_eq!(game.score, 95);
        assert_eq!(game.take_audio_events(), vec![AudioEvent::Item]);
        game.health = 70;
        game.collect_pickups();
        assert_eq!(game.health, 70);
        assert_eq!(game.score, 95);

        // 3. checkpoint_2a_01 ("findLab", frame 66) is gated on levelTitle finishing (ticks >= 99).
        let cp01 = crate::stage::labs2a::CHECKPOINTS[0];
        let (cx, cy, _, _) = cp01.game_bounds();
        game.player.x = (cx + 40.0) - desc.level_origin_game_local.x;
        game.player.y = (cy + 40.0) - desc.level_origin_game_local.y;
        game.ticks = 50;
        game.update_tutorial_checkpoints();
        assert_eq!(game.overlay_frame, super::OVERLAY_BLANK);
        game.ticks = 99;
        game.update_tutorial_checkpoints();
        assert_eq!(game.overlay_frame, super::OVERLAY_FIND_LAB);

        // 4. checkpoint_2a_02 ("glidedown", frame 39) triggers unconditionally on overlap.
        let cp02 = crate::stage::labs2a::CHECKPOINTS[2];
        let (x2, y2, _, _) = cp02.game_bounds();
        game.player.x = (x2 + 40.0) - desc.level_origin_game_local.x;
        game.player.y = (y2 + 40.0) - desc.level_origin_game_local.y;
        game.update_tutorial_checkpoints();
        assert_eq!(game.overlay_frame, super::OVERLAY_GLIDE_DOWN);

        // 5. Swish SFX fires when throwing a batarang on Level 2A.
        let _ = game.take_audio_events();
        let mut throw = InputState::default();
        throw.set(super::VK_A, true);
        game.tick(&mut throw, &ground);
        assert!(game.take_audio_events().contains(&AudioEvent::Swish));
    }
}

#[cfg(test)]
mod b26_tv_card_tests {
    use super::*;
    use crate::assets::Assets;
    use crate::collision::CollisionMask;
    use crate::render::{self, HQ_H, HQ_W};
    use crate::stage::StageId;
    use crate::surface::RenderSurface;

    #[test]
    fn tv_card_auto_fades_at_frame_151_continues_to_184_and_latches_level2b_pending() {
        let ground = CollisionMask::for_stage(StageId::Level2A);
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2A);
        game.score = 777;
        game.lives = 4;
        game.batarangs = 12;

        // Overlap `checkpoint_2a_tv` to trigger 41-frame fadeout -> MusicStop@39 -> TvCard@40.
        let tv_cp = crate::stage::labs2a::CHECKPOINTS
            .iter()
            .find(|c| c.name == "checkpoint_2a_tv")
            .expect("checkpoint_2a_tv exists");
        let (x, y, _, _) = tv_cp.game_bounds();
        let desc = StageId::Level2A.descriptor();
        game.player.x = (x + 20.0) - desc.level_origin_game_local.x;
        game.player.y = (y + 20.0) - desc.level_origin_game_local.y;
        let _ = game.take_audio_events();
        let mut input = InputState::default();
        game.tick(&mut input, &ground);
        assert!(game.level2a_exit_reached);
        assert_eq!(game.fadeout_tick, Some(0));

        let mut stopped_music = false;
        let mut started_intro = false;
        for _ in 0..42 {
            game.tick(&mut input, &ground);
            let evs = game.take_audio_events();
            if evs.contains(&AudioEvent::MusicStop) {
                stopped_music = true;
            }
            if evs.contains(&AudioEvent::IntroStart) {
                started_intro = true;
            }
            if game.screen == AppScreen::TvCard {
                break;
            }
        }
        assert!(stopped_music);
        assert!(started_intro);
        assert_eq!(game.screen, AppScreen::TvCard);
        assert_eq!(game.tv_card_tick, 0);
        assert_eq!(game.tv_card_fadeout_tick, None);

        // Frame 0..150 plays with no fadeout; frame 151 triggers `#34` fadeout while #1479 continues.
        for _ in 0..150 {
            game.tick(&mut input, &ground);
            assert_eq!(game.tv_card_fadeout_tick, None);
        }
        assert_eq!(game.tv_card_tick, 150);
        game.tick(&mut input, &ground);
        assert_eq!(game.tv_card_tick, 151);
        assert_eq!(game.tv_card_fadeout_tick, Some(0));
        assert!(!game.tv_card_complete);

        let mut intro_stopped = false;
        for step in 0..41 {
            game.tick(&mut input, &ground);
            let evs = game.take_audio_events();
            if evs.contains(&AudioEvent::IntroStop) {
                intro_stopped = true;
            }
            if step < 40 {
                assert!(!game.tv_card_complete);
            }
        }
        assert!(intro_stopped);
        assert!(game.tv_card_complete);
        // `#1479` continued animating during fadeout up to terminal frame 184 and stopped there.
        assert_eq!(game.tv_card_tick, 184);
        assert_eq!(game.tv_card_fadeout_tick, Some(40));

        let pending = game.pending_stage_entry().expect("Level2B handoff latched");
        assert_eq!(pending.from, StageId::Level2A);
        assert_eq!(pending.to, StageId::Level2B);
        assert_eq!(pending.outgoing_root_sound_id, 130);
        assert_eq!(pending.progress.score, 777);
        assert_eq!(pending.progress.lives, 4);
        assert_eq!(pending.progress.batarangs, 12);
        // B30 activates StageId::Level2B live stage transition, audio, and 10 pickups.
        let _ = game.take_audio_events();
        assert_eq!(game.consume_pending_stage_entry(), Some(StageId::Level2B));
        assert_eq!(game.active_stage(), StageId::Level2B);
        assert_eq!(game.screen, AppScreen::Playing);
        assert_eq!(game.pickups.len(), 10);
        assert_eq!((game.score, game.lives, game.batarangs), (777, 4, 12));
        assert_eq!(
            game.take_audio_events(),
            vec![AudioEvent::StageTrack(StageId::Level2B), AudioEvent::MusicStart]
        );
    }

    #[test]
    fn tv_card_skip_requires_41_frame_fade_and_renders_legacy_and_hq3x() {
        let assets = Assets::load();
        assert_eq!(assets.common.tv_card_frames.len(), 185);
        let mut ground = CollisionMask::for_stage(StageId::Level1C);
        let mut game = Game::new();
        game.screen = AppScreen::EscapeCard;
        game.escape_card_tick = 224;
        let mut input = InputState::default();
        assert!(game.skip_escape_card());
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.consume_pending_stage_entry(), Some(StageId::Level2A));
        ground = CollisionMask::for_stage(StageId::Level2A);

        // Trigger checkpoint_2a_tv -> TvCard -> early skip (#1480) still runs 41-frame fadeout.
        let tv_cp = crate::stage::labs2a::CHECKPOINTS
            .iter()
            .find(|c| c.name == "checkpoint_2a_tv")
            .unwrap();
        let (x, y, _, _) = tv_cp.game_bounds();
        let desc = StageId::Level2A.descriptor();
        game.player.x = (x + 20.0) - desc.level_origin_game_local.x;
        game.player.y = (y + 20.0) - desc.level_origin_game_local.y;
        for _ in 0..42 {
            game.tick(&mut input, &ground);
            if game.screen == AppScreen::TvCard {
                break;
            }
        }
        assert_eq!(game.screen, AppScreen::TvCard);

        let mut legacy = RenderSurface::new(LOGICAL_W, LOGICAL_H);
        let mut base = RenderSurface::new(LOGICAL_W, LOGICAL_H);
        let mut hq = RenderSurface::new(HQ_W, HQ_H);

        render::render(&mut legacy, &game, &assets);
        let pixels_000 = legacy.pixels.clone();
        for _ in 0..110 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.tv_card_tick, 110);
        render::render(&mut legacy, &game, &assets);
        assert_ne!(legacy.pixels, pixels_000, "TvCard frame 110 must visually differ from frame 0");

        render::render_high_quality(&mut base, &mut hq, &game, &assets);
        let hq_110 = hq.pixels.clone();
        assert!(hq_110.iter().any(|&p| (p & 0x00ff_ffff) != 0));

        assert!(game.skip_tv_card());
        assert!(!game.skip_tv_card(), "duplicate skip ignored while fading out");
        for _ in 0..20 {
            game.tick(&mut input, &ground);
        }
        render::render_high_quality(&mut base, &mut hq, &game, &assets);
        assert_ne!(hq.pixels, hq_110, "HQ fadeout must dim TvCard");
        for _ in 0..21 {
            game.tick(&mut input, &ground);
        }
        assert!(game.tv_card_complete);
        assert_eq!(
            game.pending_stage_entry().map(|p| p.to),
            Some(StageId::Level2B)
        );
    }
}

#[cfg(test)]
mod b28_labs2b_doors_elevators_cameras_tests {
    use super::{AppScreen, AudioEvent, Game, InputState, VK_SPACE};
    use crate::collision::CollisionMask;
    use crate::stage::{labs2b, LabsCameraMode, StageId};

    #[test]
    fn labs2b_initializes_16_closed_doors_and_3_elevators() {
        let mut game = Game::new();
        game.start_stage(StageId::Level2B);
        assert_eq!(game.labs_doors.len(), 16);
        assert_eq!(labs2b::DOOR_JAMBS.len(), 16);
        assert!(game.labs_doors.iter().all(|d| d.frame == 0 && !d.playing));
        assert_eq!(game.labs_elevators.len(), 3);
        for (i, &e) in labs2b::ELEVATORS.iter().enumerate() {
            assert_eq!(game.labs_elevators[i].y, e.y);
            assert_eq!(game.labs_elevators[i].dy, 0.0);
            assert!(game.labs_elevators[i].active);
            assert!(!game.labs_elevators[i].moving);
            assert!(e.y > e.limit_y as f32, "{} must climb upward", e.name);
        }

        game.start_stage(StageId::Level1A);
        assert!(game.labs_doors.is_empty());
        assert!(game.labs_elevators.is_empty());
    }

    #[test]
    fn labs2b_door_opens_emits_sound_holds_open_and_closes_on_exit() {
        let ground = CollisionMask::for_stage(StageId::Level2B);
        let desc = StageId::Level2B.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2B);

        // Position Batman overlapping `door_16` / `door_17` (gx=4968, gy=7035.35) near spawn floor.
        let door = labs2b::DOORS[2];
        assert_eq!(door.name, "door_16");
        game.player.x = door.x - desc.level_origin_game_local.x;
        game.player.y = 7060.0 - desc.level_origin_game_local.y;
        game.player.dy = 0.0;
        game.player.jumping = false;
        game.player.on_ground = true;

        let mut input = InputState::default();
        game.tick(&mut input, &ground);
        assert_eq!(game.labs_doors[2].frame, 1);
        assert!(game.labs_doors[2].playing);
        assert!(game.audio_events.contains(&AudioEvent::DoorOpen));

        for _ in 0..8 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.labs_doors[2].frame, 9);
        assert!(!game.labs_doors[2].playing);

        // Staying inside keeps door held open at frame 9; leaving closes 9 -> 19 -> 0.
        game.tick(&mut input, &ground);
        assert_eq!(game.labs_doors[2].frame, 9);

        game.player.x = (door.x - 400.0) - desc.level_origin_game_local.x;
        game.tick(&mut input, &ground);
        assert_eq!(game.labs_doors[2].frame, 10);
        assert!(game.labs_doors[2].playing);

        for _ in 0..10 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.labs_doors[2].frame, 0);
        assert!(!game.labs_doors[2].playing);
    }

    #[test]
    fn labs2b_three_up_elevators_mount_carry_up_jump_off_and_clamp_at_limits() {
        let ground = CollisionMask::for_stage(StageId::Level2B);
        let desc = StageId::Level2B.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;

        for (idx, &elev) in labs2b::ELEVATORS.iter().enumerate() {
            game.start_stage(StageId::Level2B);
            game.player.x = elev.x - desc.level_origin_game_local.x;
            game.player.y = (elev.y - 30.0) - desc.level_origin_game_local.y;
            game.player.dy = 0.0;
            game.player.jumping = false;
            game.player.on_ground = true;

            let mut input = InputState::default();
            game.tick(&mut input, &ground);
            assert!(game.labs_elevators[idx].moving, "{} should start moving", elev.name);
            assert_eq!(game.labs_elevators[idx].dy, -12.0, "{} should climb UP (-12)", elev.name);
            assert_eq!(game.current_platform_idx, Some(idx));

            let y_after_mount = game.labs_elevators[idx].y;
            game.tick(&mut input, &ground);
            assert!(
                game.labs_elevators[idx].y < y_after_mount,
                "{} must ascend upward",
                elev.name
            );

            // Jump off middle elevator (`#1330`) and verify `-36 + dy/3` = -40 impulse.
            if idx == 1 {
                input.pressed[VK_SPACE] = true;
                input.held[VK_SPACE] = true;
                game.tick(&mut input, &ground);
                assert!(!game.on_platform);
                assert_eq!(game.current_platform_idx, None);
                assert!((game.player.dy - (-40.0)).abs() < 1e-4);
                continue;
            }

            // Otherwise ride across `limit_y` and verify clamp + `delete onEnterFrame` (`active = false`) on the settling tick.
            let limit = elev.limit_y as f32;
            game.labs_elevators[idx].y = limit + 6.0;
            game.player.y = (limit - 69.0) - desc.level_origin_game_local.y;
            game.tick(&mut input, &ground);
            game.tick(&mut input, &ground);
            assert_eq!(game.labs_elevators[idx].y, limit);
            assert_eq!(game.labs_elevators[idx].dy, 0.0);
            assert!(!game.labs_elevators[idx].moving);
            assert!(!game.labs_elevators[idx].active);
            assert!(!game.on_platform);
        }
    }

    #[test]
    fn labs2b_cameras_use_550_height_offset_respect_airborne_gate_and_clamp_at_bounds() {
        let ground = CollisionMask::for_stage(StageId::Level2B);
        let desc = StageId::Level2B.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2B);

        // Spawn starts in CameraLogic2 until grounded inside `camera_09`. Airborne in `camera_09` must ignore trigger.
        game.player.x = 4600.0 - desc.level_origin_game_local.x;
        game.player.y = 7000.0 - desc.level_origin_game_local.y;
        game.player.dy = -5.0;
        game.player.jumping = true;
        game.player.on_ground = false;
        let mut input = InputState::default();
        game.tick(&mut input, &ground);
        assert_eq!(game.labs_camera_mode(), LabsCameraMode::CameraLogic2);

        // Land grounded inside `camera_09`: switches to CameraLogic3 with `+550` offset -> settles at `camera_y + gy = 275`.
        game.player.y = 7060.0 - desc.level_origin_game_local.y;
        game.player.dy = 0.0;
        game.player.jumping = false;
        game.player.on_ground = true;
        for _ in 0..12 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.labs_camera_mode(), LabsCameraMode::CameraLogic3);
        let gy = game.player.y + desc.level_origin_game_local.y;
        assert!(
            (game.camera_y + gy - 275.0).abs() < 0.25,
            "Level 2B CameraLogic3 (+550) should settle at screen Y ~275, got {}",
            game.camera_y + gy
        );

        // Grounded inside `camera_10` (gx=7900, gy=7060) switches back to CameraLogic2 with camHeight = 275.
        game.player.x = 7900.0 - desc.level_origin_game_local.x;
        game.player.y = 7060.0 - desc.level_origin_game_local.y;
        game.player.dy = 0.0;
        game.player.jumping = false;
        game.tick(&mut input, &ground);
        assert_eq!(game.labs_camera_mode(), LabsCameraMode::CameraLogic2);
        assert_eq!(game.cam_height(), 275.0);

        // Verify left wall clamp (`camMin = 250.0` does not ease when `player_x <= 250`).
        game.player.x = 200.0 - desc.level_origin_game_local.x;
        game.camera_x = 0.0;
        game.tick(&mut input, &ground);
        assert_eq!(game.camera_x, 0.0);

        // Verify 5 CameraLogic2 + 5 CameraLogic3 triggers across `labs2b::CAMERAS`.
        let l2 = labs2b::CAMERAS
            .iter()
            .filter(|c| c.camera_mode() == LabsCameraMode::CameraLogic2)
            .count();
        let l3 = labs2b::CAMERAS
            .iter()
            .filter(|c| c.camera_mode() == LabsCameraMode::CameraLogic3)
            .count();
        assert_eq!((l2, l3), (5, 5));
    }
}

#[cfg(test)]
mod b29_labs2b_lava_clock_halo_tests {
    use super::*;

    #[test]
    fn level2b_clock_counts_down_explodes_at_zero_triggers_halo_fire_and_resets() {
        let ground = CollisionMask::for_stage(StageId::Level2B);
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2B);

        assert_eq!((game.clock_secs, game.clock_millisecs), (600, 99));
        assert!(!game.clock_exploded);
        assert!(!game.halo_fire);
        assert_eq!(game.halo_frame, 0);

        let mut input = InputState::default();
        // Normal halo loop cycles frames `0..=19` (`GotoFrame(0); Play` on frame 20).
        for expected in 1..=19u8 {
            game.tick(&mut input, &ground);
            assert_eq!(game.halo_frame, expected);
        }
        game.tick(&mut input, &ground);
        assert_eq!(game.halo_frame, 0);

        // 25 ticks * 40ms = 1000ms: exactly one displayed second elapsed.
        for _ in 0..4 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.clock_secs, 600);
        game.tick(&mut input, &ground);
        assert_eq!((game.clock_secs, game.clock_millisecs), (599, 0));

        // An already-zero clock explodes on update (`00:00`, `Explode`, `halo_fire = true`, `Die`).
        game.clock_secs = 0;
        let _ = game.take_audio_events();
        game.tick(&mut input, &ground);
        assert!(game.clock_exploded);
        assert_eq!((game.clock_secs, game.clock_millisecs), (0, 0));
        assert!(game.halo_fire);
        assert_eq!(game.halo_frame, 21);
        assert_eq!(game.health, 0);
        assert_eq!(game.player.state, PlayerState::Die);
        assert!(game.take_audio_events().contains(&AudioEvent::Explode));

        // `"fire"` sequence advances `21..=29` and holds at `29` (`Stop()`).
        for _ in 0..12 {
            game.tick(&mut input, &ground);
            assert!(game.halo_frame <= 29);
        }
        assert_eq!(game.halo_frame, 29);

        // Let death animation + fadeout respawn on Level 2B and verify clock/halo reset to initial state.
        for _ in 0..150 {
            game.tick(&mut input, &ground);
            if !game.clock_exploded {
                break;
            }
        }
        assert!(!game.clock_exploded);
        assert_eq!((game.clock_secs, game.clock_millisecs), (600, 99));
        assert!(!game.halo_fire);
        assert_eq!(game.halo_frame, 0);
    }

    #[test]
    fn level2b_playtest_clock_expires_after_exactly_ten_simulation_minutes() {
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2B);
        assert_eq!(game.clock_secs, 600);
        for _ in 0..14_999 {
            game.update_level2b_clock();
        }
        assert_eq!(game.clock_secs, 1);
        assert!(!game.clock_exploded);
        let _ = game.take_audio_events();
        game.update_level2b_clock();
        assert_eq!(game.clock_secs, 0);
        assert!(game.clock_exploded && game.halo_fire);
        assert_eq!(game.health, 0);
        assert_eq!(game.player.state, PlayerState::Die);
        assert!(game.take_audio_events().contains(&AudioEvent::Explode));
        game.update_level2b_clock();
        assert!(!game.take_audio_events().contains(&AudioEvent::Explode));
    }

    #[test]
    fn level2b_lava1_hits_once_per_contact_deals_10_damage_and_rearms_when_exiting() {
        let ground = CollisionMask::for_stage(StageId::Level2B);
        let desc = StageId::Level2B.descriptor();
        let lava = crate::stage::labs2b::LAVAS[0];
        assert!(lava.hits_player(6000.0, 3850.0));
        assert!(!lava.hits_player(5600.0, 3850.0));

        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2B);
        assert_eq!(game.health, 100);

        let mut input = InputState::default();
        game.player.x = 6000.0 - desc.level_origin_game_local.x;
        game.player.y = 3850.0 - desc.level_origin_game_local.y;
        game.player.dy = 0.0;
        game.player.jumping = false;
        let _ = game.take_audio_events();

        game.tick(&mut input, &ground);
        assert_eq!(game.health, 90);
        assert_eq!(game.player.state, PlayerState::Hurt);
        assert!(game.lava_done);
        assert!(game.take_audio_events().contains(&AudioEvent::Punch2));

        // Remaining overlapping `lava1` does not re-trigger `lavaLogic` until leaving `lava1`.
        for _ in 0..4 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.health, 90);
        assert!(!game.take_audio_events().contains(&AudioEvent::Punch2));

        // Leaving `lava1` clears `lava_done`, so stepping back onto `lava1` deals another 10 damage.
        game.player.x = 5600.0 - desc.level_origin_game_local.x;
        game.tick(&mut input, &ground);
        assert!(!game.lava_done);

        game.player.x = 6000.0 - desc.level_origin_game_local.x;
        game.tick(&mut input, &ground);
        assert_eq!(game.health, 80);
        assert!(game.lava_done);
        assert!(game.take_audio_events().contains(&AudioEvent::Punch2));
    }
}

#[cfg(test)]
mod b30_labs2b_checkpoints_pickups_entry_tests {
    use super::*;

    #[test]
    fn b30_labs2b_collects_all_10_batarang_pickups_and_triggers_checkpoints_01_to_03() {
        let mut game = Game::new();
        let ground = CollisionMask::for_stage(StageId::Level2B);
        let desc = StageId::Level2B.descriptor();
        game.start_stage(StageId::Level2B);
        game.screen = AppScreen::Playing;
        assert_eq!(game.pickups.len(), 10);
        assert_eq!(game.health, 100);

        let initial_score = game.score;
        let initial_batarangs = game.batarangs;

        // 1. All 10 item_br* pickups grant +5 batarangs, +5 score, and AudioEvent::Item once each.
        for (i, &p) in crate::stage::labs2b::BATARANG_PICKUPS.iter().enumerate() {
            game.player.x = p.x - desc.level_origin_game_local.x;
            game.player.y = p.y - desc.level_origin_game_local.y;
            game.player.dy = 0.0;
            let _ = game.take_audio_events();
            let mut input = InputState::default();
            game.tick(&mut input, &ground);
            assert!(game.pickups[i], "Level2B {} should be collected", p.name);
            assert_eq!(game.batarangs, initial_batarangs + (i as i32 + 1) * 5);
            assert_eq!(game.score, initial_score + (i as i32 + 1) * 5);
            assert!(
                game.take_audio_events().contains(&AudioEvent::Item),
                "{} must emit Item SFX",
                p.name
            );
        }

        // 2. Checkpoints 2b_01 (`escapeLab`=84), 2b_02 (`useShaft`=93), and 2b_03 (`glidedown`=39)
        //    trigger immediately (Root frame 25 has no levelTitle delay gate).
        let mut input = InputState::default();
        let cp1 = crate::stage::labs2b::CHECKPOINTS
            .iter()
            .find(|c| c.name == "checkpoint_2b_01")
            .unwrap();
        let (x1, y1, _, _) = cp1.game_bounds();
        game.player.x = (x1 + 20.0) - desc.level_origin_game_local.x;
        game.player.y = (y1 + 20.0) - desc.level_origin_game_local.y;
        game.tick(&mut input, &ground);
        assert_eq!(game.overlay_frame, super::OVERLAY_ESCAPE_LAB);

        let cp2 = crate::stage::labs2b::CHECKPOINTS
            .iter()
            .find(|c| c.name == "checkpoint_2b_02")
            .unwrap();
        let (x2, y2, _, _) = cp2.game_bounds();
        game.player.x = (x2 + 20.0) - desc.level_origin_game_local.x;
        game.player.y = (y2 + 20.0) - desc.level_origin_game_local.y;
        game.tick(&mut input, &ground);
        assert_eq!(game.overlay_frame, super::OVERLAY_USE_SHAFT);

        let cp3 = crate::stage::labs2b::CHECKPOINTS
            .iter()
            .find(|c| c.name == "checkpoint_2b_03")
            .unwrap();
        let (x3, y3, _, _) = cp3.game_bounds();
        game.player.x = (x3 + 20.0) - desc.level_origin_game_local.x;
        game.player.y = (y3 + 20.0) - desc.level_origin_game_local.y;
        game.tick(&mut input, &ground);
        assert_eq!(game.overlay_frame, super::OVERLAY_GLIDE_DOWN);

        // `checkpoint_2b_end` triggers `level2b_exit_reached`, `camHeight += 15`, `halo_fire`, and `#34` fadeout.
        let cp_end = crate::stage::labs2b::CHECKPOINTS
            .iter()
            .find(|c| c.name == "checkpoint_2b_end")
            .unwrap();
        let (xe, ye, _, _) = cp_end.game_bounds();
        let initial_cam_height = game.cam_height;
        game.player.x = (xe + 20.0) - desc.level_origin_game_local.x;
        game.player.y = (ye + 20.0) - desc.level_origin_game_local.y;
        game.tick(&mut input, &ground);
        assert!(game.level2b_exit_reached);
        assert!(game.halo_fire);
        assert_eq!(game.cam_height, initial_cam_height + 15.0);
        assert_eq!(game.fadeout_tick, Some(0));
    }
}

#[cfg(test)]
mod b31_kabuki_card_tests {
    use super::*;

    #[test]
    fn b31_checkpoint_2b_end_fires_halo_and_plays_kabuki_card_auto_fade_to_completion() {
        let mut game = Game::new();
        let ground = CollisionMask::for_stage(StageId::Level2B);
        let desc = StageId::Level2B.descriptor();
        game.start_stage(StageId::Level2B);
        game.screen = AppScreen::Playing;
        game.score = 1234;
        game.lives = 4;
        game.batarangs = 42;
        let _ = game.take_audio_events();

        let cp_end = crate::stage::labs2b::CHECKPOINTS
            .iter()
            .find(|c| c.name == "checkpoint_2b_end")
            .expect("checkpoint_2b_end exists");
        let (xe, ye, _, _) = cp_end.game_bounds();
        game.player.x = (xe + 20.0) - desc.level_origin_game_local.x;
        game.player.y = (ye + 20.0) - desc.level_origin_game_local.y;
        game.player.dx = 0.0;
        game.player.dy = 0.0;

        let mut neutral = InputState::default();
        game.tick(&mut neutral, &ground);
        assert!(game.level2b_exit_reached);
        assert!(game.halo_fire);
        assert_eq!(game.halo_frame, 21);
        assert_eq!(game.cam_height, desc.camera.height + 15.0);
        assert_eq!(game.fadeout_tick, Some(0));
        assert_eq!(game.screen, AppScreen::Playing);

        let mut events = Vec::new();
        for _ in 0..41 {
            game.tick(&mut neutral, &ground);
            events.extend(game.take_audio_events());
        }
        assert_eq!(game.halo_frame, 29, "halo fire plume advances and clamps during exit fade");
        assert_eq!(game.screen, AppScreen::KabukiCard);
        assert_eq!(
            events,
            vec![AudioEvent::MusicStop, AudioEvent::IntroStart],
            "Level 2B music stops on #34 frame 39 before KabukiCard StartSound 130 at frame 40"
        );
        assert_eq!(game.kabuki_card_tick, 0);
        assert_eq!(game.kabuki_card_fadeout_tick, None);
        assert!(!game.kabuki_card_complete);

        // #1569 plays 0..=158 cleanly before triggering fadeout at frame 159.
        for expected in 1..=158u16 {
            game.tick(&mut neutral, &ground);
            assert_eq!(game.kabuki_card_tick, expected);
            assert_eq!(game.kabuki_card_fadeout_tick, None);
        }

        // Frame 159 starts #34 fadeout while #1569 advances up to terminal Stop() at frame 165.
        game.tick(&mut neutral, &ground);
        assert_eq!(game.kabuki_card_tick, 159);
        assert_eq!(game.kabuki_card_fadeout_tick, Some(0));

        let mut card_audio = Vec::new();
        for _ in 0..41 {
            game.tick(&mut neutral, &ground);
            card_audio.extend(game.take_audio_events());
        }
        assert!(game.kabuki_card_complete);
        assert_eq!(game.kabuki_card_tick, 165);
        assert_eq!(game.kabuki_card_fadeout_tick, Some(40));
        assert_eq!(card_audio, vec![AudioEvent::IntroStop]);
        assert_eq!(game.pending_stage_entry(), None, "Level3A is outside Level 2 scope");
        assert_eq!(game.consume_pending_stage_entry(), None);
        assert_eq!(game.score, 1234);
        assert_eq!(game.lives, 4);
        assert_eq!(game.batarangs, 42);
    }

    #[test]
    fn b31_kabuki_card_early_skip_runs_41_frame_fade_and_blocks_double_skip() {
        let mut game = Game::new();
        let ground = CollisionMask::for_stage(StageId::Level2B);
        game.start_stage(StageId::Level2B);
        game.begin_kabuki_card();
        let _ = game.take_audio_events();

        let mut neutral = InputState::default();
        for _ in 0..20 {
            game.tick(&mut neutral, &ground);
        }
        assert_eq!(game.kabuki_card_tick, 20);
        assert!(game.skip_kabuki_card());
        assert!(!game.skip_kabuki_card(), "double skip while fading must be ignored");
        assert_eq!(game.kabuki_card_fadeout_tick, Some(0));

        let mut audio = Vec::new();
        for _ in 0..41 {
            game.tick(&mut neutral, &ground);
            audio.extend(game.take_audio_events());
        }
        assert!(game.kabuki_card_complete);
        assert_eq!(game.kabuki_card_fadeout_tick, Some(40));
        assert_eq!(audio, vec![AudioEvent::IntroStop]);
        assert!(!game.skip_kabuki_card(), "skip after completion must be ignored");
    }
}

#[cfg(test)]
mod continuous_e2e_and_bugfix_regression_tests {
    use super::{
        AppScreen, AudioEvent, Game, InputState, PlayerState, LEVEL_X, LEVEL_Y, PICKUPS, VK_A,
        VK_ENTER, VK_LEFT, VK_S, VK_SPACE, JUMP_VELOCITY, PLAYER_H,
    };
    use crate::bank_biker::BikerState;
    use crate::collision::CollisionMask;
    use crate::stage::{labs2b, StageId};

    #[test]
    fn gameover_after_fade_resets_stage_entities_and_emits_title_audio() {
        let ground_2b = CollisionMask::for_stage(StageId::Level2B);
        let mut game = Game::new();
        let mut input = InputState::default();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2B);
        game.score = 4500;
        game.batarangs = 12;
        game.lives = 0;
        game.health = 0;
        game.player.state = PlayerState::Die;
        game.gameover_after_fade = true;
        game.fadeout_tick = Some(39);
        let _ = game.take_audio_events();

        // Frame 40 hits gameover_after_fade branch and resets to a pristine Title state.
        game.tick(&mut input, &ground_2b);
        game.tick(&mut input, &ground_2b);

        assert_eq!(game.screen, AppScreen::Title);
        assert_eq!(game.active_stage(), StageId::Level1A);
        assert_eq!(game.pending_stage_entry(), None);
        assert!(!game.gameover_after_fade);
        assert_eq!(game.fadeout_tick, None);
        assert_eq!(game.ticks, 0);
        assert_eq!((game.score, game.lives, game.health, game.batarangs), (0, 5, 100, 0));
        assert_eq!(game.player.state, PlayerState::Fall);
        assert!(game.labs_doors.is_empty());
        assert!(game.labs_elevators.is_empty());
        assert!(game.bank_goons.is_none());
        assert!(game.bank_biker.is_none());
        assert!(game.penguin_boss.is_none());

        let audio = game.take_audio_events();
        assert_eq!(audio, vec![AudioEvent::MusicStop, AudioEvent::StageTrack(StageId::Level1A)]);
    }

    #[test]
    fn kabuki_card_exits_to_fresh_title_on_enter_or_auto_timer_for_clean_replay() {
        let ground_2b = CollisionMask::for_stage(StageId::Level2B);
        let ground_1a = CollisionMask::for_stage(StageId::Level1A);

        // Path A: player presses Enter after KabukiCard fade finishes.
        let mut by_key = Game::new();
        by_key.start_stage(StageId::Level2B);
        by_key.score = 9999;
        by_key.lives = 2;
        by_key.batarangs = 7;
        by_key.begin_kabuki_card();
        assert!(by_key.skip_kabuki_card());
        let mut input = InputState::default();
        for _ in 0..41 {
            by_key.tick(&mut input, &ground_2b);
        }
        assert!(by_key.kabuki_card_complete);
        let _ = by_key.take_audio_events();

        input.set(VK_ENTER, true);
        by_key.tick(&mut input, &ground_2b);
        input.set(VK_ENTER, false);
        assert_eq!(by_key.screen, AppScreen::Title);
        assert_eq!(by_key.active_stage(), StageId::Level1A);
        assert_eq!((by_key.score, by_key.lives, by_key.batarangs), (0, 5, 0));

        // Run 2 can immediately start normally from Title -> Intro -> Level1A.
        input.set(VK_ENTER, true);
        by_key.tick(&mut input, &ground_1a);
        input.set(VK_ENTER, false);
        assert_eq!(by_key.screen, AppScreen::Intro);
        assert!(by_key.skip_intro());
        for _ in 0..41 {
            by_key.tick(&mut input, &ground_1a);
        }
        assert_eq!(by_key.screen, AppScreen::Playing);
        assert_eq!(by_key.active_stage(), StageId::Level1A);

        // Path B: auto-timer returns to fresh Title after 25 post-complete ticks.
        let mut by_timer = Game::new();
        by_timer.start_stage(StageId::Level2B);
        by_timer.begin_kabuki_card();
        assert!(by_timer.skip_kabuki_card());
        for _ in 0..41 {
            by_timer.tick(&mut input, &ground_2b);
        }
        assert!(by_timer.kabuki_card_complete);
        for _ in 0..24 {
            by_timer.tick(&mut input, &ground_2b);
            assert_eq!(by_timer.screen, AppScreen::KabukiCard);
        }
        by_timer.tick(&mut input, &ground_2b);
        assert_eq!(by_timer.screen, AppScreen::Title);
        assert_eq!(by_timer.active_stage(), StageId::Level1A);
    }

    #[test]
    fn level2b_rising_elevators_hold_lockstep_and_allow_jump_or_walkoff() {
        let ground = CollisionMask::for_stage(StageId::Level2B);
        let d2b = StageId::Level2B.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2B);

        // Mount Level 2B rising elevator_03 (`7197.65 -> 3115`) and ride for 45 ticks.
        let elev3 = labs2b::ELEVATORS[2];
        let e3_y0 = game.labs_elevators[2].y;
        let (bx0, by0, bx1, _) = elev3.hitbox_bounds_at(e3_y0);
        game.player.x = ((bx0 + bx1) * 0.5) - d2b.level_origin_game_local.x;
        game.player.y = (by0 - 15.0) - d2b.level_origin_game_local.y;
        game.player.dy = 0.0;

        let mut input = InputState::default();
        game.tick(&mut input, &ground);
        assert!(game.on_platform);
        assert_eq!(game.current_platform_idx, Some(2));
        assert!(game.labs_elevators[2].moving);

        for tick_idx in 0..45 {
            game.tick(&mut input, &ground);
            assert!(
                game.on_platform && game.current_platform_idx == Some(2),
                "Batman fell off rising elevator_03 at tick {tick_idx}"
            );
        }
        assert!(
            e3_y0 - game.labs_elevators[2].y >= 500.0,
            "elevator_03 should carry Batman up >=500px cleanly"
        );

        // Jumping off rising elevator detaches cleanly with elevator jump boost.
        input.set(VK_SPACE, true);
        game.tick(&mut input, &ground);
        input.set(VK_SPACE, false);
        assert!(!game.on_platform);
        assert!(game.player.jumping);
        assert!(game.player.dy < -30.0);

        // Mount rising elevator_03 (`7197.65 -> 3115`) near the left side of the open entry (`gy 7020..7150`),
        // ride 2 ticks, then walk LEFT past bx0 - 25 before entering the stone shaft above 6960.
        let mut game2 = Game::new();
        game2.screen = AppScreen::Playing;
        game2.start_stage(StageId::Level2B);
        let (rx0, ry0, _, _) = elev3.hitbox_bounds_at(e3_y0);
        game2.player.x = (rx0 + 30.0) - d2b.level_origin_game_local.x;
        game2.player.y = (ry0 - 15.0) - d2b.level_origin_game_local.y;
        game2.player.dy = 0.0;
        let mut walk_input = InputState::default();
        for _ in 0..2 {
            game2.tick(&mut walk_input, &ground);
        }
        assert!(game2.on_platform && game2.current_platform_idx == Some(2));

        walk_input.set(VK_LEFT, true);
        let mut walked_off = false;
        for _ in 0..20 {
            game2.tick(&mut walk_input, &ground);
            if !game2.on_platform {
                walked_off = true;
                break;
            }
        }
        assert!(walked_off, "Walking horizontally past rising elevator span must detach cleanly");
        walk_input.set(VK_LEFT, false);
        // Upward platform momentum (-12) decelerates under GLOBAL_GRAVITY (+5/tick -> -7, -2, +3).
        for _ in 0..4 {
            game2.tick(&mut walk_input, &ground);
        }
        assert!(game2.player.dy > 0.0, "Detached Batman must fall under gravity");
    }

    #[test]
    fn continuous_campaign_level1_through_level2_to_replay_without_conflict() {
        let mut game = Game::new();
        let mut ground = CollisionMask::for_stage(StageId::Level1A);
        let mut input = InputState::default();

        // 1. Title -> Intro -> Level 1A
        input.set(VK_ENTER, true);
        game.tick(&mut input, &ground);
        input.set(VK_ENTER, false);
        assert_eq!(game.screen, AppScreen::Intro);
        assert!(game.skip_intro());
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.screen, AppScreen::Playing);
        assert_eq!(game.active_stage(), StageId::Level1A);

        // Collect 1A pickup + clear 1A exit -> Level 1B
        game.player.x = PICKUPS[0].0 - LEVEL_X;
        game.player.y = PICKUPS[0].1 - LEVEL_Y;
        game.tick(&mut input, &ground);
        assert!(game.batarangs > 0);
        game.level1a_exit_reached = true;
        game.fadeout_tick = Some(0);
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.consume_pending_stage_entry(), Some(StageId::Level1B));
        assert_eq!(game.active_stage(), StageId::Level1B);
        ground = CollisionMask::for_stage(StageId::Level1B);

        // 2. Level 1B: verify standing Batman on bank street floor can fight biker + goons, then exit -> Level 1C
        let d1b = StageId::Level1B.descriptor();
        {
            let biker = game.bank_biker.as_mut().expect("1B biker");
            biker.active = true;
            biker.x = -1200.0;
            biker.y = 375.85;
            biker.dir = 1.0;
        }
        game.player.x = -1140.0 - d1b.level_origin_game_local.x;
        game.player.y = 323.25 - d1b.level_origin_game_local.y;
        game.player.dir = -1;
        game.player.jumping = false;
        game.player.dy = 0.0;
        let score_before_biker = game.score;
        input.set(VK_A, true);
        game.tick(&mut input, &ground);
        input.set(VK_A, false);
        for _ in 0..6 {
            game.tick(&mut input, &ground);
        }
        let biker_after = game.bank_biker.as_ref().unwrap();
        assert!(
            !biker_after.alive && biker_after.state == BikerState::Fall && game.score >= score_before_biker + 100,
            "Standing Batarang in Level 1B must hit BankBiker cleanly"
        );
        game.level1b_exit_reached = true;
        game.fadeout_tick = Some(0);
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.consume_pending_stage_entry(), Some(StageId::Level1C));
        assert_eq!(game.active_stage(), StageId::Level1C);
        ground = CollisionMask::for_stage(StageId::Level1C);

        // 3. Level 1C: throw standing Batarang at Penguin (60% block / 40% hit per SWF), then finish with melee punch -> EscapeCard
        let d1c = StageId::Level1C.descriptor();
        let bx = {
            let boss = game.penguin_boss.as_mut().expect("Penguin boss");
            boss.health = 5;
            boss.state = crate::penguin::PenguinState::Stand;
            boss.x
        };
        game.player.state = PlayerState::Stand;
        game.player.x = (bx - 150.0) - d1c.level_origin_game_local.x;
        game.player.y = 288.25 - d1c.level_origin_game_local.y;
        game.player.dir = 1;
        game.player.jumping = false;
        game.player.on_ground = true;
        game.player.dy = 0.0;
        input.set(VK_A, true);
        game.tick(&mut input, &ground);
        input.set(VK_A, false);
        for _ in 0..8 {
            game.tick(&mut input, &ground);
            if game.fadeout_tick.is_some() {
                break;
            }
        }
        if !game.level1c_exit_reached {
            let (bx_now, by_now) = {
                let boss = game.penguin_boss.as_mut().expect("Penguin boss");
                boss.state = crate::penguin::PenguinState::Stand;
                boss.health = 1;
                (boss.x, boss.y)
            };
            game.player.x = (bx_now - 20.0) - d1c.level_origin_game_local.x;
            game.player.y = (by_now - 28.0) - d1c.level_origin_game_local.y;
            game.player.state = PlayerState::Stand;
            game.player.dir = 1;
            input.set(VK_S, true);
            game.tick(&mut input, &ground);
            input.set(VK_S, false);
            for _ in 0..45 {
                game.tick(&mut input, &ground);
                if game.level1c_exit_reached {
                    break;
                }
            }
        }
        assert!(game.level1c_exit_reached, "Defeating Penguin should trigger 1C exit");
        for _ in 0..45 {
            game.tick(&mut input, &ground);
            if game.screen == AppScreen::EscapeCard {
                break;
            }
        }
        assert_eq!(game.screen, AppScreen::EscapeCard);

        // 4. EscapeCard -> Level 2A
        assert!(game.skip_escape_card());
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.consume_pending_stage_entry(), Some(StageId::Level2A));
        assert_eq!(game.active_stage(), StageId::Level2A);
        ground = CollisionMask::for_stage(StageId::Level2A);

        // Quick real action in Level 2A: punch goon 0 then enter checkpoint_2a_tv -> TvCard
        let d2a = StageId::Level2A.descriptor();
        let g0 = game.bank_goons.as_ref().unwrap().goons[0].x;
        let g0_y = game.bank_goons.as_ref().unwrap().goons[0].y;
        game.player.x = (g0 - 45.0) - d2a.level_origin_game_local.x;
        game.player.y = (g0_y - 10.0) - d2a.level_origin_game_local.y;
        game.player.dir = 1;
        input.set(VK_S, true);
        game.tick(&mut input, &ground);
        input.set(VK_S, false);
        let cp_tv = StageId::Level2A
            .labs_checkpoints()
            .iter()
            .find(|c| c.name == "checkpoint_2a_tv")
            .unwrap();
        let (tx, ty, _, _) = cp_tv.game_bounds();
        game.player.x = (tx + 20.0) - d2a.level_origin_game_local.x;
        game.player.y = (ty + 20.0) - d2a.level_origin_game_local.y;
        for _ in 0..42 {
            game.tick(&mut input, &ground);
            if game.screen == AppScreen::TvCard {
                break;
            }
        }
        assert_eq!(game.screen, AppScreen::TvCard);

        // 5. TvCard -> Level 2B
        assert!(game.skip_tv_card());
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.consume_pending_stage_entry(), Some(StageId::Level2B));
        assert_eq!(game.active_stage(), StageId::Level2B);
        ground = CollisionMask::for_stage(StageId::Level2B);

        // Ride rising elevator in 2B cleanly, hit checkpoint_2b_end -> KabukiCard -> fresh Title
        let d2b = StageId::Level2B.descriptor();
        let cp_end = labs2b::CHECKPOINTS.iter().find(|c| c.name == "checkpoint_2b_end").unwrap();
        let (ex, ey, _, _) = cp_end.game_bounds();
        game.player.x = (ex + 20.0) - d2b.level_origin_game_local.x;
        game.player.y = (ey + 20.0) - d2b.level_origin_game_local.y;
        for _ in 0..42 {
            game.tick(&mut input, &ground);
            if game.screen == AppScreen::KabukiCard {
                break;
            }
        }
        assert_eq!(game.screen, AppScreen::KabukiCard);
        assert!(game.skip_kabuki_card());
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        assert!(game.kabuki_card_complete);
        input.set(VK_ENTER, true);
        game.tick(&mut input, &ground);
        input.set(VK_ENTER, false);
        assert_eq!(game.screen, AppScreen::Title);
        assert_eq!(game.active_stage(), StageId::Level1A);

        // 6. Verify Run 2 starts without any leaked state from Level 1B/1C/2A/2B
        let _ = game.take_audio_events();
        input.set(VK_ENTER, true);
        ground = CollisionMask::for_stage(StageId::Level1A);
        game.tick(&mut input, &ground);
        input.set(VK_ENTER, false);
        assert_eq!(game.screen, AppScreen::Intro);
        assert!(game.skip_intro());
        for _ in 0..41 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.screen, AppScreen::Playing);
        assert_eq!(game.active_stage(), StageId::Level1A);
        assert_eq!((game.score, game.lives, game.health, game.batarangs), (0, 5, 100, 0));
        assert!(!game.level1a_complete && !game.level1b_complete && !game.level1c_complete);
        assert!(!game.level2a_exit_reached && !game.level2b_exit_reached);
    }

    #[test]
    fn labs2a_walking_left_from_elev2_lands_on_floor_without_leak() {
        let ground = CollisionMask::for_stage(StageId::Level2A);
        let d2a = StageId::Level2A.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2A);
        game.player.x = 600.0 - d2a.level_origin_game_local.x;
        game.player.y = 2573.2 - d2a.level_origin_game_local.y;
        let mut input = InputState::default();
        input.set(VK_LEFT, true);
        for _ in 0..10 {
            game.tick(&mut input, &ground);
        }
        input.set(VK_LEFT, false);
        assert!(!game.on_platform);
    }

    #[test]
    fn player_attacking_clears_on_non_attack_transitions_and_glide_recovers_attacks() {
        let ground = CollisionMask::for_stage(StageId::Level1B);
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1B);
        let mut input = InputState::default();

        // Settle onto floor cleanly.
        for _ in 0..35 {
            game.tick(&mut input, &ground);
        }
        assert!(!game.player.jumping);

        // CapeSpin sets player_attacking=true, then Stand clears it cleanly.
        input.set(super::VK_S, true);
        input.set(super::VK_D, true);
        game.tick(&mut input, &ground);
        assert_eq!(game.player.state, PlayerState::CapeSpin);
        assert!(game.player_attacking);
        input.set(super::VK_S, false);
        input.set(super::VK_D, false);
        for _ in 0..12 {
            game.tick(&mut input, &ground);
        }
        assert_eq!(game.player.state, PlayerState::Stand);
        assert!(!game.player_attacking);

        // Holding UP while punching must NOT cancel Punch into Up!
        input.set(super::VK_S, true);
        game.tick(&mut input, &ground);
        assert_eq!(game.player.state, PlayerState::Punch);
        input.set(super::VK_S, false);
        input.set(super::VK_UP, true);
        game.tick(&mut input, &ground);
        assert_eq!(game.player.state, PlayerState::Punch);
        input.set(super::VK_UP, false);

        // Let Punch finish, jump, glide with low dy <= 5.0, then release SPACE -> must return to Fall, not stay stuck in Glide!
        for _ in 0..10 {
            game.tick(&mut input, &ground);
        }
        game.player.jumping = true;
        game.player.state = PlayerState::Glide;
        game.player.dy = 2.0;
        game.tick(&mut input, &ground);
        assert_ne!(game.player.state, PlayerState::Glide);

        // If grounded while in Glide, Batman must recover to Stand and accept S/D attacks immediately.
        game.player.jumping = false;
        game.player.state = PlayerState::Glide;
        game.player.dy = 0.0;
        game.tick(&mut input, &ground);
        assert!(!game.player.jumping);
        assert_eq!(game.player.state, PlayerState::Stand);
        input.set(super::VK_S, true);
        game.tick(&mut input, &ground);
        input.set(super::VK_S, false);
        assert_eq!(game.player.state, PlayerState::Punch);
        assert!(game.player_attacking);
    }

    #[test]
    fn tutorial_overlays_hold_cleanly_in_1b_and_trigger_in_2a_shaft() {
        let ground_1b = CollisionMask::for_stage(StageId::Level1B);
        let d1b = StageId::Level1B.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1B);
        let mut input = InputState::default();

        // Advance past title_finished threshold (99 ticks) in Level 1B -> fight prompt holds >= 30 ticks.
        for _ in 0..100 {
            game.tick(&mut input, &ground_1b);
        }
        assert!(
            (super::OVERLAY_FIGHT_BTNS..=83).contains(&game.overlay_frame),
            "Expected OVERLAY_FIGHT_BTNS segment after tick 99, got {}",
            game.overlay_frame
        );
        for _ in 0..30 {
            game.tick(&mut input, &ground_1b);
        }
        assert!(
            (super::OVERLAY_FIGHT_BTNS..=83).contains(&game.overlay_frame),
            "OVERLAY_FIGHT_BTNS must remain readable after 30 ticks, got {}",
            game.overlay_frame
        );

        // Near left street wall with goons still alive triggers GO_RIGHT prompt.
        game.player.x = -6400.0 - d1b.level_origin_game_local.x;
        game.player.y = 323.25 - d1b.level_origin_game_local.y;
        game.tick(&mut input, &ground_1b);
        assert_eq!(game.overlay_frame, super::OVERLAY_GO_RIGHT);

        // Level 2A free-fall in shaft triggers GLIDE_DOWN, and post-99 triggers FIND_LAB cleanly.
        let ground_2a = CollisionMask::for_stage(StageId::Level2A);
        let mut g2a = Game::new();
        g2a.screen = AppScreen::Playing;
        g2a.start_stage(StageId::Level2A);
        let mut saw_glide_down = false;
        for _ in 0..40 {
            g2a.tick(&mut input, &ground_2a);
            if g2a.overlay_frame == super::OVERLAY_GLIDE_DOWN {
                saw_glide_down = true;
            }
        }
        assert!(saw_glide_down, "Falling down Level 2A shaft must show OVERLAY_GLIDE_DOWN");
        for _ in 0..65 {
            g2a.tick(&mut input, &ground_2a);
        }
        assert!(
            (super::OVERLAY_FIND_LAB..=74).contains(&g2a.overlay_frame),
            "After title card in Level 2A, OVERLAY_FIND_LAB must appear even if shaft fall already finished, got {}",
            g2a.overlay_frame
        );
    }

    #[test]
    fn combo_hit_count_cashes_out_on_turn_or_timeout_and_resets_on_kill() {
        let ground = CollisionMask::for_stage(StageId::Level1B);
        let d1b = StageId::Level1B.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1B);
        let mut input = InputState::default();
        for _ in 0..35 {
            game.tick(&mut input, &ground);
        }

        let gx = game.bank_goons.as_ref().unwrap().goons[1].x;
        let gy = game.bank_goons.as_ref().unwrap().goons[1].y;
        game.player.x = (gx + 60.0) - d1b.level_origin_game_local.x;
        game.player.y = (gy - 75.0) - d1b.level_origin_game_local.y;
        game.player.dir = -1;
        game.player.jumping = false;
        let base_score = game.score;

        input.set(super::VK_S, true);
        game.tick(&mut input, &ground);
        input.set(super::VK_S, false);
        assert_eq!(game.hit_count, 1);

        // Let Punch finish before reversing direction, then turning cashes out hit_count * 10.
        for _ in 0..8 {
            game.tick(&mut input, &ground);
        }
        input.set(super::VK_RIGHT, true);
        game.tick(&mut input, &ground);
        input.set(super::VK_RIGHT, false);
        assert_eq!(game.hit_count, 0);
        assert_eq!(game.score, base_score + 10);
    }

    #[test]
    fn boss_invincibility_prevents_melt_and_all_combat_moves_damage_penguin() {
        let ground = CollisionMask::for_stage(StageId::Level1C);
        let d1c = StageId::Level1C.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1C);
        game.batarangs = 10;
        let mut input = InputState::default();

        // Settle onto Level 1C floor.
        for _ in 0..25 {
            game.tick(&mut input, &ground);
        }

        // Standing right next to Penguin holding VK_RIGHT must trigger at most ONE hit during 15 ticks
        // (35-tick invincibility + stun guard stops rapid multi-tick melt).
        let (bx, _) = {
            let b = game.penguin_boss.as_ref().unwrap();
            (b.x, b.y)
        };
        game.player.x = (bx - 50.0) - d1c.level_origin_game_local.x;
        game.player.dir = 1;
        game.penguin_boss.as_mut().unwrap().set_state(crate::penguin::PenguinState::Attack);
        input.set(super::VK_RIGHT, true);
        for _ in 0..15 {
            game.tick(&mut input, &ground);
        }
        input.set(super::VK_RIGHT, false);
        assert!(game.health >= 95, "invincibility must cap Penguin contact damage over 15 ticks, got {}", game.health);
        assert!(game.player_invincible_ticks > 0);

        // Wait out invincibility, then verify HighPunch, HighKick, CapeSpin (even while VK_RIGHT held), and Batarang all hit.
        for _ in 0..36 {
            game.tick(&mut input, &ground);
        }
        let boss = game.penguin_boss.as_mut().unwrap();
        boss.health = 200;
        boss.set_state(crate::penguin::PenguinState::Attack); // Must be punishable even during Attack!
        let boss_x = boss.x;
        game.player.x = (boss_x - 45.0) - d1c.level_origin_game_local.x;
        game.player.dir = 1;
        game.player.jumping = false;

        // CapeSpin chord (S then D 1 tick later) even with VK_RIGHT held!
        input.set(super::VK_RIGHT, true);
        input.set(super::VK_S, true);
        game.tick(&mut input, &ground);
        input.set(super::VK_S, false);
        input.set(super::VK_D, true);
        game.tick(&mut input, &ground);
        input.set(super::VK_D, false);
        input.set(super::VK_RIGHT, false);
        assert_eq!(game.player.state, PlayerState::CapeSpin);
        let hp_after_spin = game.penguin_boss.as_ref().unwrap().health;
        assert!(hp_after_spin < 200, "CapeSpin must damage Penguin cleanly even during Attack, hp={hp_after_spin}");

        // Wait out CapeSpin & boss Hurt/Fall, test VK_A Batarang consumes shot immediately on hit/block.
        for _ in 0..20 {
            game.tick(&mut input, &ground);
        }
        let bx2 = game.penguin_boss.as_ref().unwrap().x;
        game.penguin_boss.as_mut().unwrap().set_state(crate::penguin::PenguinState::Stand);
        game.player.x = (bx2 - 140.0) - d1c.level_origin_game_local.x;
        game.player.dir = 1;
        let b_before = game.batarangs;
        input.set(super::VK_A, true);
        game.tick(&mut input, &ground);
        input.set(super::VK_A, false);
        assert_eq!(game.batarangs, b_before - 1);
        for _ in 0..5 {
            game.tick(&mut input, &ground);
        }
        assert!(game.shots.is_empty(), "Batarang must despawn cleanly upon hitting/blocking Penguin");
    }

    #[test]
    fn level2a_health01_collect_and_batarang_stops_on_first_goon() {
        let ground = CollisionMask::for_stage(StageId::Level2A);
        let d2a = StageId::Level2A.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2A);
        game.health = 60;
        game.batarangs = 5;
        let mut input = InputState::default();

        // Walk Batman at standing waist height directly over labs2a HEALTH_PICKUPS[0] (57.55px above floor).
        let hp_pos = crate::stage::labs2a::HEALTH_PICKUPS[0];
        game.player.x = hp_pos.x - d2a.level_origin_game_local.x;
        game.player.y = 4937.25 - d2a.level_origin_game_local.y;
        game.player.jumping = false;
        game.tick(&mut input, &ground);
        assert!(game.labs_health_collected);
        assert_eq!(game.health, 100);

        // Two lined-up goons: throwing 1 VK_A Batarang damages ONLY the first and despawns immediately.
        {
            let squad = game.bank_goons.as_mut().unwrap();
            squad.goons[0].x = 1800.0;
            squad.goons[0].y = 2656.35;
            squad.goons[0].set_state(crate::bank_goons::GoonState::Stand);
            squad.goons[1].x = 1920.0;
            squad.goons[1].y = 2656.35;
            squad.goons[1].set_state(crate::bank_goons::GoonState::Stand);
        }
        game.player.x = 1660.0 - d2a.level_origin_game_local.x;
        game.player.y = 2573.25 - d2a.level_origin_game_local.y;
        game.player.dir = 1;
        game.player.state = PlayerState::Stand;
        input.set(super::VK_A, true);
        game.tick(&mut input, &ground);
        input.set(super::VK_A, false);
        for _ in 0..8 {
            game.tick(&mut input, &ground);
        }
        let squad = game.bank_goons.as_ref().unwrap();
        assert_eq!(squad.goons[0].health, 65, "First goon must take 5 Batarang damage");
        assert_eq!(squad.goons[1].health, 70, "Second goon behind must NOT be pierced by the same Batarang");
        assert!(game.shots.is_empty());
    }

    #[test]
    fn all_level1b_and_level2a_goons_approach_attack_and_take_all_batman_moves() {
        use super::{VK_D, VK_DOWN, VK_LEFT, VK_RIGHT, VK_S, VK_SPACE, VK_UP};
        use crate::bank_goons::GoonState;

        // 1. Level 1B organic walk LEFT from spawn to goon[1]: goon approaches and damages Batman.
        let g1b = CollisionMask::for_stage(StageId::Level1B);
        let d1b = StageId::Level1B.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level1B);
        let mut input = InputState::default();
        for _ in 0..40 {
            game.tick(&mut input, &g1b);
        }
        input.set(VK_LEFT, true);
        for _ in 0..120 {
            game.tick(&mut input, &g1b);
            let px = game.player.x + d1b.level_origin_game_local.x;
            let gx = game.bank_goons.as_ref().unwrap().goons[1].x;
            if (gx - px).abs() < 260.0 {
                break;
            }
        }
        input.set(VK_LEFT, false);
        let hp_before_1b = game.health;
        for _ in 0..90 {
            game.tick(&mut input, &g1b);
        }
        assert!(
            game.health < hp_before_1b,
            "Level 1B goon[1] should approach into range and land melee attacks"
        );

        // 2. All 9 Level 2A goons approach from 220px, enter Attack state, and damage Batman.
        let g2a = CollisionMask::for_stage(StageId::Level2A);
        let d2a = StageId::Level2A.descriptor();
        for idx in 0..9 {
            let mut gtest = Game::new();
            gtest.screen = AppScreen::Playing;
            gtest.start_stage(StageId::Level2A);
            let mut inp = InputState::default();
            for _ in 0..105 {
                gtest.tick(&mut inp, &g2a);
            }
            let (gx, gy, gspd) = {
                let g = &gtest.bank_goons.as_ref().unwrap().goons[idx];
                (g.x, g.y, g.speed)
            };
            let w_l = crate::bank_goons::check_goon_wall_for_stage(StageId::Level2A, &g2a, gx, gy, -gspd);
            let e_l = crate::bank_goons::check_goon_edge_for_stage(StageId::Level2A, &g2a, gx, gy, -50.0);
            let side = if e_l && !w_l { -220.0 } else { 220.0 };
            gtest.player.x = (gx + side) - d2a.level_origin_game_local.x;
            gtest.player.y = (gy - 8.0 - 75.0) - d2a.level_origin_game_local.y;
            gtest.player.dy = 0.0;
            gtest.player.jumping = false;
            let mut attacked = false;
            let hp0 = gtest.health;
            for _ in 0..90 {
                gtest.tick(&mut inp, &g2a);
                if gtest.bank_goons.as_ref().unwrap().goons[idx].state == GoonState::Attack {
                    attacked = true;
                }
            }
            assert!(attacked, "Level 2A goon[{idx}] never entered Attack from 220px");
            assert!(gtest.health < hp0, "Level 2A goon[{idx}] never landed damage");
        }

        // 3. Batman combat moves (Punch, Kick, Low/High variants, repeated taps, JumpKick, CapeSpin multi-hit)
        let mut gc = Game::new();
        gc.screen = AppScreen::Playing;
        gc.start_stage(StageId::Level2A);
        let mut inp = InputState::default();
        for _ in 0..105 {
            gc.tick(&mut inp, &g2a);
        }
        {
            let g0 = &mut gc.bank_goons.as_mut().unwrap().goons[0];
            g0.health = 500;
            gc.player.x = (g0.x - 78.0) - d2a.level_origin_game_local.x;
            gc.player.y = (g0.y - 75.0) - d2a.level_origin_game_local.y;
            gc.player.dy = 0.0;
            gc.player.jumping = false;
            gc.player.dir = 1;
        }
        // Consecutive Punch presses must restart cleanly and hit at ~78px.
        for tap in 0..2 {
            let hp_before = gc.bank_goons.as_ref().unwrap().goons[0].health;
            inp.set(VK_S, true);
            for _ in 0..7 {
                gc.tick(&mut inp, &g2a);
            }
            inp.set(VK_S, false);
            for _ in 0..2 {
                gc.tick(&mut inp, &g2a);
            }
            assert!(
                gc.bank_goons.as_ref().unwrap().goons[0].health < hp_before,
                "Consecutive Punch tap {tap} missed goon at 78px"
            );
        }
        // Verify every Batman melee move (Punch, Kick, Low/High variants, Jump variants) connects cleanly.
        let gx_anchor = gc.bank_goons.as_ref().unwrap().goons[0].x;
        let gy_anchor = gc.bank_goons.as_ref().unwrap().goons[0].y;
        let moves = [
            ("Punch", false, false, false, VK_S),
            ("Kick", false, false, false, VK_D),
            ("LowPunch", true, false, false, VK_S),
            ("LowKick", true, false, false, VK_D),
            ("HighPunch", false, true, false, VK_S),
            ("HighKick", false, true, false, VK_D),
            ("JumpPunch", false, false, true, VK_S),
            ("JumpKick", false, false, true, VK_D),
        ];
        for (move_name, down, up, jump, atk) in moves {
            {
                let g0 = &mut gc.bank_goons.as_mut().unwrap().goons[0];
                g0.x = gx_anchor;
                g0.y = gy_anchor;
                g0.health = 500;
                g0.active = true;
                g0.invincible = false;
                g0.set_state(GoonState::Stand);
            }
            gc.player.x = (gx_anchor - 72.0) - d2a.level_origin_game_local.x;
            gc.player.y = (gy_anchor - 75.0) - d2a.level_origin_game_local.y;
            gc.player.dir = 1;
            gc.player.state = PlayerState::Stand;
            gc.player.state_tick = 0;
            gc.player.jumping = false;
            gc.player.dy = 0.0;
            gc.health = 100;
            let hp_before = gc.bank_goons.as_ref().unwrap().goons[0].health;
            if jump {
                inp.set(VK_SPACE, true);
                gc.tick(&mut inp, &g2a);
                inp.set(VK_SPACE, false);
                gc.tick(&mut inp, &g2a);
            }
            inp.set(VK_DOWN, down);
            inp.set(VK_UP, up);
            inp.set(atk, true);
            for _ in 0..8 {
                gc.tick(&mut inp, &g2a);
            }
            inp.set(VK_DOWN, false);
            inp.set(VK_UP, false);
            inp.set(atk, false);
            for _ in 0..20 {
                gc.tick(&mut inp, &g2a);
                if !gc.player.jumping {
                    break;
                }
            }
            assert!(
                gc.bank_goons.as_ref().unwrap().goons[0].health < hp_before,
                "Batman move {move_name} (down={down}, up={up}, jump={jump}) failed to damage goon"
            );
        }
        // CapeSpin sweeps multiple surrounding goons in one swing.
        {
            let squad = gc.bank_goons.as_mut().unwrap();
            let anchor_x = squad.goons[0].x;
            let anchor_y = squad.goons[0].y;
            squad.goons[0].health = 200;
            squad.goons[0].invincible = false;
            squad.goons[0].set_state(GoonState::Stand);
            squad.goons[1].x = anchor_x - 65.0;
            squad.goons[1].y = anchor_y;
            squad.goons[1].health = 200;
            squad.goons[1].active = true;
            squad.goons[1].invincible = false;
            squad.goons[1].set_state(GoonState::Stand);
            gc.player.x = (anchor_x - 5.0) - d2a.level_origin_game_local.x;
            gc.player.y = (anchor_y - 75.0) - d2a.level_origin_game_local.y;
            gc.player.state = PlayerState::Stand;
            gc.player.state_tick = 0;
        }
        let h0_before = gc.bank_goons.as_ref().unwrap().goons[0].health;
        let h1_before = gc.bank_goons.as_ref().unwrap().goons[1].health;
        inp.set(VK_S, true);
        inp.set(VK_D, true);
        for _ in 0..10 {
            gc.tick(&mut inp, &g2a);
        }
        assert!(
            gc.bank_goons.as_ref().unwrap().goons[0].health < h0_before
                && gc.bank_goons.as_ref().unwrap().goons[1].health < h1_before,
            "CapeSpin must hit goons on both sides simultaneously"
        );
        let _ = VK_RIGHT;
    }

    #[test]
    fn level2b_all_pickups_are_above_walkable_floors_and_collectible() {
        let g2b = CollisionMask::for_stage(StageId::Level2B);
        let d2b = StageId::Level2B.descriptor();
        for (i, p) in StageId::Level2B.labs_batarang_pickups().iter().enumerate() {
            assert!(
                !g2b.solid_level_pos(d2b.to_level_pos(crate::stage::GamePos::new(p.x, p.y))),
                "Level 2B pickup[{i}] ({}) sits inside solid terrain",
                p.name
            );
            if p.name == "item_br01" {
                // item_br01 hangs in the final UP elevator shaft (`elevator_01_0000`, limit_y=0).
                let e0 = crate::stage::labs2b::ELEVATORS[0];
                assert!((p.x - e0.x).abs() < 35.0 && p.y <= e0.y && p.y >= e0.limit_y as f32);
                let mut game = Game::new();
                game.screen = AppScreen::Playing;
                game.start_stage(StageId::Level2B);
                game.labs_elevators[0].y = p.y + 80.0;
                game.player.x = e0.x - d2b.level_origin_game_local.x;
                game.player.y = (game.labs_elevators[0].y - 75.0) - d2b.level_origin_game_local.y;
                game.player.dy = 0.0;
                game.player.jumping = false;
                let mut inp = InputState::default();
                for _ in 0..25 {
                    game.tick(&mut inp, &g2b);
                }
                assert!(game.pickups[i], "Riding elevator_01_0000 must collect item_br01");
                continue;
            }
            let mut floor_below = None;
            for dy in 0..300 {
                let y = p.y + dy as f32;
                if g2b.solid_level_pos(d2b.to_level_pos(crate::stage::GamePos::new(p.x, y))) {
                    floor_below = Some(y);
                    break;
                }
            }
            let fy = floor_below.unwrap_or_else(|| {
                panic!("Level 2B pickup[{i}] ({}) has no reachable floor within 300px below y={}", p.name, p.y)
            });
            let stand_diff = (fy - 75.0) - p.y;
            assert!(
                (-70.0..=80.0).contains(&stand_diff),
                "Level 2B pickup[{i}] ({}) uncollectible height diff={stand_diff} (fy={fy}, py={})",
                p.name,
                p.y
            );

            // Simulate Batman standing/walking on the floor right under the pickup and verify collection.
            let mut game = Game::new();
            game.screen = AppScreen::Playing;
            game.start_stage(StageId::Level2B);
            game.player.x = p.x - d2b.level_origin_game_local.x;
            game.player.y = (fy - 75.0) - d2b.level_origin_game_local.y;
            game.player.dy = 0.0;
            game.player.jumping = false;
            let mut inp = InputState::default();
            if stand_diff > 20.0 {
                inp.set(super::VK_SPACE, true);
            }
            for _ in 0..8 {
                game.tick(&mut inp, &g2b);
            }
            assert!(
                game.pickups[i],
                "Batman failed to collect Level 2B pickup[{i}] ({}) from stand floor (diff={stand_diff})",
                p.name
            );
        }
    }

    #[test]
    fn level2b_pt05_right_podium_jump_clears_slab_and_lands_from_floor() {
        let ground=CollisionMask::for_stage(StageId::Level2B);
        let mut game=Game::new();
        game.screen=AppScreen::Playing;
        game.start_stage(StageId::Level2B);
        let ox=game.level_origin_x();
        let oy=game.level_origin_y();
        let gx=7550.0;
        // Recovered source-mask top and floor: no edits to canonical geometry.
        assert!(!ground.solid(gx-ox,3626.0-oy));
        assert!(ground.solid(gx-ox,3627.0-oy));
        assert!(ground.solid(gx-ox,3676.0-oy));
        assert!(!ground.solid(gx-ox,3677.0-oy));
        assert!(!ground.solid(gx-ox,3838.0-oy));
        assert!(ground.solid(gx-ox,3839.0-oy));
        // Seed the room floor only; jump and landing must use ordinary tick/input.
        game.player.x=gx-ox;
        game.player.y=3839.0-PLAYER_H-oy;
        game.player.dx=0.0;
        game.player.dy=0.0;
        game.player.jumping=false;
        game.player.on_ground=true;
        let mut input=InputState::default();
        input.set(VK_SPACE,true);
        game.tick(&mut input,&ground);
        assert_eq!(game.player.dy,-48.0);
        input.set(VK_SPACE,false);
        let mut min_feet=3839.0_f32;
        let mut landed=false;
        for _ in 0..40 {
            game.tick(&mut input,&ground);
            let feet=game.player.y+oy+PLAYER_H;
            min_feet=min_feet.min(feet);
            if !game.player.jumping && game.player.on_ground {
                assert!((3610.0..=3627.1).contains(&feet),"landed at wrong height {feet}");
                landed=true;
                break;
            }
        }
        assert!(min_feet<=3595.0,"jump must genuinely clear the top, not depend on snap: {min_feet}");
        assert!(landed,"must land on the right podium");
    }

    #[test]
    fn level2b_pt05_jump_assist_does_not_change_other_rooms_stages_or_platform_launches() {
        for (stage,gx,feet,on_platform,expected) in [
            (StageId::Level2B,7410.0,3838.0,false,-48.0),
            (StageId::Level2B,7350.0,3838.0,false,JUMP_VELOCITY),
            (StageId::Level2B,7550.0,3626.0,false,JUMP_VELOCITY),
            (StageId::Level2B,7550.0,3838.0,true,JUMP_VELOCITY),
            (StageId::Level2A,7550.0,3838.0,false,JUMP_VELOCITY),
            (StageId::Level1B,7550.0,3838.0,false,JUMP_VELOCITY),
        ] {
            let mut game=Game::new();
            game.screen=AppScreen::Playing;
            game.start_stage(stage);
            game.player.x=gx-game.level_origin_x();
            game.player.y=feet-PLAYER_H-game.level_origin_y();
            game.player.jumping=false;
            game.on_platform=on_platform;
            let mut input=InputState::default();
            input.set(VK_SPACE,true);
            game.process_jump_and_glide(&input);
            assert_eq!(game.player.dy,expected,"unexpected jump at {stage:?} gx={gx} feet={feet}");
        }
    }

    #[test]
    fn level2a_and_2b_jump_clears_thin_overhead_podium_while_blocking_real_ceilings() {
        use super::{VK_LEFT, VK_SPACE};

        // Level 2A screenshot room (gx=6100..6870): Batman jumps up-left from low_podium (y=3535)
        // under thin overhead upper_podium (3248..3301) onto left_podium (gx=6100..6379, y=3426).
        let g2a = CollisionMask::for_stage(StageId::Level2A);
        let d2a = StageId::Level2A.descriptor();
        let mut game = Game::new();
        game.screen = AppScreen::Playing;
        game.start_stage(StageId::Level2A);
        let mut inp = InputState::default();
        for _ in 0..105 {
            game.tick(&mut inp, &g2a);
        }
        game.player.x = 6700.0 - d2a.level_origin_game_local.x;
        game.player.y = (3535.0 - 75.0) - d2a.level_origin_game_local.y;
        game.player.dy = 0.0;
        game.player.jumping = false;
        game.player.dir = -1;

        let mut min_y = game.player.y + d2a.level_origin_game_local.y;
        let mut reached_left_podium = false;
        for t in 0..45 {
            inp.set(VK_SPACE, t < 24);
            inp.set(VK_LEFT, true);
            game.tick(&mut inp, &g2a);
            let gx = game.player.x + d2a.level_origin_game_local.x;
            let gy = game.player.y + d2a.level_origin_game_local.y;
            min_y = min_y.min(gy);
            if gx <= 6370.0 && gy <= 3375.0 && !game.player.jumping {
                reached_left_podium = true;
                break;
            }
        }
        assert!(
            min_y < 3325.0,
            "Batman should ascend past thin upper_podium (bottom 3301) instead of getting bonked at min_y={min_y}"
        );
        assert!(
            reached_left_podium,
            "Batman should clear the gap from low_podium to left_podium cleanly (final pos=({:.1},{:.1}))",
            game.player.x + d2a.level_origin_game_local.x,
            game.player.y + d2a.level_origin_game_local.y
        );

        // Real thick corridor ceilings in Level 2A (gx=600, hall floor=2648 under ceiling=0..2519) must STILL block upward jumps.
        let mut ceil_game = Game::new();
        ceil_game.screen = AppScreen::Playing;
        ceil_game.start_stage(StageId::Level2A);
        inp = InputState::default();
        for _ in 0..105 {
            ceil_game.tick(&mut inp, &g2a);
        }
        ceil_game.player.x = 600.0 - d2a.level_origin_game_local.x;
        ceil_game.player.y = (2648.0 - 75.0) - d2a.level_origin_game_local.y;
        ceil_game.player.dy = 0.0;
        ceil_game.player.jumping = false;
        let start_y = ceil_game.player.y + d2a.level_origin_game_local.y;
        let mut ceil_min_y = start_y;
        for t in 0..20 {
            inp.set(VK_SPACE, t < 15);
            ceil_game.tick(&mut inp, &g2a);
            ceil_min_y = ceil_min_y.min(ceil_game.player.y + d2a.level_origin_game_local.y);
        }
        assert!(
            ceil_min_y > 2519.0,
            "Thick room ceiling (0..2519) must still block Batman (reached ceil_min_y={ceil_min_y})"
        );
    }
}

#[cfg(test)]
#[path = "pt01_contact_tests.rs"]
pub(crate) mod pt01_contact_tests;

 
// A human-playtest regression: enter the real #1328 rising shaft from above,
// instead of positioning Batman artificially INSIDE the sensor (older QA).
// Level2B lifts are original one-way motors; reaching the limit deactivates one.
#[cfg(test)]
mod level2b_real_boarding_report_regression_tests {
    use super::{AppScreen, Game, InputState, PLAYER_H};
    use crate::collision::CollisionMask;
    use crate::stage::{labs2b, StageId};

    #[test]
    fn elevator03_natural_fall_from_open_entry_mounts_rises_and_carries() {
        let ground = CollisionMask::for_stage(StageId::Level2B);
        let mut game = Game::new();
        game.start_stage(StageId::Level2B);
        game.screen = AppScreen::Playing;
        let elev = labs2b::ELEVATORS[2];
        let desc = StageId::Level2B.descriptor();
        game.player.x = elev.x - desc.level_origin_game_local.x;
        // Fall from 120px above the visible deck, with ordinary native
        // gravity, collision and no manually set on_platform / hitBox overlap.
        game.player.y = elev.y - 120.0 - PLAYER_H - desc.level_origin_game_local.y;
        game.player.dy = 0.0;
        game.player.jumping = false;
        game.player.on_ground = false;
        assert!(!game.on_platform);
        assert!(!game.labs_elevators[2].moving);

        let mut input = InputState::default();
        for _ in 0..25 {
            game.tick(&mut input, &ground);
            if game.labs_elevators[2].moving {
                break;
            }
        }
        assert!(game.labs_elevators[2].moving, "normal falling approach must activate elevator_03");
        assert_eq!(game.current_platform_idx, Some(2));
        let y_after_mount = game.labs_elevators[2].y;
        for tick in 0..10 {
            game.tick(&mut input, &ground);
            assert!(
                game.on_platform && game.current_platform_idx == Some(2),
                "human-style rising lift ride detached unexpectedly on tick {tick}"
            );
        }
        assert!(
            game.labs_elevators[2].y < y_after_mount - 95.0,
            "elevator_03 must physically rise and carry Batman"
        );
    }


    // Start on actual walkable source-mask floors outside the elevator
    // sensor, then use only ordinary held directional input to board. No
    // pose injection after the initial nearby route fixture.
    #[test]
    fn pt07_lift_trace_walk_from_authored_lower_approaches() {
        let ground = CollisionMask::for_stage(StageId::Level2B);
        let desc = StageId::Level2B.descriptor();
        for (idx, floor, dir) in [(0usize,2648.25_f32,-1_i32),(1,3442.25,-1),(2,7151.25,1)] {
            let elev = labs2b::ELEVATORS[idx];
            let mut game = Game::new();
            game.start_stage(StageId::Level2B);
            game.screen = AppScreen::Playing;
            let gx = elev.x - dir as f32 * 350.0;
            let feet = floor - 1.0;
            game.player.x = gx - desc.level_origin_game_local.x;
            game.player.y = feet - PLAYER_H - desc.level_origin_game_local.y;
            game.player.state = super::PlayerState::Stand;
            game.player.dy = 0.0;
            game.player.dx = 0.0;
            game.player.jumping = false;
            game.player.on_ground = true;
            assert!(ground.solid(game.player.x, floor + 0.25 - desc.level_origin_game_local.y));
            assert!(!ground.solid(game.player.x, feet - desc.level_origin_game_local.y));
            let (bx0,by0,bx1,_) = elev.hitbox_bounds_at(elev.y);
            let gap = by0 - feet;
            assert!(gap > 0.0 && gap <= 16.0, "actual floor/sensor gap {gap}");
            let inside_x = if dir < 0 { bx1 - 4.0 } else { bx0 + 4.0 };
            assert!(ground.solid(inside_x - desc.level_origin_game_local.x, floor + 0.25 - desc.level_origin_game_local.y));
            assert!(!elev.hits_player_at(elev.y, inside_x, feet - PLAYER_H),
                "old proxy must miss even inside horizontal span");
            assert!(!elev.hits_player_at(elev.y, gx, feet - PLAYER_H));
            let key = if dir < 0 { super::VK_LEFT } else { super::VK_RIGHT };
            let mut input = InputState::default();
            input.set(key,true);
            let mut boarded = false;
            for tick in 0..35 {
                game.tick(&mut input,&ground);
                let state = game.labs_elevators[idx];
                let px = game.player.x + desc.level_origin_game_local.x;
                let py = game.player.y + desc.level_origin_game_local.y;
                println!("PT07_WALK_APPROACH idx={idx} tick={tick} x={px:.2} y={py:.2} motor_y={:.2} dy={:.2} moving={} active={} owner={:?} ground={} jumping={}",
                    state.y,state.dy,state.moving,state.active,game.active_platform_idx(),game.player.on_ground,game.player.jumping);
                if state.moving {
                    assert_eq!(game.active_platform_idx(),Some(idx));
                    boarded = true;
                    break;
                }
            }
            assert!(boarded, "{} failed to board from actual lower approach",elev.name);
            input.set(key,false);
            let mounted_y = game.labs_elevators[idx].y;
            for tick in 0..12 {
                game.tick(&mut input,&ground);
                assert_eq!(game.active_platform_idx(),Some(idx),"{} lost rider tick {tick}",elev.name);
                assert!(!ground.solid(game.player.x,game.player.y+PLAYER_H*0.5),
                    "{} carried Batman into the lower shaft wall at tick {tick}",elev.name);
            }
            let ascent = mounted_y-game.labs_elevators[idx].y;
            assert!(ascent >= 120.0,"{} failed to rise: {ascent}",elev.name);
            println!("PT07_WALK_RESULT idx={idx} gap={gap:.3} ascent={ascent:.2}");

            // Complete the authored ride without reassigning the motor or
            // avatar position. A real exit checkpoint on lift 1 may start
            // the intended story transition before the motor reaches zero.
            let limit = elev.limit_y as f32;
            let budget = ((game.labs_elevators[idx].y-limit)/12.0).ceil().max(0.0) as usize + 4;
            for tick in 0..budget {
                if !game.labs_elevators[idx].active || (idx==0 && game.level2b_exit_reached) { break; }
                assert_eq!(game.active_platform_idx(),Some(idx),"{} lost rider before upper arrival tick {tick}",elev.name);
                game.tick(&mut input,&ground);
            }
            let motor = game.labs_elevators[idx];
            if idx==0 && game.level2b_exit_reached {
                assert!(game.fadeout_tick.is_some(),"authored exit must start the transition");
                println!("PT07_WALK_END idx={idx} authored_exit=true motor_y={:.2}",motor.y);
            } else {
                assert_eq!(motor.y,limit,"{} did not reach its original limit",elev.name);
                assert!(!motor.active && !motor.moving && motor.dy==0.0);
                assert_eq!(game.active_platform_idx(),None);
                assert!(!ground.solid(game.player.x,game.player.y+PLAYER_H*0.5),
                    "{} upper arrival embeds Batman in solid wall",elev.name);
                let px=game.player.x+desc.level_origin_game_local.x;
                let py=game.player.y+desc.level_origin_game_local.y;
                println!("PT07_WALK_END idx={idx} authored_exit=false motor_y={:.2} player=({px:.2},{py:.2})",motor.y);
            }
        }
    }

    #[test]
    fn pt07_lift_trace_grounded_entry_guards() {
        let elev = labs2b::ELEVATORS[1];
        let (bx0,by0,_,_) = elev.hitbox_bounds_at(elev.y);
        // These isolate admission logic; the route test above supplies actual
        // floor/collision and input evidence. Never mount in midair, outside
        // the horizontal hitbox, at excess gap, or after motor completion.
        for (case,x,gap,grounded,jumping,completed,expected) in [
            ("grounded_gap",elev.x,8.0,true,false,false,true),
            ("airborne",elev.x,8.0,false,false,false,false),
            ("jumping",elev.x,8.0,true,true,false,false),
            ("outside_x",bx0-30.0,8.0,true,false,false,false),
            ("outer_lip",elev.x+200.0,8.0,true,false,false,false),
            ("too_high",elev.x,17.0,true,false,false,false),
            ("completed",elev.x,8.0,true,false,true,false),
        ] {
            let mut game = Game::new();
            game.start_stage(StageId::Level2B);
            game.screen = AppScreen::Playing;
            game.player.x=x-game.level_origin_x();
            game.player.y=by0-gap-PLAYER_H-game.level_origin_y();
            game.player.dy=0.0;
            game.player.jumping=jumping;
            game.player.on_ground=grounded;
            if completed {
                game.labs_elevators[1].y=elev.limit_y as f32;
                game.labs_elevators[1].active=false;
            }
            game.update_labs_elevators();
            assert_eq!(game.labs_elevators[1].moving,expected,"{case}");
            assert_eq!(game.active_platform_idx(),if expected {Some(1)} else {None},"{case}");
            println!("PT07_WALK_GUARD case={case} mounted={expected}");
        }
    }

    #[test]
    fn visibly_standing_deck_pose_mounts_all_three_up_lifts_but_completed_lifts_stay_stopped() {
        let ground = CollisionMask::for_stage(StageId::Level2B);
        let desc = StageId::Level2B.descriptor();
        let mut game = Game::new();
        let mut input = InputState::default();
        for (idx, &elev) in labs2b::ELEVATORS.iter().enumerate() {
            game.start_stage(StageId::Level2B);
            game.screen = AppScreen::Playing;
            game.player.x = elev.x - desc.level_origin_game_local.x;
            // Original #1328/#1330 visual deck is about 14 game px above
            // its pivot; place Batman's 75px native collision feet on deck,
            // not at the earlier test's 30-95px arbitrary offset.
            game.player.y = elev.y - 14.0 - PLAYER_H - desc.level_origin_game_local.y;
            game.player.dy = 0.0;
            game.player.jumping = false;
            game.player.on_ground = false;
            game.tick(&mut input, &ground);
            assert!(game.labs_elevators[idx].moving, "{} should engage under Batman's feet", elev.name);
            assert_eq!(game.current_platform_idx, Some(idx));

            // Source AVM1 deletes the lift's callback at its vertical limit.
            let limit = elev.limit_y as f32;
            game.labs_elevators[idx].y = limit;
            game.labs_elevators[idx].dy = 0.0;
            game.labs_elevators[idx].moving = false;
            game.labs_elevators[idx].active = false;
            game.on_platform = false;
            game.current_platform_idx = None;
            for _ in 0..4 {
                game.tick(&mut input, &ground);
            }
            assert_eq!(game.labs_elevators[idx].y, limit);
            assert!(!game.labs_elevators[idx].moving);
        }
    }
}

#[cfg(test)]
mod pt02_projectile_diagnostics {
    use super::*;
    use crate::bank_biker::BikerState;
    use crate::bank_goons::GoonState;
    use crate::labs_bird::BirdState;

    #[test]
    fn pt02_projectile_exact_lifetime_boundary() {
        // Recovered shootWeapon callback stops ONLY when abs(dx)>500.
        // Retain at equality; the next outward update must retire the shot.
        // Native removal is not equivalent to original clip relocation.
        for stage in [StageId::Level1B, StageId::Level2A] {
            let mut game = Game::new();
            game.start_stage(stage);
            game.player.x = -game.level_origin_x();
            assert_eq!(game.player.x + game.level_origin_x(), 0.0);
            for dir in [-1_i32, 1_i32] {
                for distance in [499.0_f32, 500.0, 501.0] {
                    let sign = dir as f32;
                    let initial = (distance - 50.0) * sign;
                    game.shots.clear();
                    game.shots.push(Shot::new(initial, 0.0, dir));
                    game.update_shots();
                    let native_retained = !game.shots.is_empty();
                    let source_callback_active = distance <= 500.0;
                    assert_eq!(native_retained, source_callback_active);
                    if native_retained {
                        assert_eq!(game.shots[0].prev_x, initial);
                        assert_eq!(game.shots[0].x, distance * sign);
                    }
                    println!("PT02_PROJECTILE_BOUNDARY stage={stage:?} dir={dir} distance={distance} native_retained={native_retained} source_callback_active={source_callback_active}");
                    if native_retained {
                        game.update_shots();
                        assert!(game.shots.is_empty(), "outward shot must retire after crossing 500 px");
                    }
                }
            }
        }
    }

    #[test]
    fn pt02_projectile_competing_consumers() {
        // Deliberately staged overlapping consumers. The normally inert
        // eagle1 control is authored; attached and duplicated birds are
        // synthetic diagnostic cases, not original gameplay encounters.
        for (stage, label, goon_enabled, biker_enabled, attached_birds) in [
            (StageId::Level1B, "goon_only", true, false, 0_usize),
            (StageId::Level1B, "biker_only", false, true, 0),
            (StageId::Level1B, "goon_biker", true, true, 0),
            (StageId::Level2A, "goon_inert_eagle", true, false, 0),
            (StageId::Level2A, "goon_attached_eagle", true, false, 1),
            (StageId::Level2A, "goon_two_attached_eagles", true, false, 2),
        ] {
            let ground = CollisionMask::for_stage(stage);
            let mut game = Game::new();
            game.start_stage(stage);
            game.screen = AppScreen::Playing;
            game.pickups.fill(true);
            game.labs_health_collected = true;
            let (gx, gy, hp) = {
                let squad = game.bank_goons.as_mut().unwrap();
                for goon in &mut squad.goons {
                    goon.active = false;
                }
                let goon = &mut squad.goons[0];
                goon.active = goon_enabled;
                goon.set_state(GoonState::Stand);
                (goon.x, goon.y, goon.health)
            };
            let by = gy - 30.0;
            game.player.x = gx - 200.0 - game.level_origin_x();
            game.player.y = gy - 75.0 - game.level_origin_y();
            game.player.state = PlayerState::Stand;
            game.player.dir = 1;
            game.player.dx = 0.0;
            game.player.dy = 0.0;
            game.player.jumping = false;
            game.player.on_ground = true;
            if let Some(biker) = &mut game.bank_biker {
                biker.active = biker_enabled;
                biker.x = gx - biker.speed * biker.dir;
                biker.y = gy;
                biker.set_state(BikerState::Drive);
            }
            if stage == StageId::Level2A {
                let eagle = &mut game.labs_eagles[0];
                assert!(!eagle.ai_attached);
                eagle.x = gx;
                eagle.y = by;
                if attached_birds > 0 {
                    eagle.ai_attached = true;
                    // Attack frame zero avoids flight displacement while
                    // keeping this synthetic bird eligible for projectile hits.
                    eagle.set_state(BirdState::Attack);
                }
                if attached_birds == 2 {
                    let clone = game.labs_eagles[0].clone();
                    game.labs_eagles.push(clone);
                }
            }
            let score_before = game.score;
            let health_before = game.health;
            game.shots.clear();
            // Index 0 is a shared candidate; index 1 is a separate survivor.
            game.shots.push(Shot::new(gx, by, 1));
            game.shots.push(Shot::new(gx - 300.0, by, 1));
            let mut input = InputState::default();
            game.tick(&mut input, &ground);

            let goon_damage = hp - game.bank_goons.as_ref().unwrap().goons[0].health;
            let biker_defeated = game.bank_biker.as_ref().map_or(false, |b| b.state == BikerState::Fall);
            let bird_damage: i32 = game.labs_eagles.iter().map(|b| 30 - b.health).sum();
            let score_delta = game.score - score_before;
            assert_eq!(goon_damage, if goon_enabled { 5 } else { 0 }, "{label}");
            assert_eq!(biker_defeated, biker_enabled, "{label}");
            assert_eq!(bird_damage, attached_birds as i32 * 10, "{label}");
            assert_eq!(score_delta, if biker_enabled { 100 } else { 0 }, "{label}");
            assert_eq!(game.health, health_before, "{label}");
            assert_eq!(game.shots.len(), 1, "shared index dedup: {label}");
            assert_eq!(game.shots[0].prev_x, gx - 300.0, "{label}");
            assert_eq!(game.shots[0].x, gx - 300.0 + 50.0, "{label}");
            println!("PT02_PROJECTILE_COMPETITION stage={stage:?} case={label} goon_damage={goon_damage} biker_defeated={biker_defeated} bird_damage={bird_damage} score_delta={score_delta} remaining_shots={}", game.shots.len());
        }
    }
}

