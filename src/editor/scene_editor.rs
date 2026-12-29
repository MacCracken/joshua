//! Runs editor commands on a scene.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use super::{EditorCommand, EditorMode, EditorState};
use crate::error::{JoshuaError, Result};
use crate::scene::{EntityTemplate, SceneDefinition, SceneEntity, SceneNpcConfig};
use crate::world::{Entity, EntityId, World};

/// Commands that can be undone. Older ones are forgotten.
const MAX_UNDO: usize = 1000;

/// What a scene knows about an entity, and a world does not.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Extras {
    template: Option<String>,
    /// Its own NPC configuration, not that of the template.
    npc: Option<SceneNpcConfig>,
}

/// An entity before or after a change.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Placed {
    entity: Entity,
    extras: Extras,
}

/// A change of one entity. It works in both directions.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Change {
    entity_id: EntityId,
    /// `None` if it was not there.
    before: Option<Box<Placed>>,
    after: Option<Box<Placed>>,
    /// The entity after it, to put it back in the same place.
    next: Option<EntityId>,
}

/// What a command has done.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Step {
    changes: Vec<Change>,
    selected_before: Vec<EntityId>,
    selected_after: Vec<EntityId>,
}

/// Edits a scene, with undo and redo.
///
/// The editor holds the entities of the scene in a [`World`], in which they can be shown and
/// queried. They only change through commands, so that each change can be undone, exactly: also
/// the order of the entities is the same as before.
///
/// To try out a scene, load [`to_scene`](Self::to_scene) into a simulation. What happens there
/// does not change the scene.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SceneEditor {
    /// The scene without its entities.
    scene: SceneDefinition,
    world: World,
    extras: BTreeMap<EntityId, Extras>,
    state: EditorState,
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// The length of `undo` when the scene was saved. `None` if there is no way back to that.
    saved_at: Option<usize>,
}

impl SceneEditor {
    /// Open a scene.
    ///
    /// Returns an error if it is not [valid](SceneDefinition::validate).
    pub fn open(scene: &SceneDefinition) -> Result<Self> {
        scene.validate()?;
        let mut world = World::new();
        world.reserve(scene.entities.len());
        let mut extras = BTreeMap::new();
        for definition in &scene.entities {
            let (entity, _) = scene.resolve(definition)?;
            let id = world.spawn(entity);
            extras.insert(
                id,
                Extras {
                    template: definition.template.clone(),
                    npc: definition.npc.clone(),
                },
            );
        }
        let mut scene = scene.clone();
        scene.entities.clear();
        Ok(Self {
            scene,
            world,
            extras,
            state: EditorState::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            saved_at: Some(0),
        })
    }

    /// The scene as it is now, to save it.
    ///
    /// Entities keep their template if they still fit it. If its tags, properties or kind were
    /// changed in an entity, everything is written out instead.
    #[must_use]
    pub fn to_scene(&self) -> SceneDefinition {
        let mut scene = self.scene.clone();
        scene.entities = self
            .world
            .entities()
            .map(|entity| self.definition_of(entity))
            .collect();
        scene
    }

    fn definition_of(&self, entity: &Entity) -> SceneEntity {
        let extras = self.extras.get(&entity.id).cloned().unwrap_or_default();
        let mut definition = SceneEntity::new(entity.name.clone(), entity.kind.clone());
        definition.position = entity.position;
        definition.rotation = entity.rotation;
        definition.active = entity.active;
        definition.tags.clone_from(&entity.tags);
        definition.properties.clone_from(&entity.properties);
        definition.npc = extras.npc;

        let Some(template) = self.template_of(entity.id) else {
            return definition;
        };
        let fits = entity.kind == template.kind
            && entity.tags.starts_with(&template.tags)
            && template
                .properties
                .keys()
                .all(|key| entity.properties.contains_key(key));
        if fits {
            definition.tags.drain(..template.tags.len());
            definition
                .properties
                .retain(|key, value| template.properties.get(key) != Some(value));
            definition.template = Some(template.name.clone());
        } else if definition.npc.is_none() {
            definition.npc.clone_from(&template.npc);
        }
        definition
    }

    fn template_of(&self, id: EntityId) -> Option<&EntityTemplate> {
        let name = self.extras.get(&id)?.template.as_ref()?;
        self.scene.find_template(name)
    }

    /// The entities of the scene.
    #[must_use]
    pub fn world(&self) -> &World {
        &self.world
    }

    /// Mode, selection, grid, and the commands that can be undone and redone.
    #[must_use]
    pub fn state(&self) -> &EditorState {
        &self.state
    }

    /// The templates of the scene.
    #[must_use]
    pub fn templates(&self) -> &[EntityTemplate] {
        &self.scene.templates
    }

