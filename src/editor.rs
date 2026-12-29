//! Visual editor — edit scenes, with undo and redo.
//!
//! [`SceneEditor`] does the work: it holds a scene, runs [`EditorCommand`]s on it, and gives it
//! back. The user interface is up to the application: joshua draws nothing, and does not
//! depend on a GUI library.
//!
//! ```
//! use joshua::{EditorCommand, SceneDefinition, SceneEditor};
//!
//! let scene = SceneDefinition::from_toml(r#"
//!     name = "Yard"
//!     [[templates]]
//!     name = "crate"
//!     kind = "Prop"
//! "#)?;
//! let mut editor = SceneEditor::open(&scene)?;
//! editor.run(EditorCommand::SpawnFromTemplate {
//!     template: "crate".into(),
//!     position: [1.0, 0.0, 2.0],
//! })?;
//! editor.move_selection([5.0, 0.0, 0.0])?;
//! assert_eq!(editor.to_scene().entities[0].position, [6.0, 0.0, 2.0]);
//! editor.undo();
//! assert_eq!(editor.to_scene().entities[0].position, [1.0, 0.0, 2.0]);
//! let toml = editor.to_scene().to_toml()?; // to save it
//! # Ok::<(), joshua::JoshuaError>(())
//! ```

mod scene_editor;

pub use scene_editor::SceneEditor;

use serde::{Deserialize, Serialize};

use crate::scene::SceneNpcConfig;
use crate::world::{Entity, EntityId};

// ---------------------------------------------------------------------------
// EditorMode
// ---------------------------------------------------------------------------

/// The editor's current interaction mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum EditorMode {
    /// Selecting entities.
    Select,
    /// Translating (moving) selected entities.
    Translate,
    /// Rotating selected entities.
    Rotate,
    /// Scaling selected entities.
    Scale,
    /// Placing new entities.
    Place,
    /// Playing the simulation (editor paused).
    Play,
}

// ---------------------------------------------------------------------------
// Selection
// ---------------------------------------------------------------------------

/// The current editor selection.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Selection {
    /// Currently selected entity IDs.
    pub entities: Vec<EntityId>,
}

impl Selection {
    /// Create an empty selection.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether nothing is selected.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    /// Number of selected entities.
    #[must_use]
    pub fn count(&self) -> usize {
        self.entities.len()
    }

    /// Select a single entity (clears previous selection).
    pub fn select(&mut self, id: EntityId) {
        self.entities.clear();
        self.entities.push(id);
    }

    /// Add an entity to the selection.
    pub fn add(&mut self, id: EntityId) {
        if !self.entities.contains(&id) {
            self.entities.push(id);
        }
    }

    /// Remove an entity from the selection.
    pub fn remove(&mut self, id: EntityId) {
        self.entities.retain(|e| *e != id);
    }

    /// Toggle an entity in the selection.
    pub fn toggle(&mut self, id: EntityId) {
        if self.entities.contains(&id) {
            self.remove(id);
        } else {
            self.add(id);
        }
    }

    /// Clear the selection.
    pub fn clear(&mut self) {
        self.entities.clear();
    }

    /// Check if an entity is selected.
    #[must_use]
    pub fn contains(&self, id: EntityId) -> bool {
        self.entities.contains(&id)
    }
}

// ---------------------------------------------------------------------------
// EditorCommand
// ---------------------------------------------------------------------------

