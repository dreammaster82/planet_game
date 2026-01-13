use bevy::{prelude::*, window::WindowResolution};
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq)]
enum BodyType {
    Star,
    Planet,
    GasGiant
}

#[derive(Component)]
struct CosmicBody {
    name: String,
    body_type: BodyType,
    orbit_radius: f32,
    orbit_speed: f32,
    current_angle: f32
}

#[derive(Resource)]
struct TimeScale {
    scale: f32
}

const PLANET_NAMES: [&str; 8] = ["Меркурий", "Венера", "Земля", "Марс", "Юпитер", "Сатурн", "Уран", "Нептун"];

const PLANET_COLORS: [Color; 8] = [
    Color::linear_rgb(0.7, 0.7, 0.7), // Меркурий
    Color::linear_rgb(0.9, 0.6, 0.2), // Венера
    Color::linear_rgb(0.2, 0.5, 0.9), // Земля
    Color::linear_rgb(0.9, 0.3, 0.2), // Марс
    Color::linear_rgb(0.9, 0.7, 0.4), // Юпитер
    Color::linear_rgb(0.9, 0.8, 0.5), // Сатурн
    Color::linear_rgb(0.4, 0.7, 0.9), // Уран
    Color::linear_rgb(0.2, 0.4, 0.9), // Нептун
];

const PLANET_RADII: [f32; 8] = [5.0, 8.0, 9.0, 7.0, 25.0, 22.0, 15.0, 14.0];
const ORBIT_RADII: [f32; 8] = [100.0, 140.0, 180.0, 220.0, 300.0, 380.0, 440.0, 500.0];
const ORBIT_SPEEDS: [f32; 8] = [1.5, 1.2, 1.0, 0.8, 0.4, 0.3, 0.2, 0.15];

const SUN_RADIUS: f32 = 30.0;
const SUN_COLOR: Color = Color::linear_rgb(0.96, 0.75, 0.1);

fn main() {
    App::new()
    .add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Игра планет".to_owned(),
            resolution: WindowResolution::new(1200, 800),
            ..default()
        }),
        ..default()
    }))
    .insert_resource(TimeScale { scale: 1.0 })
    // set the global default clear color
    .insert_resource(ClearColor(Color::BLACK))
    .add_systems(Startup, (setup_camera, setup_planets))
    .run();
}

//Настройка камеры
fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

//Настйрока планет
fn setup_planets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>,mut materials: ResMut<Assets<ColorMaterial>>) {
    // Создание Солнца
    commands.spawn((
        Mesh2d(meshes.add(Circle::new(SUN_RADIUS))),
        MeshMaterial2d(materials.add(SUN_COLOR)),
        Transform::from_xyz(0.0, 0.0, 0.0),
        CosmicBody {
            name: "Солнце".to_owned(),
            body_type: BodyType::Star,
            orbit_radius: 0.0,
            orbit_speed: 0.0,
            current_angle: 0.0,
        },
    ));

    // Создание планет
    for i in 0..8 {
        let angle = (i as f32) * 2.0 * PI / 8.0; // Равномерное распределение
        // Позиция на орбите
        let x = ORBIT_RADII[i] * angle.cos();
        let y = ORBIT_RADII[i] * angle.sin();
        // Создаем планету
        commands.spawn((
            Mesh2d(meshes.add(Circle::new(PLANET_RADII[i]))),
            MeshMaterial2d(materials.add(ColorMaterial{color: PLANET_COLORS[i], ..default()})),
            Transform::from_xyz(x, y, 0.0),
            CosmicBody {
                name: PLANET_NAMES[i].to_owned(),
                body_type: if i >= 4 { BodyType::GasGiant } else { BodyType::Planet },
                orbit_radius: ORBIT_RADII[i],
                orbit_speed: ORBIT_SPEEDS[i],
                current_angle: angle,
            },
        ));

        // Создаем орбиту (пустой круг)
        commands.spawn((
            Mesh2d(meshes.add(Annulus::new(ORBIT_RADII[i], ORBIT_RADII[i] + 0.2))),
            MeshMaterial2d(materials.add(Color::linear_rgba(0.3, 0.3, 0.5, 0.3))),
            Transform::from_xyz(0., 0., -1.0), // Под планетой
        ));
    }

}
