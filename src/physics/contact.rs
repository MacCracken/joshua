//! Where two colliders touch. Impetus reports which ones do, but not where.

use hisab::{ConvexSupport3D, DQuat, DVec3, Vec3};

/// A collider at its place in the world.
pub(super) struct Pose<'a> {
    pub shape: &'a impetus::ColliderShape,
    pub position: DVec3,
    pub rotation: DQuat,
}

/// A point where two colliders touch, and the direction from the first to the second.
#[derive(Debug, Clone, Copy)]
pub(super) struct Contact {
    pub point: DVec3,
    pub normal: DVec3,
}

/// Find the contact between two colliders.
///
/// They may overlap, or have bounced apart a little already.
pub(super) fn find(a: &Pose<'_>, b: &Pose<'_>) -> Contact {
    let point = common_point(a, b);
    let between = b.position - a.position;

    // hisab works with f32. Around the contact point, the numbers are small.
    let mut margin = 0.0;
    let mut normal = None;
    while normal.is_none() && margin < 100.0 {
        let grown = |pose| Grown {
            pose,
            origin: point,
            margin,
        };
        normal = hisab::geo::gjk_epa_3d(&grown(a), &grown(b))
            .map(|p| p.normal.as_dvec3())
            .and_then(DVec3::try_normalize);
        margin = if margin == 0.0 { 1e-4 } else { margin * 4.0 };
    }
    let normal = normal
        .or_else(|| between.try_normalize())
        .unwrap_or(DVec3::Y);
    Contact {
        point,
        normal: if normal.dot(between) < 0.0 {
            -normal
        } else {
            normal
        },
    }
}

/// A point in both colliders, or halfway between them if they do not overlap.
fn common_point(a: &Pose<'_>, b: &Pose<'_>) -> DVec3 {
    // Going back and forth between the closest points leads to the closest pair.
    let mut on_b = b.position;
    let mut on_a = a.closest_point(on_b);
    for _ in 0..32 {
        let next = b.closest_point(on_a);
        let done = next.distance_squared(on_b) < 1e-18;
        on_b = next;
        on_a = a.closest_point(on_b);
        if done {
            break;
        }
    }
    (on_a + on_b) / 2.0
}

impl Pose<'_> {
    /// The point of the collider that is closest to a point. That itself, if it is inside.
    fn closest_point(&self, point: DVec3) -> DVec3 {
        use impetus::ColliderShape as Shape;
        let local = self.rotation.inverse() * (point - self.position);
        let within =
            |center: DVec3, radius: f64| center + (local - center).clamp_length_max(radius);
        let closest = match self.shape {
            Shape::Ball { radius } => within(DVec3::ZERO, *radius),
            Shape::Box { half_extents } => {
                let h = DVec3::from_array(*half_extents);
                local.clamp(-h, h)
            }
            Shape::Capsule {
                half_height,
                radius,
            } => within(
                DVec3::Y * local.y.clamp(-half_height, *half_height),
                *radius,
            ),
            Shape::ConvexHull { points } => closest_in_hull(points, local),
            // The bridge does not create any others.
            _ => DVec3::ZERO,
        };
        self.position + self.rotation * closest
    }

    /// The point of the collider that is farthest in a direction, relative to its position.
    fn farthest(&self, direction: DVec3) -> DVec3 {
        use impetus::ColliderShape as Shape;
        let local = self.rotation.inverse() * direction;
        let unit = local.normalize_or_zero();
        let farthest = match self.shape {
            Shape::Ball { radius } => unit * *radius,
            Shape::Box { half_extents } => DVec3::from_array(*half_extents) * local.signum(),
            Shape::Capsule {
                half_height,
                radius,
            } => DVec3::Y * half_height * local.y.signum() + unit * *radius,
            Shape::ConvexHull { points } => farthest_of(points, local),
            _ => DVec3::ZERO,
        };
        self.rotation * farthest
    }
}

fn farthest_of(points: &[[f64; 3]], direction: DVec3) -> DVec3 {
    points
        .iter()
        .map(|p| DVec3::from_array(*p))
        .max_by(|a, b| a.dot(direction).total_cmp(&b.dot(direction)))
        .unwrap_or_default()
}

/// The closest point in the convex hull of some points, by the method of Frank and Wolfe.
fn closest_in_hull(points: &[[f64; 3]], target: DVec3) -> DVec3 {
    let mut current = farthest_of(points, target);
    for _ in 0..64 {
        let corner = farthest_of(points, target - current);
        let step = corner - current;
        let gain = (target - current).dot(step);
        if gain <= 1e-12 {
            break;
        }
        current += step * (gain / step.length_squared()).min(1.0);
    }
    current
}

/// A collider with a margin around it, relative to an origin.
struct Grown<'a> {
    pose: &'a Pose<'a>,
    origin: DVec3,
    margin: f64,
}

impl ConvexSupport3D for Grown<'_> {
    fn support(&self, direction: Vec3) -> Vec3 {
        let direction = direction.as_dvec3();
        let point = self.pose.farthest(direction) + direction.normalize_or_zero() * self.margin;
        (self.pose.position - self.origin + point).as_vec3()
    }
}
