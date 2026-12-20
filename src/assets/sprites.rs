use bevy::prelude::*;
use std::ops::Range;
use std::time::Duration;

macro_rules! define_sprites {
    (
        $(
            $variant:ident => ($min_x:expr, $min_y:expr, $max_x:expr, $max_y:expr)
        ),* $(,)?
    ) => {
        #[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
        #[repr(usize)]
        pub enum SpriteId {
            $($variant),*
        }

        impl SpriteId {
            pub const ALL: &'static [SpriteId] = &[
                $(SpriteId::$variant),*
            ];

            pub fn rect(self) -> URect {
                match self {
                    $(
                        SpriteId::$variant => URect::new($min_x, $min_y, $max_x, $max_y),
                    )*
                }
            }
        }
    };
}

define_sprites! {
    Player => (25, 40, 33, 48),
    AlienEarth => (116, 65, 148, 97),
}

#[derive(Resource)]
pub struct SpriteAtlas {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}

impl SpriteAtlas {
    pub fn new(
        image: Handle<Image>,
        sheet_size: UVec2,
        layouts: &mut Assets<TextureAtlasLayout>,
    ) -> Self {
        let mut layout = TextureAtlasLayout::new_empty(sheet_size);

        for (expected_index, &sprite_id) in SpriteId::ALL.iter().enumerate() {
            let index = layout.add_texture(sprite_id.rect());
            debug_assert_eq!(index, expected_index);
            debug_assert_eq!(index, sprite_id as usize);
        }

        let layout_handle = layouts.add(layout);

        Self {
            image,
            layout: layout_handle,
        }
    }

    pub fn get(&self, id: SpriteId) -> Sprite {
        Sprite {
            image: self.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: self.layout.clone(),
                index: id as usize,
            }),
            ..default()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimClip {
    pub start: usize,
    pub len: usize,
}

impl AnimClip {
    pub const fn new(start: usize, len: usize) -> Self {
        Self { start, len }
    }

    pub const fn range(self) -> Range<usize> {
        self.start..self.start.saturating_add(self.len)
    }
}

#[derive(Resource)]
pub struct AnimationAtlas {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub grid: SheetGrid,
}

impl AnimationAtlas {
    pub fn from_grid(
        image: Handle<Image>,
        grid: SheetGrid,
        layouts: &mut Assets<TextureAtlasLayout>,
    ) -> Self {
        let layout = layouts.add(grid.to_layout());
        Self {
            image,
            layout,
            grid,
        }
    }

    pub fn sprite_for_clip(&self, clip: AnimClip) -> Sprite {
        Sprite {
            image: self.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: self.layout.clone(),
                index: clip.start,
            }),
            ..default()
        }
    }
}

#[derive(Resource, Default)]
pub struct AnimationState {
    pub tick: u64,
}

#[derive(Component)]
pub struct Animated {
    pub clip: AnimClip,
    pub ticks_per_frame: u64,
    pub looping: bool,
    pub frame_offset: usize,
    pub last_tick: u64,
    pub finished: bool,
}

impl Animated {
    pub fn new(clip: AnimClip, ticks_per_frame: u64, looping: bool) -> Self {
        Self {
            clip,
            ticks_per_frame: ticks_per_frame.max(1),
            looping,
            frame_offset: 0,
            last_tick: 0,
            finished: false,
        }
    }

    pub fn set_clip(&mut self, clip: AnimClip, current_tick: u64, sprite: &mut Sprite) {
        if self.clip == clip && !self.finished {
            return;
        }
        self.clip = clip;
        self.frame_offset = 0;
        self.last_tick = current_tick;
        self.finished = false;
        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = clip.start;
        }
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
    mut query: Query<(&mut Animated, &mut Sprite)>,
) {
    for (mut anim, mut sprite) in &mut query {
        if anim.clip.len == 0 || anim.finished {
            continue;
        }

        let elapsed = state.tick.saturating_sub(anim.last_tick);
        if elapsed < anim.ticks_per_frame {
            continue;
        }

        let steps = (elapsed / anim.ticks_per_frame) as usize;
        anim.last_tick = state.tick;

        if anim.looping {
            anim.frame_offset = (anim.frame_offset + steps) % anim.clip.len;
        } else {
            let next = anim.frame_offset.saturating_add(steps);
            if next >= anim.clip.len {
                anim.frame_offset = anim.clip.len - 1;
                anim.finished = true;
            } else {
                anim.frame_offset = next;
            }
        }

        if let Some(atlas) = &mut sprite.texture_atlas {
            atlas.index = anim.clip.start + anim.frame_offset;
        }
    }
}
