//! Navigation and pathfinding — NPC movement planning via raasta.
//!
//! Provides grid-based pathfinding for NPCs, path following, and waypoint
//! management. Requires the `navigation` feature (raasta crate).

#[cfg(feature = "navigation")]
mod inner {
    use serde::{Deserialize, Serialize};
    use tracing::{debug, trace, warn};

    use crate::error::{JoshuaError, Result};
    use crate::npc::{Npc, NpcAction};
    use crate::world::{EntityId, World};

    // -----------------------------------------------------------------------
    // PathTarget
    // -----------------------------------------------------------------------

    /// A navigation target for an NPC.
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[non_exhaustive]
    pub enum PathTarget {
        /// Move to a specific world position.
        Position {
            /// Target X.
            x: f64,
            /// Target Y.
            y: f64,
            /// Target Z.
            z: f64,
        },
        /// Move to an entity's position.
        Entity {
            /// Target entity.
            entity_id: EntityId,
        },
    }

    // -----------------------------------------------------------------------
    // NavPath
    // -----------------------------------------------------------------------

    /// A computed navigation path — a sequence of waypoints.
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[non_exhaustive]
    pub struct NavPath {
        /// Ordered waypoints from start to goal.
        pub waypoints: Vec<[f64; 3]>,
        /// Total path length in world units.
        pub total_distance: f64,
        /// Index of the next waypoint to reach.
        pub current_waypoint: usize,
    }

    impl NavPath {
        /// Create a path from its waypoints. The distance is measured in the XZ plane.
        #[must_use]
        pub fn new(waypoints: Vec<[f64; 3]>) -> Self {
            let total_distance = waypoints
                .windows(2)
                .map(|w| (w[1][0] - w[0][0]).hypot(w[1][2] - w[0][2]))
                .sum();
            Self {
                waypoints,
                total_distance,
                current_waypoint: 0,
            }
        }

        /// Whether the NPC has reached the end of the path.
        #[must_use]
        pub fn is_complete(&self) -> bool {
            self.current_waypoint >= self.waypoints.len()
        }

        /// The next waypoint to move toward (if any).
        #[must_use]
        pub fn next_waypoint(&self) -> Option<&[f64; 3]> {
            self.waypoints.get(self.current_waypoint)
        }

        /// Advance to the next waypoint. Returns `true` if there was one.
        pub fn advance(&mut self) -> bool {
            if self.current_waypoint < self.waypoints.len() {
                self.current_waypoint += 1;
                true
            } else {
                false
            }
        }

        /// Number of remaining waypoints.
        #[must_use]
        pub fn remaining(&self) -> usize {
            self.waypoints.len().saturating_sub(self.current_waypoint)
        }
    }

    // -----------------------------------------------------------------------
    // Navigator
    // -----------------------------------------------------------------------

    /// Grid-based navigator backed by raasta's `NavGrid`.
    ///
    /// Converts world positions to grid coordinates, runs A* pathfinding,
    /// and produces waypoint lists for NPCs.
    #[derive(Debug, Clone, Serialize, Deserialize)]
    #[serde(try_from = "NavigatorData")]
    pub struct Navigator {
        grid: raasta::NavGrid,
        cell_size: f64,
        origin: [f64; 3],
    }

    /// A navigator before it was checked.
    #[derive(Deserialize)]
    #[serde(rename = "Navigator")]
    struct NavigatorData {
        grid: raasta::NavGrid,
        cell_size: f64,
        origin: [f64; 3],
    }

    impl TryFrom<NavigatorData> for Navigator {
        type Error = JoshuaError;

        fn try_from(data: NavigatorData) -> Result<Self> {
            Self::check(data.cell_size, data.origin)?;
            Ok(Self {
                grid: data.grid,
                cell_size: data.cell_size,
                origin: data.origin,
            })
        }
    }

    impl Navigator {
        /// Create a navigator with a grid of the given dimensions.
        ///
        /// - `width`, `height`: grid size in cells
        /// - `cell_size`: world units per cell
        /// - `origin`: world position of the lower corner of grid cell (0, 0)
        ///
        /// If the arguments are not usable, logs a warning and returns a navigator with a
        /// single cell of size 1. Use [`try_new`](Self::try_new) to get an error instead.
        #[must_use]
        pub fn new(width: usize, height: usize, cell_size: f64, origin: [f64; 3]) -> Self {
            Self::try_new(width, height, cell_size, origin).unwrap_or_else(|e| {
                warn!("using a grid of one cell: {e}");
                Self {
                    grid: raasta::NavGrid::new(1, 1, 1.0),
                    cell_size: 1.0,
                    origin: [0.0; 3],
                }
            })
        }

