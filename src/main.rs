//! # Bevy Interactive Cubes
//!
//! A 3D interactive scene demonstrating Bevy's rendering capabilities combined with
//! mouse-based interactions using bevy_mod_picking.
//!
//! ## Features:
//! - 3D camera with perspective view
//! - Directional lighting for realistic shading
//! - Floor plane as the scene base
//! - Grid of interactive 3D cubes
//! - Click interaction: changes cube color to random color
//! - Hover interaction: scales cube up when hovered, returns to normal when unhovered

use bevy::prelude::*;
use bevy_mod_picking::prelude::*;
use rand::Rng;

// =============================================================================
// CONSTANTS
// =============================================================================

/// Number of cubes along each axis (creates a GRID_SIZE x GRID_SIZE grid)
const GRID_SIZE: i32 = 4;

/// Spacing between cube centers
const CUBE_SPACING: f32 = 2.0;

/// Default cube size (half-extent)
const CUBE_SIZE: f32 = 0.5;

/// Scale multiplier when hovering over a cube
const HOVER_SCALE: f32 = 1.3;

/// Height of cubes above the floor plane
const CUBE_HEIGHT: f32 = 0.5;

// =============================================================================
// COMPONENTS
// =============================================================================

/// Marker component to identify interactive cubes in our scene
#[derive(Component)]
struct InteractiveCube;

/// Component to store the original scale of a cube for hover reset
#[derive(Component)]
struct OriginalScale(Vec3);

// =============================================================================
// MAIN ENTRY POINT
// =============================================================================

fn main() {
    App::new()
        // Add default Bevy plugins (windowing, rendering, input, etc.)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bevy Interactive Cubes - Click to change color, Hover to scale".into(),
                resolution: (1280.0, 720.0).into(),
                ..default()
            }),
            ..default()
        }))
        // Add picking plugins for mouse interaction
        // DefaultPickingPlugins includes raycast-based 3D picking
        .add_plugins(DefaultPickingPlugins)
        // Add our custom plugin for the interactive scene
        .add_plugins(InteractiveCubesPlugin)
        .run();
}

// =============================================================================
// PLUGIN DEFINITION
// =============================================================================

/// Plugin that encapsulates all the interactive cubes functionality
pub struct InteractiveCubesPlugin;

impl Plugin for InteractiveCubesPlugin {
    fn build(&self, app: &mut App) {
        app
            // Setup system runs once at startup to create the scene
            .add_systems(Startup, setup_scene)
            // Runtime systems for handling interactions
            .add_systems(Update, (
                handle_cube_click,
                handle_cube_hover,
                handle_cube_unhover,
            ));
    }
}

// =============================================================================
// SETUP SYSTEMS
// =============================================================================

/// Sets up the 3D scene with camera, lighting, floor, and cubes
///
/// This system runs once at startup and creates:
/// - A 3D perspective camera positioned to view the scene
/// - Directional lighting for realistic shadows and shading
/// - A floor plane as the scene base
/// - A grid of interactive cubes
fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // -------------------------------------------------------------------------
    // CAMERA SETUP
    // -------------------------------------------------------------------------
    // Position the camera to look at the center of the cube grid from an angle
    let camera_position = Vec3::new(8.0, 10.0, 12.0);
    let look_at_target = Vec3::new(0.0, 0.0, 0.0);

    commands.spawn(Camera3dBundle {
        transform: Transform::from_translation(camera_position)
            .looking_at(look_at_target, Vec3::Y),
        ..default()
    });

    // -------------------------------------------------------------------------
    // LIGHTING SETUP
    // -------------------------------------------------------------------------
    // Directional light simulating sunlight from above and to the side
    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            illuminance: 15000.0,
            shadows_enabled: true,
            ..default()
        },
        transform: Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -std::f32::consts::FRAC_PI_4, // -45 degrees pitch (pointing down)
            std::f32::consts::FRAC_PI_4,  // 45 degrees yaw
            0.0,
        )),
        ..default()
    });

    // Add ambient light for softer shadows
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 200.0,
    });

    // -------------------------------------------------------------------------
    // FLOOR PLANE SETUP
    // -------------------------------------------------------------------------
    // Create a large flat plane as the floor
    let floor_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.3, 0.3, 0.35),
        perceptual_roughness: 0.8,
        ..default()
    });

    commands.spawn(PbrBundle {
        mesh: meshes.add(Plane3d::default().mesh().size(20.0, 20.0)),
        material: floor_material,
        transform: Transform::from_translation(Vec3::ZERO),
        ..default()
    });

    // -------------------------------------------------------------------------
    // CUBE GRID SETUP
    // -------------------------------------------------------------------------
    // Calculate offset to center the grid at origin
    let offset = (GRID_SIZE as f32 - 1.0) * CUBE_SPACING / 2.0;

    // Create the cube mesh once and reuse for all cubes
    let cube_mesh = meshes.add(Cuboid::new(CUBE_SIZE * 2.0, CUBE_SIZE * 2.0, CUBE_SIZE * 2.0));

    // Spawn a grid of cubes
    for x in 0..GRID_SIZE {
        for z in 0..GRID_SIZE {
            // Calculate world position for this cube
            let position = Vec3::new(
                x as f32 * CUBE_SPACING - offset,
                CUBE_HEIGHT,
                z as f32 * CUBE_SPACING - offset,
            );

            // Generate a unique starting color based on grid position
            let hue = (x as f32 / GRID_SIZE as f32 + z as f32 / GRID_SIZE as f32) / 2.0;
            let initial_color = Color::hsl(hue * 360.0, 0.7, 0.5);

            let cube_material = materials.add(StandardMaterial {
                base_color: initial_color,
                perceptual_roughness: 0.3,
                metallic: 0.1,
                ..default()
            });

            let original_scale = Vec3::splat(1.0);

            // Spawn the cube with picking capabilities
            commands.spawn((
                PbrBundle {
                    mesh: cube_mesh.clone(),
                    material: cube_material,
                    transform: Transform::from_translation(position)
                        .with_scale(original_scale),
                    ..default()
                },
                // Marker component for our cubes
                InteractiveCube,
                // Store original scale for hover reset
                OriginalScale(original_scale),
                // Enable picking on this entity - PickableBundle makes the mesh interactive
                PickableBundle::default(),
                // Event listeners for click and hover interactions
                On::<Pointer<Click>>::send_event::<CubeClickedEvent>(),
                On::<Pointer<Over>>::send_event::<CubeHoverStartEvent>(),
                On::<Pointer<Out>>::send_event::<CubeHoverEndEvent>(),
            ));
        }
    }

    info!("Scene setup complete: {} cubes spawned", GRID_SIZE * GRID_SIZE);
}

