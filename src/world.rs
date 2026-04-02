//! Game world management — entity spawning, spatial queries, world state snapshots.

use std::collections::HashMap;
use std::fmt;

use tracing::{debug, trace};

use hisab::DVec3;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::{JoshuaError, Result};

// ---------------------------------------------------------------------------
// EntityId
// ---------------------------------------------------------------------------

/// Unique identifier for an entity in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntityId(pub Uuid);

impl EntityId {
    /// Generate a new random entity ID.
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for EntityId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ---------------------------------------------------------------------------
// EntityKind
// ---------------------------------------------------------------------------

/// The kind of entity in the world.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum EntityKind {
    /// An NPC controlled by AI.
    Npc,
    /// A static prop (scenery, furniture, etc.).
    Prop,
    /// A trigger volume (invisible zone that fires events).
    Trigger,
    /// A player-controlled entity.
    Player,
    /// A projectile or transient effect.
    Projectile,
    /// Custom kind with a string tag.
    Custom(String),
}

// ---------------------------------------------------------------------------
// Entity
// ---------------------------------------------------------------------------

/// An entity in the game world.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Entity {
    /// Unique identifier.
    pub id: EntityId,
    /// Human-readable name.
    pub name: String,
    /// What kind of entity this is.
    pub kind: EntityKind,
    /// Position in world space.
    pub position: [f64; 3],
    /// Rotation as euler angles (radians) — pitch, yaw, roll.
    pub rotation: [f64; 3],
    /// Whether the entity is active (ticked / visible).
    pub active: bool,
    /// Arbitrary string tags for filtering and queries.
    pub tags: Vec<String>,
    /// Arbitrary key-value properties.
    pub properties: HashMap<String, serde_json::Value>,
}

impl Entity {
    /// Create a new entity with the given name and kind at the origin.
    #[must_use]
    pub fn new(name: impl Into<String>, kind: EntityKind) -> Self {
        Self {
            id: EntityId::new(),
            name: name.into(),
            kind,
            position: [0.0; 3],
            rotation: [0.0; 3],
            active: true,
            tags: Vec::new(),
            properties: HashMap::new(),
        }
    }

    /// Return the position as a `DVec3`.
    #[must_use]
    pub fn position_vec(&self) -> DVec3 {
        DVec3::new(self.position[0], self.position[1], self.position[2])
    }

    /// Set the position from a `DVec3`.
    pub fn set_position(&mut self, v: DVec3) {
        self.position = [v.x, v.y, v.z];
    }

    /// Distance to another entity.
    #[must_use]
    pub fn distance_to(&self, other: &Entity) -> f64 {
        self.position_vec().distance(other.position_vec())
    }

    /// Check if the entity has a specific tag.
    #[must_use]
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
}

// ---------------------------------------------------------------------------
// WorldSnapshot
// ---------------------------------------------------------------------------

/// A serializable snapshot of the entire world state at a point in time.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WorldSnapshot {
    /// Tick number when the snapshot was taken.
    pub tick: u64,
    /// All entities at the time of the snapshot.
    pub entities: Vec<Entity>,
}

// ---------------------------------------------------------------------------
// World
// ---------------------------------------------------------------------------

/// The game world — owns all entities and supports spatial queries.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct World {
    entities: HashMap<EntityId, Entity>,
    /// Spatial index for accelerated radius queries. Rebuilt on demand via `rebuild_spatial_index`.
    #[serde(skip)]
    spatial_index: Option<SpatialIndex>,
}

