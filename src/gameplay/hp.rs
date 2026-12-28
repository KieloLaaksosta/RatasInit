use crate::assets::animation::AnimationState;
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

const HIT_DURATION: u64 = 6;
const CD_COLOR: Color = Color::srgb(0.20, 0.78, 0.35);
const CD_BG: Color = Color::srgb(0.12, 0.14, 0.18);
const CD_DAMAGE: Color = Color::srgb(0.95, 0.25, 0.22);

const BAR_HEIGHT: f32 = 8.0;
const POINT_WIDTH: f32 = 1.0;

#[derive(Component)]
pub struct ConditionPoints {
    max_cp: f32,
    cp: f32,
    hit_tick: Option<u64>,
    hit_amount: f32,
}

impl ConditionPoints {
    pub fn new(max: f32) -> Self {
        Self {
            max_cp: max,
            cp: max,
            hit_tick: None,
            hit_amount: 0.0,
        }
    }

    fn damage(&mut self, amount: f32) {
        self.hit_tick = None;
        self.hit_amount += amount;
        self.cp = (self.cp - amount).max(0.0);
    }

    fn ratio(&self) -> f32 {
        if self.max_cp <= 0.0 {
            0.0
        } else {
            (self.cp / self.max_cp).clamp(0.0, 1.0)
        }
    }

    fn damage_ratio(&self) -> f32 {
        if self.max_cp <= 0.0 {
            0.0
        } else {
            (self.hit_amount / self.max_cp).clamp(0.0, 1.0 - self.ratio())
        }
    }
}

#[derive(Component)]
pub struct CdDisplay {
    source: Entity,
    offset_y: f32,
    scale: Vec2,
}

#[derive(Component)]
pub struct CdFillBar {
    display: Entity,
}

#[derive(Component)]
pub struct CdDamageBar {
    display: Entity,
}

pub fn update_condition_points(
    mut commands: Commands,
    anim: Res<AnimationState>,
    mut query: Query<(Entity, &mut ConditionPoints)>,
) {
    for (entity, mut cp) in &mut query {
        match cp.hit_tick {
            None if cp.hit_amount > 0.0 => {
                cp.hit_tick = Some(anim.tick);
            }
            Some(start_tick) if anim.tick.saturating_sub(start_tick) > HIT_DURATION => {
                cp.hit_tick = None;
                cp.hit_amount = 0.0;
            }
            _ => {}
        }

        if cp.cp <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

pub fn spawn_cd_display(
    commands: &mut Commands,
    map: Entity,
    cd_source: Entity,
    offset_y: f32,
    scale: Vec2,
) -> Entity {
    let width = POINT_WIDTH * scale.x;
    let height = BAR_HEIGHT * scale.y;

    let display = commands
        .spawn((
            CdDisplay {
                source: cd_source,
                offset_y,
                scale,
            },
            Transform::from_xyz(0.0, offset_y, 1.0),
            Visibility::default(),
            ChildOf(map),
        ))
        .id();

    commands.spawn((
        Sprite::from_color(CD_BG, Vec2::new(width, height)),
        Transform::from_xyz(0.0, 0.0, 0.0),
        ChildOf(display),
    ));

    commands.spawn((
        CdDamageBar { display },
        Sprite::from_color(CD_DAMAGE, Vec2::new(0.0, height)),
        Transform::from_xyz(-width * 0.5, 0.0, 0.1),
        ChildOf(display),
    ));

    commands.spawn((
        CdFillBar { display },
        Sprite::from_color(CD_COLOR, Vec2::new(width, height)),
        Transform::from_xyz(-width * 0.5, 0.0, 0.2),
        ChildOf(display),
    ));

    display
}

pub fn update_cd_displays(
    mut commands: Commands,
    sources: Query<
        (&ConditionPoints, &Transform),
        (Without<CdDisplay>, Without<CdFillBar>, Without<CdDamageBar>),
    >,
    mut displays: Query<
        (Entity, &CdDisplay, &mut Transform),
        (Without<CdFillBar>, Without<CdDamageBar>),
    >,
    mut fill_bars: Query<(&CdFillBar, &mut Sprite, &mut Transform), Without<CdDamageBar>>,
    mut damage_bars: Query<(&CdDamageBar, &mut Sprite, &mut Transform), Without<CdFillBar>>,
) {
    for (display_entity, display, mut display_tf) in &mut displays {
        let Ok((cp, source_tf)) = sources.get(display.source) else {
            commands.entity(display_entity).despawn();
            continue;
        };

        display_tf.translation.x = source_tf.translation.x;
        display_tf.translation.y = source_tf.translation.y - display.offset_y;
        display_tf.rotation = Quat::from_axis_angle(Vec3::Z, FRAC_PI_2);

        let full_width = POINT_WIDTH * display.scale.x;
        let height = BAR_HEIGHT * display.scale.y;

        let fill_ratio = cp.ratio();
        let fill_width = full_width * fill_ratio;

        for (bar, mut sprite, mut tf) in &mut fill_bars {
            if bar.display != display_entity {
                continue;
            }
            sprite.custom_size = Some(Vec2::new(fill_width, height));
            tf.translation.x = -full_width * 0.5 + fill_width * 0.5;
        }

        let dmg_ratio = if cp.hit_tick.is_some() {
            cp.damage_ratio()
        } else {
            0.0
        };
        let dmg_width = full_width * dmg_ratio;
        let dmg_start_x = -full_width * 0.5 + fill_width;

        for (bar, mut sprite, mut tf) in &mut damage_bars {
            if bar.display != display_entity {
                continue;
            }
            sprite.custom_size = Some(Vec2::new(dmg_width, height));
            tf.translation.x = dmg_start_x + dmg_width * 0.5;
        }
    }
}