    /// The NPC configuration of an entity: its own, or that of its template.
    #[must_use]
    pub fn npc(&self, id: EntityId) -> Option<&SceneNpcConfig> {
        let own = self.extras.get(&id)?.npc.as_ref();
        own.or_else(|| self.template_of(id)?.npc.as_ref())
    }

    /// Set the interaction mode.
    pub fn set_mode(&mut self, mode: EditorMode) {
        self.state.mode = mode;
    }

    /// Show the grid or not, set its spacing, and whether positions snap to it.
    pub fn set_grid(&mut self, show: bool, spacing: f64, snap: bool) {
        self.state.show_grid = show;
        self.state.grid_spacing = spacing;
        self.state.snap_to_grid = snap;
    }

    /// Add a template to the scene. This cannot be undone.
    ///
    /// Returns an error if there is one with the same name, or its NPC configuration is not
    /// valid.
    pub fn add_template(&mut self, template: EntityTemplate) -> Result<()> {
        let mut scene = self.scene.clone();
        scene.templates.push(template);
        scene.validate()?;
        self.scene = scene;
        self.saved_at = None;
        Ok(())
    }

    /// Run a command.
    ///
    /// Returns an error, and changes nothing, if an entity or template is not in the scene, a
    /// position or rotation is not finite, or an NPC configuration is not valid.
    pub fn run(&mut self, mut command: EditorCommand) -> Result<()> {
        let selected_before = self.state.selection.entities.clone();
        let mut changes = Vec::new();
        if let Err(e) = self.perform(&mut command, &mut changes) {
            self.revert(&changes);
            self.state.selection.entities = selected_before;
            return Err(e);
        }
        debug!(?command, "editor command");

        if self.saved_at.is_some_and(|saved| saved > self.undo.len()) {
            self.saved_at = None; // it was undone, and cannot be redone any more
        }
        self.redo.clear();
        self.undo.push(Step {
            changes,
            selected_before,
            selected_after: self.state.selection.entities.clone(),
        });
        self.state.execute(command);
        if self.undo.len() > MAX_UNDO {
            self.undo.remove(0);
            self.state.undo_stack.remove(0);
            self.saved_at = self.saved_at.and_then(|saved| saved.checked_sub(1));
        }
        Ok(())
    }

    /// Undo the last command. Returns it, or `None` if there is none.
    pub fn undo(&mut self) -> Option<EditorCommand> {
        let step = self.undo.pop()?;
        self.revert(&step.changes);
        self.state
            .selection
            .entities
            .clone_from(&step.selected_before);
        self.redo.push(step);
        self.state.undo()
    }

    /// Redo the command that was undone last. Returns it, or `None` if there is none.
    pub fn redo(&mut self) -> Option<EditorCommand> {
        let step = self.redo.pop()?;
        for change in &step.changes {
            self.put(change.entity_id, change.after.as_deref(), change.next);
        }
        self.state
            .selection
            .entities
            .clone_from(&step.selected_after);
        self.undo.push(step);
        self.state.redo()
    }

    /// Whether the scene was changed since it was opened or saved. Selecting counts as well.
    #[must_use]
    pub fn is_modified(&self) -> bool {
        self.saved_at != Some(self.undo.len())
    }

    /// Call this after saving [`to_scene`](Self::to_scene).
    pub fn mark_saved(&mut self) {
        self.saved_at = Some(self.undo.len());
    }

    /// Move all selected entities by a distance, as one command. Does nothing if there are
    /// none.
    pub fn move_selection(&mut self, by: [f64; 3]) -> Result<()> {
        self.for_selection(|entity| EditorCommand::MoveEntity {
            entity_id: entity.id,
            from: entity.position,
            to: std::array::from_fn(|i| entity.position[i] + by[i]),
        })
    }

    /// Delete all selected entities, as one command. Does nothing if there are none.
    pub fn delete_selection(&mut self) -> Result<()> {
        self.for_selection(|entity| EditorCommand::DeleteEntity {
            entity_id: entity.id,
        })
    }

    fn for_selection(&mut self, command: impl Fn(&Entity) -> EditorCommand) -> Result<()> {
        let selected = self.state.selection.entities.iter();
        let entities = selected.filter_map(|id| self.world.get(*id));
        let commands: Vec<_> = entities.map(command).collect();
        if commands.is_empty() {
            return Ok(());
        }
        self.run(EditorCommand::Group { commands })
    }

