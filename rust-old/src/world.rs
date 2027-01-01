//! Game world management — entity spawning, spatial queries, world state snapshots.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::fmt;

use tracing::{debug, trace};

use hisab::DVec3;
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use uuid::Uuid;

use crate::error::{JoshuaError, Result};

// ---------------------------------------------------------------------------
// EntityId
// ---------------------------------------------------------------------------

/// Unique identifier for an entity in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EntityId(pub Uuid);

impl EntityId {
    /// Generate a new random entity ID.
    ///
    /// The ID differs in every run. If two runs of a simulation have to produce the
    /// same output, take IDs from
    /// [`Simulation::next_entity_id`](crate::simulation::Simulation::next_entity_id).
    #[must_use]
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }

    /// The `index`-th ID that belongs to `seed`. Always the same for the same arguments.
    #[must_use]
    pub fn from_seed(seed: u64, index: u64) -> Self {
        Self(seeded_uuid(seed, index))
    }
}

/// A well-formed (version 4 layout) UUID computed from a seed and an index.
pub(crate) fn seeded_uuid(seed: u64, index: u64) -> Uuid {
    // The upper half depends on the seed alone and the lower half also on the index.
    // `mix` is a bijection and the version bits only touch the upper half, so indices
    // below 2^62 never collide within a seed.
    let high = mix(seed);
    let low = index ^ (mix(high) >> 2);
    uuid::Builder::from_bytes(*Uuid::from_u64_pair(high, low).as_bytes())
        .with_version(uuid::Version::Random)
        .with_variant(uuid::Variant::RFC4122)
        .into_uuid()
}

/// The finalizer of SplitMix64.
fn mix(value: u64) -> u64 {
    let mut z = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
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
    #[serde(serialize_with = "crate::serde_util::sorted_map")]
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
///
/// Entities are kept, iterated, queried and saved in the order in which they were
/// spawned. The same sequence of calls gives the same results in every run.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct World {
    /// Entities in spawn order. A despawned entity leaves a gap until `compact`.
    slots: Vec<Option<Entity>>,
    /// Where each entity is in `slots`.
    index: HashMap<EntityId, usize>,
    /// Spatial index for accelerated radius queries. Dropped as soon as anything moves.
    spatial_index: Option<SpatialIndex>,
}

/// Internal spatial acceleration structure. Its values are positions in `World::slots`.
#[derive(Debug, Clone)]
struct SpatialIndex {
    tree: hisab::KdTree,
}

/// The tree works with `f32`, and squares distances. Queries that reach further than
/// this scan all entities instead, and entities further out are left out of the tree.
const INDEX_MAX_REACH: f64 = 1e15;

/// Bound on the relative error of the tree's `f32` arithmetic, with room to spare
/// (`f32::EPSILON` is about 1.2e-7).
const INDEX_SLACK: f64 = 1e-6;

/// Gaps are tolerated until there are this many of them and they outnumber the entities.
const MIN_GAPS_TO_COMPACT: usize = 32;

impl World {
    /// Create an empty world.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Make room for this many more entities. Spawning them is faster then.
    pub fn reserve(&mut self, additional: usize) {
        self.slots.reserve(additional);
        self.index.reserve(additional);
    }

    /// Spawn an entity into the world. Returns the entity's ID.
    ///
    /// If the world already has an entity with this ID, it is replaced.
    pub fn spawn(&mut self, entity: Entity) -> EntityId {
        let id = entity.id;
        trace!(entity_id = %id, name = %entity.name, kind = ?entity.kind, "entity spawned");
        self.insert(entity);
        self.spatial_index = None;
        id
    }

    fn insert(&mut self, entity: Entity) {
        match self.index.entry(entity.id) {
            Entry::Occupied(slot) => self.slots[*slot.get()] = Some(entity),
            Entry::Vacant(slot) => {
                slot.insert(self.slots.len());
                self.slots.push(Some(entity));
            }
        }
    }

    /// Despawn (remove) an entity by ID. Returns the entity if it existed.
    pub fn despawn(&mut self, id: EntityId) -> Option<Entity> {
        let slot = self.index.remove(&id)?;
        let removed = self.slots[slot].take();
        debug!(entity_id = %id, "entity despawned");
        self.spatial_index = None;

        let gaps = self.slots.len() - self.index.len();
        if gaps >= MIN_GAPS_TO_COMPACT && gaps > self.index.len() {
            self.compact();
        }
        removed
    }

    /// Close the gaps that despawned entities left behind.
    fn compact(&mut self) {
        self.slots.retain(Option::is_some);
        for (slot, entity) in self.slots.iter().flatten().enumerate() {
            self.index.insert(entity.id, slot);
        }
    }