/// A command that the editor can execute (supports undo/redo).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum EditorCommand {
    /// Select an entity.
    Select {
        /// Entity to select.
        entity_id: EntityId,
    },
    /// Add an entity to the selection, or remove it if it is selected.
    ToggleSelection {
        /// Entity to select or not.
        entity_id: EntityId,
    },
    /// Deselect all.
    DeselectAll,
    /// Move an entity to a new position.
    MoveEntity {
        /// Entity to move.
        entity_id: EntityId,
        /// Previous position. [`SceneEditor`] fills it in.
        from: [f64; 3],
        /// New position.
        to: [f64; 3],
    },
    /// Rotate an entity.
    RotateEntity {
        /// Entity to rotate.
        entity_id: EntityId,
        /// Previous rotation. [`SceneEditor`] fills it in.
        from: [f64; 3],
        /// New rotation.
        to: [f64; 3],
    },
    /// Delete an entity.
    DeleteEntity {
        /// Entity to delete.
        entity_id: EntityId,
    },
    /// Spawn an entity from a template of the scene, and select it.
    SpawnFromTemplate {
        /// Template name.
        template: String,
        /// Spawn position.
        position: [f64; 3],
    },
    /// Replace an entity with a changed copy: its name, kind, tags, properties and so on. The
    /// ID says which one it is.
    UpdateEntity {
        /// The entity as it should be.
        entity: Box<Entity>,
    },
    /// Set the NPC configuration of an entity. `None` for that of its template, if any.
    SetNpc {
        /// Entity to configure.
        entity_id: EntityId,
        /// The configuration.
        npc: Option<SceneNpcConfig>,
    },
    /// Several commands that are undone together. If one fails, none is run.
    Group {
        /// The commands, in order.
        commands: Vec<EditorCommand>,
    },
}

// ---------------------------------------------------------------------------
// EditorState
// ---------------------------------------------------------------------------

/// The top-level editor state: what the user interface shows besides the scene.
///
/// The stacks only list the commands. [`SceneEditor`] has what it takes to undo them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorState {
    /// Current interaction mode.
    pub mode: EditorMode,
    /// Current selection.
    pub selection: Selection,
    /// Undo stack.
    pub undo_stack: Vec<EditorCommand>,
    /// Redo stack.
    pub redo_stack: Vec<EditorCommand>,
    /// Whether the grid is visible.
    pub show_grid: bool,
    /// Grid spacing.
    pub grid_spacing: f64,
    /// Whether snap-to-grid is enabled.
    pub snap_to_grid: bool,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            mode: EditorMode::Select,
            selection: Selection::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            show_grid: true,
            grid_spacing: 1.0,
            snap_to_grid: false,
        }
    }
}

impl EditorState {
    /// Create a new editor state with defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Move a position to the nearest point of the grid, if snapping is on.
    #[must_use]
    pub fn snap(&self, position: [f64; 3]) -> [f64; 3] {
        let spacing = self.grid_spacing;
        if self.snap_to_grid && spacing.is_finite() && spacing > 0.0 {
            position.map(|v| (v / spacing).round() * spacing)
        } else {
            position
        }
    }

    /// Record a command that was executed, pushing it onto the undo stack and clearing redo.
    ///
    /// This does not run it. [`SceneEditor::run`] does both.
    pub fn execute(&mut self, command: EditorCommand) {
        self.redo_stack.clear();
        self.undo_stack.push(command);
    }

    /// Pop the last command from the undo stack (for undo).
    pub fn undo(&mut self) -> Option<EditorCommand> {
        let cmd = self.undo_stack.pop()?;
        self.redo_stack.push(cmd.clone());
        Some(cmd)
    }

    /// Pop the last command from the redo stack (for redo).
    pub fn redo(&mut self) -> Option<EditorCommand> {
        let cmd = self.redo_stack.pop()?;
        self.undo_stack.push(cmd.clone());
        Some(cmd)
    }