/// Internal spatial acceleration structure.
#[derive(Debug, Clone)]
struct SpatialIndex {
    tree: hisab::KdTree,
    index_to_id: Vec<EntityId>,
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

impl World {
    /// Create an empty world.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entities: HashMap::new(),
            spatial_index: None,
        }
    }

    /// Spawn an entity into the world. Returns the entity's ID.
    pub fn spawn(&mut self, entity: Entity) -> EntityId {
        let id = entity.id;
        trace!(entity_id = %id, name = %entity.name, kind = ?entity.kind, "entity spawned");
        self.entities.insert(id, entity);
        self.spatial_index = None;
        id
    }

    /// Despawn (remove) an entity by ID. Returns the entity if it existed.
    pub fn despawn(&mut self, id: EntityId) -> Option<Entity> {
        let removed = self.entities.remove(&id);
        if removed.is_some() {
            debug!(entity_id = %id, "entity despawned");
            self.spatial_index = None;
        }
        removed
    }

    /// Get an immutable reference to an entity.
    #[must_use]
    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id)
    }

    /// Get a mutable reference to an entity.
    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.get_mut(&id)
    }

    /// Number of entities in the world.
    #[must_use]
    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    /// Iterate over all entities.
    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values()
    }

    /// Iterate over all entities mutably.
    pub fn entities_mut(&mut self) -> impl Iterator<Item = &mut Entity> {
        self.entities.values_mut()
    }

    /// Rebuild the spatial index (KdTree) for accelerated radius queries.
    ///
    /// Call this after bulk entity spawning or position changes, then use
    /// `query_radius_indexed` for O(log n) lookups instead of O(n).
    pub fn rebuild_spatial_index(&mut self) {
        let mut items: Vec<(hisab::Vec3, usize)> = Vec::with_capacity(self.entities.len());
        let mut index_to_id: Vec<EntityId> = Vec::with_capacity(self.entities.len());

        for entity in self.entities.values() {
            if entity.active {
                let idx = index_to_id.len();
                let pos = hisab::Vec3::new(
                    entity.position[0] as f32,
                    entity.position[1] as f32,
                    entity.position[2] as f32,
                );
                items.push((pos, idx));
                index_to_id.push(entity.id);
            }
        }

        let tree = hisab::KdTree::build(&mut items);
        let count = index_to_id.len();
        self.spatial_index = Some(SpatialIndex { tree, index_to_id });
        trace!(entity_count = count, "spatial index rebuilt");
    }

    /// Invalidate the spatial index (call after spawn/despawn/move to force rebuild).
    pub fn invalidate_spatial_index(&mut self) {
        self.spatial_index = None;
    }

    /// Find all entities within `radius` of `center` using the KdTree spatial index.
    ///
    /// Returns an empty vec if the spatial index hasn't been built — call
    /// `rebuild_spatial_index` first. For small worlds or one-off queries,
    /// use `query_radius` instead (brute-force, no index needed).
    #[must_use]
    pub fn query_radius_indexed(&self, center: DVec3, radius: f64) -> Vec<&Entity> {
        let Some(index) = &self.spatial_index else {
            return Vec::new();
        };

        let query = hisab::Vec3::new(center.x as f32, center.y as f32, center.z as f32);
        let hits = index.tree.within_radius(query, radius as f32);

        hits.iter()
            .filter_map(|&(idx, _dist)| {
                let id = index.index_to_id.get(idx)?;
                self.entities.get(id)
            })
            .collect()
    }

    /// Find all entities within `radius` of `center` (brute-force scan).
    ///
    /// For large worlds (1000+ entities), prefer `rebuild_spatial_index` +
    /// `query_radius_indexed` for O(log n) performance.
    #[must_use]
    pub fn query_radius(&self, center: DVec3, radius: f64) -> Vec<&Entity> {
        let r2 = radius * radius;
        self.entities
            .values()
            .filter(|e| e.active && e.position_vec().distance_squared(center) <= r2)
            .collect()
    }

    /// Find all entities with the given kind.
    #[must_use]
    pub fn query_kind(&self, kind: &EntityKind) -> Vec<&Entity> {
        self.entities.values().filter(|e| &e.kind == kind).collect()
    }

    /// Find all entities with a specific tag.
    #[must_use]
    pub fn query_tag(&self, tag: &str) -> Vec<&Entity> {
        self.entities.values().filter(|e| e.has_tag(tag)).collect()
    }

    /// Take a snapshot of the current world state.
    #[must_use]
    pub fn snapshot(&self, tick: u64) -> WorldSnapshot {
        WorldSnapshot {
            tick,
            entities: self.entities.values().cloned().collect(),
        }
    }

    /// Restore the world from a snapshot, replacing all entities.
    pub fn restore(&mut self, snapshot: &WorldSnapshot) {
        self.entities.clear();
        for entity in &snapshot.entities {
            self.entities.insert(entity.id, entity.clone());
        }
        self.spatial_index = None;
    }

    /// Remove all entities from the world.
    pub fn clear(&mut self) {
        self.entities.clear();
        self.spatial_index = None;
    }

    /// Move an entity to a new position. Returns an error if the entity doesn't exist.
    ///
    /// Invalidates the spatial index — call `rebuild_spatial_index` after
    /// bulk moves if using indexed queries.
    pub fn move_entity(&mut self, id: EntityId, position: DVec3) -> Result<()> {
        let entity = self
            .entities
            .get_mut(&id)
            .ok_or_else(|| JoshuaError::SimulationError(format!("entity {id} not found")))?;
        entity.set_position(position);
        self.spatial_index = None;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entity_id_display() {
        let id = EntityId::new();
        let s = id.to_string();
        assert!(!s.is_empty());
    }

    #[test]
    fn entity_id_serde_roundtrip() {
        let id = EntityId::new();
        let json = serde_json::to_string(&id).unwrap();
        let back: EntityId = serde_json::from_str(&json).unwrap();
        assert_eq!(id, back);
    }

    #[test]
    fn entity_kind_serde_roundtrip() {
        let kinds = vec![
            EntityKind::Npc,
            EntityKind::Prop,
            EntityKind::Trigger,
            EntityKind::Player,
            EntityKind::Projectile,
            EntityKind::Custom("boss".into()),
        ];
        for kind in kinds {
            let json = serde_json::to_string(&kind).unwrap();
            let back: EntityKind = serde_json::from_str(&json).unwrap();
            assert_eq!(kind, back);
        }
    }

    #[test]
    fn entity_new_defaults() {
        let e = Entity::new("test", EntityKind::Prop);
        assert_eq!(e.name, "test");
        assert_eq!(e.kind, EntityKind::Prop);
        assert_eq!(e.position, [0.0; 3]);
        assert!(e.active);
        assert!(e.tags.is_empty());
    }

    #[test]
    fn entity_serde_roundtrip() {
        let mut e = Entity::new("chair", EntityKind::Prop);
        e.position = [1.0, 2.0, 3.0];
        e.tags.push("furniture".into());
        let json = serde_json::to_string(&e).unwrap();
        let back: Entity = serde_json::from_str(&json).unwrap();
        assert_eq!(back.name, "chair");
        assert_eq!(back.position, [1.0, 2.0, 3.0]);
        assert!(back.has_tag("furniture"));
    }

    #[test]
    fn entity_position_vec() {
        let mut e = Entity::new("test", EntityKind::Npc);
        e.position = [1.0, 2.0, 3.0];
        let v = e.position_vec();
        assert!((v.x - 1.0).abs() < f64::EPSILON);
        assert!((v.y - 2.0).abs() < f64::EPSILON);
        assert!((v.z - 3.0).abs() < f64::EPSILON);
    }

    #[test]
    fn entity_distance() {
        let mut a = Entity::new("a", EntityKind::Npc);
        a.position = [0.0, 0.0, 0.0];
        let mut b = Entity::new("b", EntityKind::Npc);
        b.position = [3.0, 4.0, 0.0];
        assert!((a.distance_to(&b) - 5.0).abs() < 1e-10);
    }

    #[test]
    fn world_spawn_and_get() {
        let mut world = World::new();
        let e = Entity::new("npc1", EntityKind::Npc);
        let id = e.id;
        world.spawn(e);
        assert_eq!(world.entity_count(), 1);
        assert_eq!(world.get(id).unwrap().name, "npc1");
    }

    #[test]
    fn world_despawn() {
        let mut world = World::new();
        let e = Entity::new("npc1", EntityKind::Npc);
        let id = e.id;
        world.spawn(e);
        let removed = world.despawn(id);
        assert!(removed.is_some());
        assert_eq!(world.entity_count(), 0);
        assert!(world.get(id).is_none());
    }

    #[test]
    fn world_query_radius() {
        let mut world = World::new();

        let mut close = Entity::new("close", EntityKind::Npc);
        close.position = [1.0, 0.0, 0.0];
        world.spawn(close);

        let mut far = Entity::new("far", EntityKind::Npc);
        far.position = [100.0, 0.0, 0.0];
        world.spawn(far);

        let results = world.query_radius(DVec3::ZERO, 5.0);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "close");
    }

    #[test]
    fn world_query_radius_indexed() {
        let mut world = World::new();

        let mut close = Entity::new("close", EntityKind::Npc);
        close.position = [1.0, 0.0, 0.0];
        world.spawn(close);

        let mut far = Entity::new("far", EntityKind::Npc);
        far.position = [100.0, 0.0, 0.0];
        world.spawn(far);

        // Without index, returns empty.
        let results = world.query_radius_indexed(DVec3::ZERO, 5.0);
        assert!(results.is_empty());

        // Build index.
        world.rebuild_spatial_index();

        let results = world.query_radius_indexed(DVec3::ZERO, 5.0);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "close");
    }

    #[test]
    fn world_spatial_index_invalidated_on_spawn() {
        let mut world = World::new();
        let mut e = Entity::new("a", EntityKind::Npc);
        e.position = [1.0, 0.0, 0.0];
        world.spawn(e);
        world.rebuild_spatial_index();

        // Spawn invalidates.
        world.spawn(Entity::new("b", EntityKind::Npc));
        let results = world.query_radius_indexed(DVec3::ZERO, 100.0);
        assert!(results.is_empty()); // index invalidated
    }

    #[test]
    fn world_query_radius_indexed_with_inactive_entities() {
        let mut world = World::new();
        // Spawn several entities, deactivate some to create index gaps.
        let mut e1 = Entity::new("a", EntityKind::Npc);
        e1.position = [1.0, 0.0, 0.0];
        let id1 = e1.id;
        world.spawn(e1);

        let mut e2 = Entity::new("b", EntityKind::Npc);
        e2.position = [2.0, 0.0, 0.0];
        let id2 = e2.id;
        world.spawn(e2);

        let mut e3 = Entity::new("c", EntityKind::Npc);
        e3.position = [3.0, 0.0, 0.0];
        let id3 = e3.id;
        world.spawn(e3);

        // Deactivate the middle entity.
        world.get_mut(id2).unwrap().active = false;

        world.rebuild_spatial_index();

        // Should only find the two active entities.
        let results = world.query_radius_indexed(DVec3::ZERO, 100.0);
        assert_eq!(results.len(), 2);
        let result_ids: Vec<_> = results.iter().map(|e| e.id).collect();
        assert!(result_ids.contains(&id1));
        assert!(result_ids.contains(&id3));
        assert!(!result_ids.contains(&id2));
    }

    #[test]
    fn world_query_kind() {
        let mut world = World::new();
        world.spawn(Entity::new("npc", EntityKind::Npc));
        world.spawn(Entity::new("prop", EntityKind::Prop));
        world.spawn(Entity::new("npc2", EntityKind::Npc));
        assert_eq!(world.query_kind(&EntityKind::Npc).len(), 2);
        assert_eq!(world.query_kind(&EntityKind::Prop).len(), 1);
    }

    #[test]
    fn world_query_tag() {
        let mut world = World::new();
        let mut e = Entity::new("tagged", EntityKind::Prop);
        e.tags.push("interactive".into());
        world.spawn(e);
        world.spawn(Entity::new("untagged", EntityKind::Prop));
        assert_eq!(world.query_tag("interactive").len(), 1);
    }

    #[test]
    fn world_snapshot_restore() {
        let mut world = World::new();
        let e = Entity::new("npc", EntityKind::Npc);
        let id = e.id;
        world.spawn(e);

        let snap = world.snapshot(42);
        assert_eq!(snap.tick, 42);
        assert_eq!(snap.entities.len(), 1);

        world.clear();
        assert_eq!(world.entity_count(), 0);

        world.restore(&snap);
        assert_eq!(world.entity_count(), 1);
        assert!(world.get(id).is_some());
    }

    #[test]
    fn world_snapshot_serde_roundtrip() {
        let mut world = World::new();
        world.spawn(Entity::new("a", EntityKind::Npc));
        let snap = world.snapshot(10);
        let json = serde_json::to_string(&snap).unwrap();
        let back: WorldSnapshot = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tick, 10);
        assert_eq!(back.entities.len(), 1);
    }

    #[test]
    fn world_move_entity() {
        let mut world = World::new();
        let e = Entity::new("mover", EntityKind::Npc);
        let id = e.id;
        world.spawn(e);
        world.move_entity(id, DVec3::new(5.0, 10.0, 15.0)).unwrap();
        assert_eq!(world.get(id).unwrap().position, [5.0, 10.0, 15.0]);
    }

    #[test]
    fn world_move_missing_entity() {
        let mut world = World::new();
        let result = world.move_entity(EntityId::new(), DVec3::ZERO);
        assert!(result.is_err());
    }

    #[test]
    fn world_serde_roundtrip() {
        let mut world = World::new();
        world.spawn(Entity::new("a", EntityKind::Npc));
        world.spawn(Entity::new("b", EntityKind::Prop));
        let json = serde_json::to_string(&world).unwrap();
        let back: World = serde_json::from_str(&json).unwrap();
        assert_eq!(back.entity_count(), 2);
    }

    #[test]
    fn world_default() {
        let world = World::default();
        assert_eq!(world.entity_count(), 0);
    }
}
