use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

use super::*;
use crate::simulation::{Simulation, SimulationConfig, TickEvent};
use crate::world::{Entity, EntityKind};

const DT: f64 = 1.0 / 60.0;

struct Game {
    world: World,
    physics: ImpetusBridge,
}

impl Game {
    fn new() -> Self {
        Self {
            world: World::new(),
            physics: ImpetusBridge::new(&PhysicsConfig::default(), DT).unwrap(),
        }
    }

    fn add(&mut self, body_type: BodyType, shape: ColliderShape, position: [f64; 3]) -> EntityId {
        let mut entity = Entity::new("body", EntityKind::Prop);
        entity.position = position;
        self.physics
            .add_body(&RigidBodyDesc::for_entity(&entity, body_type, shape))
            .unwrap();
        self.world.spawn(entity)
    }

    /// A floor whose top is at height 0.
    fn floor(&mut self) -> EntityId {
        let shape = ColliderShape::Box {
            half_extents: [50.0, 1.0, 50.0],
        };
        self.add(BodyType::Static, shape, [0.0, -1.0, 0.0])
    }

    fn ball(&mut self, position: [f64; 3]) -> EntityId {
        let shape = ColliderShape::Sphere { radius: 0.5 };
        self.add(BodyType::Dynamic, shape, position)
    }

    fn run(&mut self, ticks: usize) -> Vec<PhysicsEvent> {
        let mut events = Vec::new();
        for _ in 0..ticks {
            self.physics.sync_from_world(&self.world).unwrap();
            events.extend(self.physics.step(DT).unwrap());
            self.physics.sync_to_world(&mut self.world).unwrap();
        }
        events
    }

    fn position(&self, id: EntityId) -> [f64; 3] {
        self.world.get(id).unwrap().position
    }
}

#[test]
fn ball_falls_lands_and_rests() {
    let mut game = Game::new();
    let floor = game.floor();
    let ball = game.ball([10.0, 3.0, -4.0]);

    let events = game.run(300);
    let [x, y, z] = game.position(ball);
    assert!((y - 0.5).abs() < 0.05, "ball rests at {y}");
    assert!((x - 10.0).abs() < 1e-6 && (z + 4.0).abs() < 1e-6);
    assert!(game.physics.are_touching(ball, floor));

    let PhysicsEvent::CollisionStarted {
        entity_a,
        entity_b,
        contact_point,
        normal,
    } = &events[0]
    else {
        panic!("{events:?}");
    };
    // The normal leads from the first to the second.
    let down = if *entity_a == ball { -1.0 } else { 1.0 };
    assert!([*entity_a, *entity_b].contains(&ball));
    assert!((normal[1] - down).abs() < 1e-3, "{normal:?}");
    // Right below the ball, although the floor has its center elsewhere.
    assert!((contact_point[0] - 10.0).abs() < 0.05, "{contact_point:?}");
    assert!(contact_point[1].abs() < 0.2, "{contact_point:?}");
    assert!((contact_point[2] + 4.0).abs() < 0.05, "{contact_point:?}");
}

#[test]
fn free_fall_follows_gravity() {
    let mut game = Game::new();
    let ball = game.ball([0.0, 100.0, 0.0]);
    game.run(60);
    // Half g t², with the error of the integration.
    assert!((game.position(ball)[1] - (100.0 - 4.905)).abs() < 0.1);
    assert!((game.physics.velocity(ball).unwrap()[1] + 9.81).abs() < 1e-6);
}

#[test]
fn gravity_can_be_off() {
    let mut game = Game::new();
    let entity = Entity::new("balloon", EntityKind::Prop);
    let shape = ColliderShape::Sphere { radius: 1.0 };
    let mut desc = RigidBodyDesc::for_entity(&entity, BodyType::Dynamic, shape);
    desc.gravity_enabled = false;
    game.physics.add_body(&desc).unwrap();
    let id = game.world.spawn(entity);
    game.run(60);
    assert_eq!(game.position(id), [0.0; 3]);
}