    /// The entity that was spawned next after another one, of those that are left.
    pub(crate) fn next_after(&self, id: EntityId) -> Option<EntityId> {
        let slot = *self.index.get(&id)?;
        let next = self.slots[slot + 1..].iter().flatten().next()?;
        Some(next.id)
    }

    /// Spawn an entity as if it had been spawned right before another one, or as the last one
    /// if that is not there.
    pub(crate) fn spawn_before(&mut self, entity: Entity, next: Option<EntityId>) {
        let next = next.filter(|next| *next != entity.id && self.index.contains_key(next));
        let Some(next) = next else {
            self.spawn(entity);
            return;
        };
        self.despawn(entity.id);
        if let Some(slot) = self.index.get(&next).copied() {
            self.slots.insert(slot, Some(entity));
        }
        self.compact();
        self.spatial_index = None;
    }

    /// Get an immutable reference to an entity.
    #[must_use]
    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        self.slots[*self.index.get(&id)?].as_ref()
    }

    /// Get a mutable reference to an entity.
    ///
    /// Drops the spatial index, because the entity may be moved. Do not change its `id`:
    /// the world would still find it under the old one.
    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        let slot = *self.index.get(&id)?;
        self.spatial_index = None;
        self.slots[slot].as_mut()
    }

    /// Number of entities in the world.
    #[must_use]
    pub fn entity_count(&self) -> usize {
        self.index.len()
    }

    /// Iterate over all entities, in spawn order.
    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.slots.iter().flatten()
    }

    /// Iterate over all entities mutably, in spawn order.
    ///
    /// Drops the spatial index, because the entities may be moved. Do not change an
    /// entity's `id`: the world would still find it under the old one.
    pub fn entities_mut(&mut self) -> impl Iterator<Item = &mut Entity> {
        self.spatial_index = None;
        self.slots.iter_mut().flatten()
    }

    /// Rebuild the spatial index (KdTree) for accelerated radius queries.
    ///
    /// Call this after bulk entity spawning or position changes. It takes effect in
    /// `query_radius_indexed`, until an entity is next spawned, despawned or borrowed
    /// mutably. Building it costs far more than one brute-force query, so it pays off
    /// with many queries between two changes.
    pub fn rebuild_spatial_index(&mut self) {
        let mut items: Vec<(hisab::Vec3, usize)> = self
            .slots
            .iter()
            .enumerate()
            .filter_map(|(slot, entity)| {
                let entity = entity.as_ref()?;
                // Also false for NaN, which no query matches either.
                let in_reach = entity.position.iter().all(|c| c.abs() <= INDEX_MAX_REACH);
                (entity.active && in_reach).then(|| (entity.position_vec().as_vec3(), slot))
            })
            .collect();

        let tree = hisab::KdTree::build(&mut items);
        trace!(entity_count = items.len(), "spatial index rebuilt");
        self.spatial_index = Some(SpatialIndex { tree });
    }

    /// Drop the spatial index. Queries scan all entities until it is rebuilt.
    ///
    /// There is no need to call this: every change to the world does it.
    pub fn invalidate_spatial_index(&mut self) {
        self.spatial_index = None;
    }

    /// Find all active entities within `radius` of `center`, using the spatial index.
    ///
    /// Returns the same entities in the same order as [`query_radius`](Self::query_radius),
    /// and falls back to it if there is no current index — see
    /// [`rebuild_spatial_index`](Self::rebuild_spatial_index).
    #[must_use]
    pub fn query_radius_indexed(&self, center: DVec3, radius: f64) -> Vec<&Entity> {
        let reach = center.length() + radius;
        let Some(index) = &self.spatial_index else {
            return self.query_radius(center, radius);
        };
        // Also false for NaN.
        if !(radius >= 0.0 && reach <= INDEX_MAX_REACH) {
            return self.query_radius(center, radius);
        }

        // The tree rounds to f32. Search a little wider, then check with full precision.
        let wide = (radius + reach * INDEX_SLACK) as f32;
        let mut slots: Vec<usize> = index
            .tree
            // The square of a smaller radius would lose its precision, or be 0.
            .within_radius(center.as_vec3(), wide.max(f32::MIN_POSITIVE.sqrt()))
            .into_iter()
            .map(|(slot, _)| slot)
            .collect();
        slots.sort_unstable();
        slots
            .into_iter()
            .filter_map(|slot| self.slots[slot].as_ref())
            .filter(|e| within(e, center, radius))
            .collect()
    }

    /// Find all active entities within `radius` of `center` (brute-force scan), in spawn
    /// order.
    ///
    /// Finds nothing if `radius` is negative or NaN. For large worlds, consider
    /// `rebuild_spatial_index` + `query_radius_indexed`.
    #[must_use]
    pub fn query_radius(&self, center: DVec3, radius: f64) -> Vec<&Entity> {
        self.entities()
            .filter(|e| e.active && within(e, center, radius))
            .collect()
    }

    /// Find all entities with the given kind, in spawn order.
    #[must_use]
    pub fn query_kind(&self, kind: &EntityKind) -> Vec<&Entity> {
        self.entities().filter(|e| &e.kind == kind).collect()
    }

    /// Find all entities with a specific tag, in spawn order.
    #[must_use]
    pub fn query_tag(&self, tag: &str) -> Vec<&Entity> {
        self.entities().filter(|e| e.has_tag(tag)).collect()
    }

    /// Take a snapshot of the current world state.
    #[must_use]
    pub fn snapshot(&self, tick: u64) -> WorldSnapshot {
        WorldSnapshot {
            tick,
            entities: self.entities().cloned().collect(),
        }
    }

    /// Restore the world from a snapshot, replacing all entities.
    pub fn restore(&mut self, snapshot: &WorldSnapshot) {
        *self = snapshot.entities.iter().cloned().collect();
    }

    /// Remove all entities from the world.
    pub fn clear(&mut self) {
        self.slots.clear();
        self.index.clear();
        self.spatial_index = None;
    }

    /// Move an entity to a new position.
    ///
    /// Returns an error if the entity doesn't exist or the position is not finite.
    /// Drops the spatial index — call `rebuild_spatial_index` after bulk moves if using
    /// indexed queries.
    pub fn move_entity(&mut self, id: EntityId, position: DVec3) -> Result<()> {
        if !position.is_finite() {
            return Err(JoshuaError::InvalidParameter(format!(
                "cannot move entity {id} to {position}"
            )));
        }
        self.get_mut(id)
            .ok_or_else(|| JoshuaError::SimulationError(format!("entity {id} not found")))?
            .set_position(position);
        Ok(())
    }
}