    /// Run a command, and note what it changes. If it fails, the changes so far are noted.
    fn perform(&mut self, command: &mut EditorCommand, changes: &mut Vec<Change>) -> Result<()> {
        match command {
            EditorCommand::Select { entity_id } => {
                self.placed(*entity_id)?;
                self.state.selection.select(*entity_id);
            }
            EditorCommand::ToggleSelection { entity_id } => {
                self.placed(*entity_id)?;
                self.state.selection.toggle(*entity_id);
            }
            EditorCommand::DeselectAll => self.state.selection.clear(),
            EditorCommand::MoveEntity {
                entity_id,
                from,
                to,
            } => {
                let mut placed = self.placed(*entity_id)?;
                *from = placed.entity.position;
                *to = self.state.snap(*to);
                placed.entity.position = *to;
                self.replace(placed, changes)?;
            }
            EditorCommand::RotateEntity {
                entity_id,
                from,
                to,
            } => {
                let mut placed = self.placed(*entity_id)?;
                *from = placed.entity.rotation;
                placed.entity.rotation = *to;
                self.replace(placed, changes)?;
            }
            EditorCommand::UpdateEntity { entity } => {
                let mut placed = self.placed(entity.id)?;
                placed.entity = Entity::clone(entity);
                self.replace(placed, changes)?;
            }
            EditorCommand::SetNpc { entity_id, npc } => {
                let mut placed = self.placed(*entity_id)?;
                placed.extras.npc.clone_from(npc);
                self.replace(placed, changes)?;
            }
            EditorCommand::DeleteEntity { entity_id } => {
                let placed = self.placed(*entity_id)?;
                changes.push(Change {
                    entity_id: *entity_id,
                    before: Some(Box::new(placed)),
                    after: None,
                    next: self.world.next_after(*entity_id),
                });
                self.put(*entity_id, None, None);
                self.state.selection.remove(*entity_id);
            }
            EditorCommand::SpawnFromTemplate { template, position } => {
                *position = self.state.snap(*position);
                let definition =
                    SceneEntity::new(self.unused_name(template), crate::world::EntityKind::Prop)
                        .with_template(template.clone())
                        .with_position(*position);
                let (entity, _) = self.scene.resolve(&definition)?;
                let entity_id = entity.id;
                let extras = Extras {
                    template: definition.template,
                    npc: None,
                };
                let placed = Placed { entity, extras };
                check(&self.scene, &placed)?;
                self.put(entity_id, Some(&placed), None);
                changes.push(Change {
                    entity_id,
                    before: None,
                    after: Some(Box::new(placed)),
                    next: None,
                });
                self.state.selection.select(entity_id);
            }
            EditorCommand::Group { commands } => {
                for command in commands {
                    self.perform(command, changes)?;
                }
            }
        }
        Ok(())
    }

    fn placed(&self, id: EntityId) -> Result<Placed> {
        let entity = self.world.get(id).ok_or_else(|| {
            JoshuaError::InvalidParameter(format!("entity {id} is not in the scene"))
        })?;
        Ok(Placed {
            entity: entity.clone(),
            extras: self.extras.get(&id).cloned().unwrap_or_default(),
        })
    }

    /// Replace an entity that is in the scene.
    fn replace(&mut self, after: Placed, changes: &mut Vec<Change>) -> Result<()> {
        check(&self.scene, &after)?;
        let entity_id = after.entity.id;
        let before = self.placed(entity_id)?;
        self.put(entity_id, Some(&after), None);
        changes.push(Change {
            entity_id,
            before: Some(Box::new(before)),
            after: Some(Box::new(after)),
            next: None,
        });
        Ok(())
    }

    fn revert(&mut self, changes: &[Change]) {
        for change in changes.iter().rev() {
            self.put(change.entity_id, change.before.as_deref(), change.next);
        }
    }

    /// Make an entity what it is before or after a change.
    fn put(&mut self, id: EntityId, placed: Option<&Placed>, next: Option<EntityId>) {
        let Some(Placed { entity, extras }) = placed else {
            self.world.despawn(id);
            self.extras.remove(&id);
            return;
        };
        self.extras.insert(id, extras.clone());
        if self.world.get(id).is_some() {
            self.world.spawn(entity.clone()); // in its place
        } else {
            self.world.spawn_before(entity.clone(), next);
        }
    }

    /// The name of a template, with a number if there is an entity with that name.
    fn unused_name(&self, template: &str) -> String {
        let used = |name: &str| self.world.entities().any(|e| e.name == name);
        std::iter::once(template.to_owned())
            .chain((2..).map(|n| format!("{template} {n}")))
            .find(|name| !used(name))
            .unwrap_or_default()
    }
}

/// Check what `SceneDefinition::validate` would complain about after saving.
fn check(scene: &SceneDefinition, placed: &Placed) -> Result<()> {
    let mut one = SceneDefinition::new(scene.name.clone());
    let mut definition = SceneEntity::new(placed.entity.name.clone(), placed.entity.kind.clone());
    definition.position = placed.entity.position;
    definition.rotation = placed.entity.rotation;
    definition.npc.clone_from(&placed.extras.npc);
    one.entities.push(definition);
    one.validate()
}

#[cfg(test)]
mod tests;