#[test]
fn impulses_and_forces_move_bodies() {
    let mut game = Game::new();
    let (hit, pushed) = (game.ball([0.0; 3]), game.ball([0.0, 0.0, 50.0]));
    game.physics.apply_impulse(hit, [1.0, 0.0, 0.0]).unwrap();
    let speed = game.physics.velocity(hit).unwrap()[0];
    // Density 1: the mass is the volume.
    let mass = 4.0 / 3.0 * std::f64::consts::PI * 0.125;
    assert!((speed - 1.0 / mass).abs() < 1e-9);

    game.physics.apply_force(pushed, [mass, 0.0, 0.0]).unwrap();
    game.run(1);
    assert!((game.physics.velocity(pushed).unwrap()[0] - DT).abs() < 1e-9);

    assert!(
        game.physics
            .apply_impulse(EntityId::new(), [0.0; 3])
            .is_err()
    );
    assert!(game.physics.apply_force(hit, [f64::NAN; 3]).is_err());
}

#[test]
fn moving_an_entity_moves_its_body() {
    let mut game = Game::new();
    game.floor();
    let ball = game.ball([0.0, 0.5, 0.0]);
    game.run(120); // long enough to fall asleep
    game.world
        .move_entity(ball, DVec3::new(5.0, 8.0, 0.0))
        .unwrap();
    game.run(1);
    let [x, y, _] = game.position(ball);
    assert!((x - 5.0).abs() < 1e-9 && (y - 8.0).abs() < 0.01);
    game.run(300);
    assert!((game.position(ball)[1] - 0.5).abs() < 0.05);
}

#[test]
fn kinematic_body_carries_its_velocity() {
    let mut game = Game::new();
    let shape = ColliderShape::Box {
        half_extents: [1.0; 3],
    };
    let platform = game.add(BodyType::Kinematic, shape, [0.0; 3]);
    game.physics
        .set_velocity(platform, [2.0, 0.0, 0.0])
        .unwrap();
    game.run(60);
    let [x, y, _] = game.position(platform);
    assert!((x - 2.0).abs() < 1e-6 && y == 0.0, "{x} {y}");
}

#[test]
fn removing_the_floor_ends_contact_and_wakes_the_ball() {
    let mut game = Game::new();
    let floor = game.floor();
    let ball = game.ball([0.0, 0.5, 0.0]);
    game.run(200);
    assert!(game.physics.are_touching(ball, floor));

    game.world.despawn(floor);
    let events = game.run(60);
    assert!(matches!(events[..], [PhysicsEvent::CollisionEnded { .. }]));
    assert!(!game.physics.has_body(floor));
    assert_eq!(game.physics.body_count(), 1);
    assert!(game.position(ball)[1] < -3.0);
}

#[test]
fn bouncing_starts_and_ends_contact_in_turn() {
    let mut game = Game::new();
    game.floor();
    let entity = Entity::new("rubber", EntityKind::Prop);
    let mut desc = RigidBodyDesc::for_entity(
        &entity,
        BodyType::Dynamic,
        ColliderShape::Sphere { radius: 0.5 },
    );
    desc.position = [0.0, 5.0, 0.0];
    desc.material.restitution = 0.9;
    game.physics.add_body(&desc).unwrap();
    let id = game.world.spawn(entity);
    game.physics.sync_to_world(&mut game.world).unwrap();
    let events = game.run(400);
    assert_eq!(game.world.get(id).unwrap().position[0], 0.0);
    assert!(events.len() >= 4, "{events:?}");
    for (i, event) in events.iter().enumerate() {
        let started = matches!(event, PhysicsEvent::CollisionStarted { .. });
        assert_eq!(started, i % 2 == 0, "{i}");
    }
}