        /// Create a navigator, see [`new`](Self::new).
        ///
        /// Returns an error if the cell size is not a positive number, the origin is not
        /// finite, or the grid has too many cells to count.
        pub fn try_new(
            width: usize,
            height: usize,
            cell_size: f64,
            origin: [f64; 3],
        ) -> Result<Self> {
            Self::check(cell_size, origin)?;
            let grid = raasta::NavGrid::try_new(width, height, cell_size as f32)
                .map_err(|e| JoshuaError::InvalidParameter(format!("navigation grid: {e}")))?;
            Ok(Self {
                grid,
                cell_size,
                origin,
            })
        }

        fn check(cell_size: f64, origin: [f64; 3]) -> Result<()> {
            let usable =
                cell_size > 0.0 && cell_size.is_finite() && origin.iter().all(|v| v.is_finite());
            if usable {
                Ok(())
            } else {
                Err(JoshuaError::InvalidParameter(format!(
                    "navigation grid with cell size {cell_size} at {origin:?}"
                )))
            }
        }

        /// Access the underlying raasta grid.
        #[must_use]
        pub fn grid(&self) -> &raasta::NavGrid {
            &self.grid
        }

        /// Mutable access to the grid (for setting walkability).
        pub fn grid_mut(&mut self) -> &mut raasta::NavGrid {
            &mut self.grid
        }

        /// The cell size in world units.
        #[must_use]
        pub fn cell_size(&self) -> f64 {
            self.cell_size
        }

        /// Convert a world position to grid coordinates. They are outside of the grid if the
        /// position is.
        #[must_use]
        pub fn world_to_grid(&self, pos: [f64; 3]) -> raasta::GridPos {
            // Casting alone would round towards zero, and so move positions just outside of
            // the lower edges into the grid.
            let gx = ((pos[0] - self.origin[0]) / self.cell_size).floor() as i32;
            let gy = ((pos[2] - self.origin[2]) / self.cell_size).floor() as i32; // XZ plane
            raasta::GridPos::new(gx, gy)
        }

        /// Convert grid coordinates to world position (cell center).
        #[must_use]
        pub fn grid_to_world(&self, gpos: raasta::GridPos) -> [f64; 3] {
            let x = self.origin[0] + (f64::from(gpos.x) + 0.5) * self.cell_size;
            let z = self.origin[2] + (f64::from(gpos.y) + 0.5) * self.cell_size;
            [x, self.origin[1], z]
        }

        /// Block a grid cell (make it unwalkable).
        pub fn block(&mut self, gpos: raasta::GridPos) {
            self.grid.set_walkable(gpos.x, gpos.y, false);
        }

        /// Unblock a grid cell.
        pub fn unblock(&mut self, gpos: raasta::GridPos) {
            self.grid.set_walkable(gpos.x, gpos.y, true);
        }

        /// Find a path between two world positions.
        ///
        /// The path leads through the centers of the cells, from that of `from` on, and ends
        /// exactly at `to`. The other waypoints are at the height of the grid's origin.
        pub fn find_path(&self, from: [f64; 3], to: [f64; 3]) -> Result<NavPath> {
            if !from.iter().chain(&to).all(|v| v.is_finite()) {
                return Err(JoshuaError::InvalidParameter(format!(
                    "cannot find a path from {from:?} to {to:?}"
                )));
            }
            let start = self.world_to_grid(from);
            let goal = self.world_to_grid(to);

            let path_cells = self.grid.find_path(start, goal).ok_or_else(|| {
                JoshuaError::SimulationError(format!(
                    "no path from ({}, {}) to ({}, {})",
                    start.x, start.y, goal.x, goal.y
                ))
            })?;

            let mut waypoints: Vec<[f64; 3]> = path_cells
                .iter()
                .map(|gp| self.grid_to_world(*gp))
                .collect();
            if let Some(last) = waypoints.last_mut() {
                *last = to;
            }
            let path = NavPath::new(waypoints);

            debug!(
                from_grid = ?(start.x, start.y),
                to_grid = ?(goal.x, goal.y),
                waypoints = path.waypoints.len(),
                distance = path.total_distance,
                "path found"
            );
            Ok(path)
        }