// =============================================================================
// CUSTOM EVENTS
// =============================================================================

/// Event triggered when a cube is clicked
#[derive(Event)]
struct CubeClickedEvent {
    entity: Entity,
}

impl From<ListenerInput<Pointer<Click>>> for CubeClickedEvent {
    fn from(event: ListenerInput<Pointer<Click>>) -> Self {
        CubeClickedEvent {
            entity: event.target,
        }
    }
}

/// Event triggered when hover starts on a cube
#[derive(Event)]
struct CubeHoverStartEvent {
    entity: Entity,
}

impl From<ListenerInput<Pointer<Over>>> for CubeHoverStartEvent {
    fn from(event: ListenerInput<Pointer<Over>>) -> Self {
        CubeHoverStartEvent {
            entity: event.target,
        }
    }
}

/// Event triggered when hover ends on a cube
#[derive(Event)]
struct CubeHoverEndEvent {
    entity: Entity,
}

impl From<ListenerInput<Pointer<Out>>> for CubeHoverEndEvent {
    fn from(event: ListenerInput<Pointer<Out>>) -> Self {
        CubeHoverEndEvent {
            entity: event.target,
        }
    }
}

// =============================================================================
// INTERACTION SYSTEMS
// =============================================================================

/// Handles cube click events by changing the cube's material to a random color
///
/// When a cube is clicked:
/// 1. Generate a random RGB color
/// 2. Create a new material with that color
/// 3. Replace the cube's existing material
fn handle_cube_click(
    mut events: EventReader<CubeClickedEvent>,
    mut commands: Commands,
    query: Query<&Handle<StandardMaterial>, With<InteractiveCube>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut rng = rand::thread_rng();

    for event in events.read() {
        // Get the current material handle for this cube
        if let Ok(_material_handle) = query.get(event.entity) {
            // Generate a random vibrant color
            let random_color = Color::hsl(
                rng.gen_range(0.0..360.0),  // Random hue
                rng.gen_range(0.6..1.0),     // High saturation for vibrant colors
                rng.gen_range(0.4..0.6),     // Medium lightness
            );

            // Create a new material with the random color
            let new_material = materials.add(StandardMaterial {
                base_color: random_color,
                perceptual_roughness: 0.3,
                metallic: 0.1,
                ..default()
            });

            // Replace the cube's material
            commands.entity(event.entity).insert(new_material);

            info!("Cube {:?} clicked - color changed", event.entity);
        }
    }
}

/// Handles hover start events by scaling up the cube
///
/// When the mouse cursor enters a cube's bounds:
/// 1. Read the cube's original scale
/// 2. Apply the hover scale multiplier
fn handle_cube_hover(
    mut events: EventReader<CubeHoverStartEvent>,
    mut query: Query<(&mut Transform, &OriginalScale), With<InteractiveCube>>,
) {
    for event in events.read() {
        if let Ok((mut transform, original_scale)) = query.get_mut(event.entity) {
            // Scale up the cube by the hover multiplier
            transform.scale = original_scale.0 * HOVER_SCALE;
        }
    }
}

/// Handles hover end events by returning the cube to its original scale
///
/// When the mouse cursor exits a cube's bounds:
/// 1. Read the cube's original scale
/// 2. Restore the original scale
fn handle_cube_unhover(
    mut events: EventReader<CubeHoverEndEvent>,
    mut query: Query<(&mut Transform, &OriginalScale), With<InteractiveCube>>,
) {
    for event in events.read() {
        if let Ok((mut transform, original_scale)) = query.get_mut(event.entity) {
            // Restore the original scale
            transform.scale = original_scale.0;
        }
    }
}