#[test]
fn all_shapes_land_on_the_floor() {
    let cube: Vec<[f64; 3]> = (0..8)
        .map(|i| std::array::from_fn(|axis| if i >> axis & 1 == 0 { -0.5 } else { 0.5 }))
        .collect();
    let shapes = [
        (ColliderShape::Sphere { radius: 0.5 }, 0.5),
        (
            ColliderShape::Box {
                half_extents: [0.5; 3],
            },
            0.5,
        ),
        (
            ColliderShape::Capsule {
                radius: 0.5,
                half_height: 0.5,
            },
            1.0,
        ),
        (ColliderShape::ConvexHull { points: cube }, 0.5),
    ];
    for (shape, height) in shapes {
        let mut game = Game::new();
        game.floor();
        let mut entity = Entity::new("body", EntityKind::Prop);
        entity.position = [0.0, height + 0.5, 0.0];
        let mut desc = RigidBodyDesc::for_entity(&entity, BodyType::Dynamic, shape.clone());
        desc.rotation_locked = true;
        game.physics.add_body(&desc).unwrap();
        let id = game.world.spawn(entity);
        let events = game.run(240);
        let y = game.position(id)[1];
        assert!((y - height).abs() < 0.08, "{shape:?} rests at {y}");
        let PhysicsEvent::CollisionStarted { normal, .. } = events[0] else {
            panic!("{events:?}");
        };
        assert!(normal[1].abs() > 0.99, "{shape:?} has normal {normal:?}");
    }
}

#[test]
fn turned_box_collides_as_it_is_turned() {
    // Standing on an edge, a cube is higher: by the square root of 2.
    let quarter = [
        [FRAC_PI_4, 0.0, 0.0], // about X, built into the shape
        [0.0, 0.0, FRAC_PI_4], // about Z, by impetus
    ];
    for rotation in quarter {
        let mut game = Game::new();
        game.floor();
        let mut entity = Entity::new("cube", EntityKind::Prop);
        entity.position = [0.0, 1.0, 0.0];
        entity.rotation = rotation;
        let shape = ColliderShape::Box {
            half_extents: [0.5; 3],
        };
        let mut desc = RigidBodyDesc::for_entity(&entity, BodyType::Dynamic, shape);
        desc.rotation_locked = true;
        game.physics.add_body(&desc).unwrap();
        let id = game.world.spawn(entity);
        game.run(240);
        let entity = game.world.get(id).unwrap();
        let y = entity.position[1];
        assert!((y - 0.5_f64.sqrt()).abs() < 0.08, "{rotation:?}: {y}");
        assert_eq!(entity.rotation, rotation);
    }
}

#[test]
fn turning_an_entity_turns_its_body() {
    let mut game = Game::new();
    // A long plank along X, and a ball above where it would be if it were along Z.
    let shape = ColliderShape::Box {
        half_extents: [5.0, 0.5, 0.5],
    };
    let plank = game.add(BodyType::Static, shape, [0.0; 3]);
    game.run(1);
    game.world.get_mut(plank).unwrap().rotation = [0.0, FRAC_PI_2, 0.0];
    let ball = game.ball([0.0, 2.0, 4.0]);
    game.run(30);
    assert!(game.physics.are_touching(plank, ball) || game.position(ball)[1] > 0.5);
    game.run(60);
    assert!(game.position(ball)[1] > 0.5, "the ball fell past the plank");
}

#[test]
fn euler_angles_survive_the_conversion() {
    for pitch in [-1.5, -0.3, 0.0, 0.7, 1.5] {
        for yaw in [-3.0, -1.0, 0.0, 2.0] {
            for roll in [-3.0, -0.5, 0.0, 1.0] {
                let quat = |r: [f64; 3]| {
                    let (base, turn) = split_rotation(r);
                    DQuat::from_rotation_z(turn) * base
                };
                let original = quat([pitch, yaw, roll]);
                let back = quat(euler(original));
                assert!(original.dot(back).abs() > 1.0 - 1e-9);
            }
        }
    }
    let up = euler(DQuat::from_rotation_x(-FRAC_PI_2));
    assert!((up[0] + FRAC_PI_2).abs() < 1e-6);
}

#[test]
fn rays_find_entities() {
    let mut game = Game::new();
    let near = game.ball([5.0, 0.0, 0.0]);
    game.ball([9.0, 0.0, 0.0]);
    let hit = game
        .physics
        .raycast([0.0; 3], [1.0, 0.0, 0.0], 100.0)
        .unwrap();
    assert_eq!(hit.entity_id, near);
    assert!((hit.distance - 4.5).abs() < 1e-9);
    assert!((hit.normal[0] + 1.0).abs() < 1e-9);
    assert!(
        game.physics
            .raycast([0.0; 3], [0.0, 1.0, 0.0], 100.0)
            .is_none()
    );
}