        /// Find the way for [`Simulation::tick_npcs_on`](crate::Simulation::tick_npcs_on):
        /// the points to pass after `from`, at its height, and then `to`. `None` if there is
        /// none.
        #[must_use]
        pub fn route(&self, from: [f64; 3], to: [f64; 3]) -> Option<Vec<[f64; 3]>> {
            let mut points = self.find_path(from, to).ok()?.waypoints;
            // The center of the cell where the walk starts. It would be a step back.
            if points.len() > 1 {
                points.remove(0);
            }
            let last = points.len() - 1;
            for point in &mut points[..last] {
                point[1] = from[1];
            }
            Some(points)
        }

        /// Find a path for an NPC to a target.
        pub fn find_path_for_npc(
            &self,
            npc: &Npc,
            target: &PathTarget,
            world: &World,
        ) -> Result<NavPath> {
            let npc_entity = world.get(npc.entity_id).ok_or_else(|| {
                JoshuaError::NpcError(format!("NPC entity {} not found", npc.entity_id))
            })?;

            let goal_pos = match target {
                PathTarget::Position { x, y, z } => [*x, *y, *z],
                PathTarget::Entity { entity_id } => {
                    let target_entity = world.get(*entity_id).ok_or_else(|| {
                        JoshuaError::NpcError(format!("target entity {entity_id} not found"))
                    })?;
                    target_entity.position
                }
            };

            self.find_path(npc_entity.position, goal_pos)
        }

        /// Generate a `NpcAction::Move` toward the next waypoint in a path.
        ///
        /// Returns `None` if the path is complete.
        #[must_use]
        pub fn next_move(path: &NavPath) -> Option<NpcAction> {
            path.next_waypoint().map(|wp| NpcAction::Move {
                x: wp[0],
                y: wp[1],
                z: wp[2],
            })
        }

        /// Step an NPC along a path: if close enough to the current waypoint,
        /// advance to the next one. Returns the move action (or `None` if done).
        pub fn step_path(
            &self,
            npc_pos: [f64; 3],
            path: &mut NavPath,
            arrival_distance: f64,
        ) -> Option<NpcAction> {
            let wp = path.next_waypoint()?;
            let dx = wp[0] - npc_pos[0];
            let dz = wp[2] - npc_pos[2];
            let dist = (dx * dx + dz * dz).sqrt();

            if dist <= arrival_distance {
                trace!(waypoint = path.current_waypoint, "waypoint reached");
                path.advance();
                return path.next_waypoint().map(|next| NpcAction::Move {
                    x: next[0],
                    y: next[1],
                    z: next[2],
                });
            }

            Some(NpcAction::Move {
                x: wp[0],
                y: wp[1],
                z: wp[2],
            })
        }
    }
}

#[cfg(feature = "navigation")]
pub use inner::*;

// Re-export raasta types that consumers commonly need.
#[cfg(feature = "navigation")]
pub use raasta::{GridPos, NavGrid};

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(all(test, feature = "navigation"))]
mod tests {
    use super::*;
    use crate::npc::{Npc, NpcAction, NpcConfig, ReasoningStrategy};
    use crate::world::{Entity, EntityKind, World};