    /// Whether undo is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Whether redo is available.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

// ---------------------------------------------------------------------------
// InspectorPanel
// ---------------------------------------------------------------------------

/// Which panel is active in the entity inspector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum InspectorPanel {
    /// Transform (position, rotation, scale).
    Transform,
    /// Properties (key-value pairs).
    Properties,
    /// Tags.
    Tags,
    /// NPC configuration (if applicable).
    Npc,
    /// Script bindings.
    Scripts,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_operations() {
        let mut sel = Selection::new();
        assert!(sel.is_empty());

        let a = EntityId::new();
        let b = EntityId::new();

        sel.add(a);
        assert_eq!(sel.count(), 1);
        assert!(sel.contains(a));

        sel.add(b);
        assert_eq!(sel.count(), 2);

        sel.add(a); // duplicate, should not increase count
        assert_eq!(sel.count(), 2);

        sel.toggle(a);
        assert_eq!(sel.count(), 1);
        assert!(!sel.contains(a));

        sel.select(a); // clears and selects only a
        assert_eq!(sel.count(), 1);
        assert!(sel.contains(a));
        assert!(!sel.contains(b));

        sel.clear();
        assert!(sel.is_empty());
    }

    #[test]
    fn editor_state_undo_redo() {
        let mut state = EditorState::new();
        assert!(!state.can_undo());
        assert!(!state.can_redo());

        let cmd = EditorCommand::Select {
            entity_id: EntityId::new(),
        };
        state.execute(cmd);
        assert!(state.can_undo());
        assert!(!state.can_redo());

        let undone = state.undo().unwrap();
        assert!(matches!(undone, EditorCommand::Select { .. }));
        assert!(!state.can_undo());
        assert!(state.can_redo());

        let redone = state.redo().unwrap();
        assert!(matches!(redone, EditorCommand::Select { .. }));
        assert!(state.can_undo());
        assert!(!state.can_redo());
    }

    #[test]
    fn editor_state_execute_clears_redo() {
        let mut state = EditorState::new();
        state.execute(EditorCommand::DeselectAll);
        state.undo();
        assert!(state.can_redo());

        state.execute(EditorCommand::DeselectAll);
        assert!(!state.can_redo()); // redo cleared
    }

    #[test]
    fn editor_mode_serde_roundtrip() {
        for mode in [
            EditorMode::Select,
            EditorMode::Translate,
            EditorMode::Rotate,
            EditorMode::Scale,
            EditorMode::Place,
            EditorMode::Play,
        ] {
            let json = serde_json::to_string(&mode).unwrap();
            let back: EditorMode = serde_json::from_str(&json).unwrap();
            assert_eq!(mode, back);
        }
    }

    #[test]
    fn editor_command_serde_roundtrip() {
        let commands = vec![
            EditorCommand::DeselectAll,
            EditorCommand::Select {
                entity_id: EntityId::new(),
            },
            EditorCommand::MoveEntity {
                entity_id: EntityId::new(),
                from: [0.0; 3],
                to: [1.0, 2.0, 3.0],
            },
            EditorCommand::DeleteEntity {
                entity_id: EntityId::new(),
            },
            EditorCommand::SpawnFromTemplate {
                template: "npc".into(),
                position: [0.0; 3],
            },
        ];
        for cmd in commands {
            let json = serde_json::to_string(&cmd).unwrap();
            let _back: EditorCommand = serde_json::from_str(&json).unwrap();
        }
    }

    #[test]
    fn editor_state_serde_roundtrip() {
        let mut state = EditorState::new();
        state.execute(EditorCommand::DeselectAll);
        let json = serde_json::to_string(&state).unwrap();
        let back: EditorState = serde_json::from_str(&json).unwrap();
        assert!(back.can_undo());
    }

    #[test]
    fn selection_serde_roundtrip() {
        let mut sel = Selection::new();
        sel.add(EntityId::new());
        let json = serde_json::to_string(&sel).unwrap();
        let back: Selection = serde_json::from_str(&json).unwrap();
        assert_eq!(back.count(), 1);
    }

    #[test]
    fn inspector_panel_serde_roundtrip() {
        for panel in [
            InspectorPanel::Transform,
            InspectorPanel::Properties,
            InspectorPanel::Tags,
            InspectorPanel::Npc,
            InspectorPanel::Scripts,
        ] {
            let json = serde_json::to_string(&panel).unwrap();
            let back: InspectorPanel = serde_json::from_str(&json).unwrap();
            assert_eq!(panel, back);
        }
    }
}