#[test]
fn unusable_bodies_are_refused() {
    let mut game = Game::new();
    let id = EntityId::new();
    let refused = [
        ColliderShape::Sphere { radius: 0.0 },
        ColliderShape::Sphere { radius: f64::NAN },
        ColliderShape::Box {
            half_extents: [1.0, -1.0, 1.0],
        },
        ColliderShape::Capsule {
            radius: 1.0,
            half_height: -1.0,
        },
        ColliderShape::ConvexHull {
            points: vec![[0.0; 3]; 3],
        },
        ColliderShape::TriMesh {
            mesh: "level.glb".into(),
        },
    ];
    for shape in refused {
        let desc = RigidBodyDesc::new(id, BodyType::Static, shape);
        assert!(game.physics.add_body(&desc).is_err(), "{desc:?}");
    }
    let ball = RigidBodyDesc::new(id, BodyType::Dynamic, ColliderShape::Sphere { radius: 1.0 });
    let mut spinning = ball.clone();
    spinning.angular_velocity = [1.0, 0.0, 0.0];
    assert!(game.physics.add_body(&spinning).is_err());
    let mut nowhere = ball.clone();
    nowhere.position = [f64::INFINITY; 3];
    assert!(game.physics.add_body(&nowhere).is_err());
    let mut weightless = ball;
    weightless.material.density = 0.0;
    assert!(game.physics.add_body(&weightless).is_err());
    assert_eq!(game.physics.body_count(), 0);

    for timestep in [0.0, -1.0, f64::NAN] {
        assert!(ImpetusBridge::new(&PhysicsConfig::default(), timestep).is_err());
    }
    for dt in [-1.0, f64::NAN, 1e9] {
        assert!(game.physics.step(dt).is_err());
    }
}

#[test]
fn time_is_split_into_steps() {
    // Frames of any length add up to the same number of steps.
    let fall = |frames: &[f64]| {
        let mut game = Game::new();
        let ball = game.ball([0.0, 100.0, 0.0]);
        for dt in frames {
            game.physics.step(*dt).unwrap();
        }
        game.physics.sync_to_world(&mut game.world).unwrap();
        game.position(ball)[1]
    };
    let expected = fall(&[DT; 60]);
    assert_eq!(fall(&[1.0]), expected);
    assert_eq!(fall(&[DT / 2.0; 120]), expected);
    assert_eq!(fall(&[0.1; 10]), expected);
}

#[test]
fn physics_is_deterministic() {
    let run = || {
        let mut game = Game::new();
        game.floor();
        let ids: Vec<_> = (0..30)
            .map(|i| game.ball([(i % 3) as f64 * 0.3, 1.0 + i as f64, (i % 2) as f64 * 0.2]))
            .collect();
        let events = game.run(300).len();
        let positions: Vec<_> = ids.iter().map(|id| game.position(*id)).collect();
        (positions, events)
    };
    let (positions, events) = run();
    assert!(events > 30);
    assert_eq!(run(), (positions, events));
}

#[test]
fn simulation_steps_physics_and_reports_it() {
    let mut sim = Simulation::new(SimulationConfig::new()).unwrap();
    let mut physics = ImpetusBridge::new(&PhysicsConfig::default(), sim.config().dt()).unwrap();
    for (name, body_type, y) in [
        ("floor", BodyType::Static, 0.0),
        ("ball", BodyType::Dynamic, 2.0),
    ] {
        let mut entity = Entity::new(name, EntityKind::Prop);
        entity.position[1] = y;
        let shape = ColliderShape::Sphere { radius: 0.9 };
        physics
            .add_body(&RigidBodyDesc::for_entity(&entity, body_type, shape))
            .unwrap();
        sim.world_mut().spawn(entity);
    }
    sim.start().unwrap();
    let mut collisions = 0;
    for _ in 0..60 {
        sim.step_physics(&mut physics).unwrap();
        let result = sim.step().unwrap();
        collisions += result
            .events
            .iter()
            .filter(|e| matches!(e, TickEvent::Physics { .. }))
            .count();
    }
    assert!(collisions > 0);
}
