use bevy::{prelude::*};
use std::ops::Mul;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, init_scene)
        .add_systems(Update, move_player)
        .run();
}


#[derive(Component)]
struct Ground;


/// Setup the initial scene 
fn init_scene(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // camera
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(15.0, 5.0, 15.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    // ground
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(20., 20.))),
        MeshMaterial3d(materials.add(Color::srgb(0.3, 0.5, 0.3))),
        Ground,
    ));
    // player
    commands.spawn((
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/animated/Player.glb"))),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    // light
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_translation(Vec3::ONE).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}


// ##### MOVEMENT ##### //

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

    println!("{}",movement);

    return movement;
}

fn translate_asset(
    translation : Vec3,
    time: Res<Time>,
    mut asset : Query<&mut Transform>,
) {
    for mut transform in &mut asset {
        transform.translation += translation.mul(time.delta_secs());
    }

}

fn move_player(
    keyboard_input : Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    asset : Query<&mut Transform>,
) {
    let movement = movement_input(keyboard_input);
    translate_asset(movement, time, asset);
}