/// Whether an entity is within `radius` of `center`. A negative radius reaches nothing.
#[inline]
fn within(entity: &Entity, center: DVec3, radius: f64) -> bool {
    radius >= 0.0 && entity.position_vec().distance_squared(center) <= radius * radius
}

impl FromIterator<Entity> for World {
    /// Spawn all entities into a new world. The last one with an ID wins.
    fn from_iter<I: IntoIterator<Item = Entity>>(entities: I) -> Self {
        let entities = entities.into_iter();
        let mut world = Self::new();
        world.reserve(entities.size_hint().0);
        for entity in entities {
            world.insert(entity);
        }
        world
    }
}

// The entities are saved as a list, which keeps their order in every format. Up to 0.1.0
// they were a map from ID to entity; that is still read.

impl Serialize for World {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        struct Entities<'a>(&'a World);

        impl Serialize for Entities<'_> {
            fn serialize<S: Serializer>(
                &self,
                serializer: S,
            ) -> std::result::Result<S::Ok, S::Error> {
                serializer.collect_seq(self.0.entities())
            }
        }

        #[derive(Serialize)]
        #[serde(rename = "World")]
        struct Data<'a> {
            entities: Entities<'a>,
        }

        Data {
            entities: Entities(self),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for World {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        struct EntitiesVisitor;

        impl<'de> Visitor<'de> for EntitiesVisitor {
            type Value = World;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a list of entities, or a map from ID to entity")
            }

            fn visit_seq<A: SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> std::result::Result<World, A::Error> {
                let mut world = World::new();
                while let Some(entity) = seq.next_element()? {
                    world.insert(entity);
                }
                Ok(world)
            }

            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> std::result::Result<World, A::Error> {
                let mut world = World::new();
                while let Some((_, entity)) = map.next_entry::<EntityId, Entity>()? {
                    world.insert(entity);
                }
                Ok(world)
            }
        }

        fn entities<'de, D: Deserializer<'de>>(
            deserializer: D,
        ) -> std::result::Result<World, D::Error> {
            deserializer.deserialize_any(EntitiesVisitor)
        }

        #[derive(Deserialize)]
        #[serde(rename = "World")]
        struct Data {
            #[serde(deserialize_with = "entities")]
            entities: World,
        }

        Data::deserialize(deserializer).map(|data| data.entities)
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

        // Without index, scans all entities.
        let results = world.query_radius_indexed(DVec3::ZERO, 5.0);
        assert_eq!(results.len(), 1);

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
        assert_eq!(results.len(), 2); // the new entity is not missed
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

    #[test]
    fn entity_ids_from_seed() {
        assert_eq!(EntityId::from_seed(7, 3), EntityId::from_seed(7, 3));
        let ids: std::collections::HashSet<_> = (0..4)
            .flat_map(|seed| (0..1000).map(move |i| EntityId::from_seed(seed, i)))
            .collect();
        assert_eq!(ids.len(), 4000);
        assert_eq!(EntityId::from_seed(0, 0).0.get_version_num(), 4);
    }

    #[test]
    fn despawning_keeps_order_and_lookups() {
        let mut world = World::new();
        let ids: Vec<_> = (0..200)
            .map(|i| world.spawn(Entity::new(format!("{i}"), EntityKind::Prop)))
            .collect();
        for (i, id) in ids.iter().enumerate() {
            if i % 10 != 0 {
                assert_eq!(world.despawn(*id).unwrap().name, i.to_string());
                assert!(world.despawn(*id).is_none());
            }
        }
        // The gaps were closed at some point.
        assert!(world.slots.len() < 100);
        assert_eq!(world.entity_count(), 20);
        let expected: Vec<_> = ids.iter().step_by(10).copied().collect();
        assert!(world.entities().map(|e| e.id).eq(expected.iter().copied()));
        for id in expected {
            assert_eq!(world.get(id).unwrap().id, id);
        }
    }

    #[test]
    fn spawning_an_id_again_replaces_the_entity() {
        let mut world = World::new();
        let mut entity = Entity::new("old", EntityKind::Prop);
        let id = world.spawn(entity.clone());
        world.spawn(Entity::new("other", EntityKind::Prop));
        entity.name = "new".into();
        world.spawn(entity);
        assert_eq!(world.entity_count(), 2);
        assert_eq!(world.get(id).unwrap().name, "new");
        assert_eq!(world.entities().next().unwrap().id, id);
    }

    #[test]
    fn indexed_query_equals_the_scan() {
        let mut rng = crate::rng::SimRng::new(1, 0);
        for scale in [1e-20, 1.0, 1e3, 1e8, 1e14] {
            let mut world = World::new();
            for i in 0..300 {
                let mut e = Entity::new(format!("{i}"), EntityKind::Prop);
                // On a grid, so that many entities are exactly on the radius.
                e.position = std::array::from_fn(|_| rng.next_f64_range(-5.0, 6.0).floor() * scale);
                e.active = i % 7 != 0;
                world.spawn(e);
            }
            world.rebuild_spatial_index();
            for _ in 0..200 {
                let center = DVec3::from_array(std::array::from_fn(|_| {
                    rng.next_f64_range(-5.0, 6.0).floor() * scale
                }));
                let radius = rng.next_f64_range(0.0, 6.0).floor() * scale;
                let scanned: Vec<_> = world.query_radius(center, radius);
                let indexed: Vec<_> = world.query_radius_indexed(center, radius);
                assert!(
                    scanned
                        .iter()
                        .map(|e| e.id)
                        .eq(indexed.iter().map(|e| e.id)),
                    "center {center}, radius {radius}"
                );
            }
        }
    }

    #[test]
    fn indexed_query_with_extreme_values() {
        let mut world = World::new();
        for x in [0.0, 1e200, f64::INFINITY, f64::NAN] {
            let mut e = Entity::new(format!("{x}"), EntityKind::Prop);
            e.position = [x, 0.0, 0.0];
            world.spawn(e);
        }
        world.rebuild_spatial_index();
        for center in [0.0, 1e200, f64::NAN] {
            for radius in [0.0, 1.0, 1e150, f64::INFINITY, f64::NAN, -1.0] {
                let center = DVec3::new(center, 0.0, 0.0);
                assert_eq!(
                    world.query_radius(center, radius).len(),
                    world.query_radius_indexed(center, radius).len(),
                    "center {center}, radius {radius}"
                );
            }
        }
    }

    #[test]
    fn moving_to_nan_is_an_error() {
        let mut world = World::new();
        let id = world.spawn(Entity::new("e", EntityKind::Prop));
        assert!(world.move_entity(id, DVec3::NAN).is_err());
        assert_eq!(world.get(id).unwrap().position, [0.0; 3]);
    }

    #[test]
    fn world_reads_the_format_of_0_1_0() {
        let entity = Entity::new("old", EntityKind::Prop);
        let json = serde_json::json!({ "entities": { entity.id.to_string(): entity } });
        let world: World = serde_json::from_value(json).unwrap();
        assert_eq!(world.get(entity.id).unwrap().name, "old");
    }
}
