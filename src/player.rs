// imports //
use bevy::{prelude::*};
use std::ops::Mul;

// global variables //
static DEBUG : bool = false;
static MODEL_PATH : &str = "models/animated/Player.glb";


pub struct MainPlayer;

impl Plugin for MainPlayer {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn);
        app.add_systems(Update, move_player);
    }
}

#[derive(Component)]
struct Player;

fn spawn(
    mut commands: Commands,
    asset_server: Res<AssetServer>,

) {
    commands.spawn((
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(MODEL_PATH))),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Player,
    ));
}


fn movement_input(
    keyboard_input : Res<ButtonInput<KeyCode>>,
) -> Vec3 {
    let mut movement = Vec3::ZERO; // horizontal movement direction movement.z goes back, movement.x goes right

    if  keyboard_input.pressed(KeyCode::KeyW) { // front
        movement.z -= 1.0;
    }
    if  keyboard_input.pressed(KeyCode::KeyS) { // back
        movement.z += 1.0;
    }
    if  keyboard_input.pressed(KeyCode::KeyA) { // left
        movement.x -= 1.0;
    }
    if  keyboard_input.pressed(KeyCode::KeyD) { // right
        movement.x += 1.0;
    }

    if DEBUG { println!("{}",movement); }

    return movement;
}

fn move_player(
    keyboard_input : Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut player_asset : Query<(&mut Transform, &mut Player)>,
) {
    let player_speed = 2.0;
    let movement = movement_input(keyboard_input);

    if DEBUG {println!("{:?}", player_asset)};

    for (mut transform, _player) in &mut player_asset {
        transform.translation += movement.mul(time.delta_secs()*player_speed);
    }
}
