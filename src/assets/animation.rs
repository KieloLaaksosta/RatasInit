use super::sprites::{Sheet, SpriteBank};
use bevy::prelude::*;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SheetGrid {
    pub tile_size: UVec2,
    pub columns: u32,
    pub rows: u32,
}

impl SheetGrid {
    pub const fn tile_index(&self, col: u32, row: u32) -> usize {
        (row * self.columns + col) as usize
    }

    pub const fn clip_from_row(&self, row: u32, start_col: u32, len: u32) -> AnimClip {
        let start = self.tile_index(start_col, row);
        AnimClip {
            start,
            len: len as usize,
        }
    }

    pub fn to_layout(&self) -> TextureAtlasLayout {
        TextureAtlasLayout::from_grid(
            self.tile_size,
            self.columns,
            self.rows,
            Some(UVec2::ONE),
            None,
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AnimClip {
    pub start: usize,
    pub len: usize,
}

impl AnimClip {
    #[allow(dead_code)]
    pub const fn new(start: usize, len: usize) -> Self {
        Self { start, len }
    }
}

pub fn register_grid_sheet(
    bank: &mut SpriteBank,
    sheet: Sheet,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    path: impl Into<String>,
    grid: SheetGrid,
) {
    let image: Handle<Image> = asset_server.load(path.into());
    let layout = layouts.add(grid.to_layout());
    bank.insert(sheet, image, layout);
}

#[derive(Resource, Default)]
pub struct AnimationState {
    pub tick: u64,
}

#[derive(Component)]
pub struct Animated {
    pub sheet: Sheet,
    pub clip: AnimClip,
    pub looping: bool,
    pub frame_offset: usize,
    pub last_tick: Option<u64>,
    pub finished: bool,
}

impl Animated {
    pub fn new(sheet: Sheet, clip: AnimClip, looping: bool) -> Self {
        Self {
            sheet,
            clip,
            looping,
            frame_offset: 0,
            last_tick: None,
            finished: false,
        }
    }

    pub fn set_clip(
        &mut self,
        clip: AnimClip,
        looping: bool,
        sprite: &mut Sprite,
        bank: &SpriteBank,
    ) {
        if self.clip == clip && self.looping == looping && !self.finished {
            return;
        }

        self.clip = clip;
        self.looping = looping;
        self.frame_offset = 0;
        self.last_tick = None;
        self.finished = false;

        let entry = bank.entry(self.sheet);
        sprite.image = entry.image.clone();
        sprite.texture_atlas = Some(TextureAtlas {
            layout: entry.layout.clone(),
            index: clip.start,
        });
    }
}

#[derive(Resource)]
pub struct AnimationClock {
    pub timer: Timer,
}

impl Default for AnimationClock {
    fn default() -> Self {
        Self {
            timer: Timer::new(Duration::from_millis(83), TimerMode::Repeating),
        }
    }
}

pub fn tick_animation_clock(
    time: Res<Time>,
    mut clock: ResMut<AnimationClock>,
    mut state: ResMut<AnimationState>,
) {
    clock.timer.tick(time.delta());
    let fired = clock.timer.times_finished_this_tick() as u64;
    state.tick = state.tick.saturating_add(fired);
}

pub struct SpriteAnimationPlugin;

impl Plugin for SpriteAnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AnimationState>()
            .init_resource::<AnimationClock>()
            .add_systems(Update, (tick_animation_clock, advance_animation).chain());
    }
}

pub fn advance_animation(
    state: Res<AnimationState>,
    bank: Res<SpriteBank>,
    mut query: Query<(&mut Animated, &mut Sprite)>,
) {
    for (mut anim, mut sprite) in &mut query {
        if anim.clip.len == 0 || anim.finished {
            continue;
        }

        let Some(last_tick) = anim.last_tick else {
            anim.last_tick = Some(state.tick);
            let entry = bank.entry(anim.sheet);
            sprite.image = entry.image.clone();
            sprite.texture_atlas = Some(TextureAtlas {
                layout: entry.layout.clone(),
                index: anim.clip.start,
            });
            continue;
        };

        let elapsed = state.tick.saturating_sub(last_tick);
        if elapsed == 0 {
            continue;
        }

        anim.last_tick = Some(last_tick.saturating_add(elapsed));

        let elapsed_usize = elapsed as usize;
        if anim.looping {
            anim.frame_offset = (anim.frame_offset + elapsed_usize) % anim.clip.len;
        } else {
            let next = anim.frame_offset.saturating_add(elapsed_usize);
            if next >= anim.clip.len {
                anim.frame_offset = anim.clip.len - 1;
                anim.finished = true;
            } else {
                anim.frame_offset = next;
            }
        }

        let entry = bank.entry(anim.sheet);
        sprite.image = entry.image.clone();
        sprite.texture_atlas = Some(TextureAtlas {
            layout: entry.layout.clone(),
            index: anim.clip.start + anim.frame_offset,
        });
    }
}
