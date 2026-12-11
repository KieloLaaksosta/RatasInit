use bevy::prelude::*;
use crate::assets::asset_paths::{asset_path, ESINEET_PATH};
use crate::assets::sprites::{SpriteAtlas, SpriteId};
use crate::physics::components::*;

pub struct RenderingPlugin;

impl Plugin for RenderingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup_camera, setup_sprite_atlas))
            .add_systems(Startup, create_test_object.after(setup_sprite_atlas));
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn setup_sprite_atlas(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let image: Handle<Image> = asset_server.load(asset_path(ESINEET_PATH));
    let sheet_size = UVec2::new(256, 256);
    let atlas = SpriteAtlas::new(image, sheet_size, &mut layouts);

    commands.insert_resource(atlas);
}

fn create_test_object(mut commands: Commands, atlas: Res<SpriteAtlas>) {
    commands.spawn((
        atlas.get(SpriteId::Player),
        NewtonianPhysicsBundle {
            position: Position { pos: Vec2::new(100.0, 50.0) },
            velocity: Velocity { vel: Vec2::new(250.0, 120.0) },
            mass: Mass::new(1.0),
            ..default()
        },
        RotationBundle {
            velocity: AngularVelocity { vel: (10.0) },
            ..default()
        },
        Transform::from_scale(Vec3::splat(4.0)),
    ));
}