    #[test]
    fn nav_path_lifecycle() {
        let mut path = NavPath {
            waypoints: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]],
            total_distance: 2.0,
            current_waypoint: 0,
        };

        assert!(!path.is_complete());
        assert_eq!(path.remaining(), 3);
        assert_eq!(path.next_waypoint().unwrap(), &[0.0, 0.0, 0.0]);

        path.advance();
        assert_eq!(path.remaining(), 2);

        path.advance();
        path.advance();
        assert!(path.is_complete());
        assert!(path.next_waypoint().is_none());
    }

    #[test]
    fn nav_path_serde_roundtrip() {
        let path = NavPath {
            waypoints: vec![[1.0, 0.0, 2.0]],
            total_distance: 1.0,
            current_waypoint: 0,
        };
        let json = serde_json::to_string(&path).unwrap();
        let back: NavPath = serde_json::from_str(&json).unwrap();
        assert_eq!(back.waypoints.len(), 1);
    }

    #[test]
    fn path_target_serde_roundtrip() {
        let targets = vec![
            PathTarget::Position {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            PathTarget::Entity {
                entity_id: crate::world::EntityId::new(),
            },
        ];
        for t in targets {
            let json = serde_json::to_string(&t).unwrap();
            let _back: PathTarget = serde_json::from_str(&json).unwrap();
        }
    }

    #[test]
    fn navigator_world_grid_conversion() {
        let nav = Navigator::new(100, 100, 1.0, [0.0, 0.0, 0.0]);

        let gpos = nav.world_to_grid([5.5, 0.0, 10.3]);
        assert_eq!(gpos.x, 5);
        assert_eq!(gpos.y, 10);

        let wpos = nav.grid_to_world(GridPos::new(5, 10));
        assert!((wpos[0] - 5.5).abs() < 0.01);
        assert!((wpos[2] - 10.5).abs() < 0.01);
    }

    #[test]
    fn navigator_find_path() {
        let nav = Navigator::new(20, 20, 1.0, [0.0, 0.0, 0.0]);
        let path = nav.find_path([0.5, 0.0, 0.5], [5.5, 0.0, 5.5]).unwrap();
        assert!(!path.waypoints.is_empty());
        assert!(path.total_distance > 0.0);
    }

    #[test]
    fn navigator_blocked_path_errors() {
        let mut nav = Navigator::new(5, 5, 1.0, [0.0, 0.0, 0.0]);
        // Block a wall across the grid.
        for x in 0..5 {
            nav.block(GridPos::new(x, 2));
        }
        let result = nav.find_path([0.5, 0.0, 0.5], [0.5, 0.0, 4.5]);
        assert!(result.is_err());
    }

    #[test]
    fn navigator_find_path_for_npc() {
        let mut world = World::new();
        let mut e = Entity::new("npc", EntityKind::Npc);
        e.position = [1.0, 0.0, 1.0];
        let eid = e.id;
        world.spawn(e);

        let mut target = Entity::new("goal", EntityKind::Prop);
        target.position = [8.0, 0.0, 8.0];
        let tid = target.id;
        world.spawn(target);

        let cfg = NpcConfig::new("pathfinder").with_perception_radius(50.0);
        let npc = Npc::new(cfg, eid, ReasoningStrategy::Random);
        let nav = Navigator::new(20, 20, 1.0, [0.0, 0.0, 0.0]);

        let path = nav
            .find_path_for_npc(&npc, &PathTarget::Entity { entity_id: tid }, &world)
            .unwrap();
        assert!(!path.waypoints.is_empty());
    }

    #[test]
    fn navigator_step_path() {
        let nav = Navigator::new(20, 20, 1.0, [0.0, 0.0, 0.0]);
        let mut path = nav.find_path([0.5, 0.0, 0.5], [3.5, 0.0, 0.5]).unwrap();

        let action = nav.step_path([0.5, 0.0, 0.5], &mut path, 0.6);
        assert!(action.is_some());
        assert!(matches!(action.unwrap(), NpcAction::Move { .. }));
    }

    #[test]
    fn navigator_next_move() {
        let path = NavPath {
            waypoints: vec![[5.0, 0.0, 5.0]],
            total_distance: 1.0,
            current_waypoint: 0,
        };
        let action = Navigator::next_move(&path).unwrap();
        assert!(matches!(action, NpcAction::Move { x, .. } if (x - 5.0).abs() < f64::EPSILON));

        let done = NavPath {
            waypoints: vec![],
            total_distance: 0.0,
            current_waypoint: 0,
        };
        assert!(Navigator::next_move(&done).is_none());
    }

    #[test]
    fn navigator_rejects_unusable_arguments() {
        for cell_size in [0.0, -1.0, f64::NAN, f64::INFINITY, 1e-300, 1e300] {
            assert!(Navigator::try_new(5, 5, cell_size, [0.0; 3]).is_err());
            // Falls back to something that works.
            let nav = Navigator::new(5, 5, cell_size, [0.0; 3]);
            assert!(nav.find_path([0.5; 3], [0.5; 3]).is_ok());
        }
        assert!(Navigator::try_new(5, 5, 1.0, [f64::NAN; 3]).is_err());
        assert!(Navigator::try_new(usize::MAX, 2, 1.0, [0.0; 3]).is_err());
    }

    #[test]
    fn navigator_serde_roundtrip() {
        let mut nav = Navigator::new(5, 5, 2.0, [1.0, 0.0, 1.0]);
        for y in 0..5 {
            nav.block(GridPos::new(2, y));
        }
        let mut json = serde_json::to_value(&nav).unwrap();
        let back: Navigator = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(back.world_to_grid([4.0; 3]), nav.world_to_grid([4.0; 3]));
        assert!(back.find_path([1.5; 3], [10.0; 3]).is_err());

        json["cell_size"] = 0.0.into();
        assert!(serde_json::from_value::<Navigator>(json).is_err());
    }
}
