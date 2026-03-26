//! Engine bridge — integration with the kiran game engine.
//!
//! Provides types and traits for bridging joshua's game manager layer with
//! kiran's ECS, rendering, and input systems. The `engine` feature enables
//! the concrete kiran integration.

use serde::{Deserialize, Serialize};

use crate::world::EntityId;

// ---------------------------------------------------------------------------
// EngineConfig
// ---------------------------------------------------------------------------

/// Configuration for the engine bridge.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EngineConfig {
    /// Window title (ignored in headless mode).
    pub window_title: String,
    /// Window width in pixels.
    pub window_width: u32,
    /// Window height in pixels.
    pub window_height: u32,
    /// Target render FPS (0 = unlimited).
    pub target_fps: u32,
    /// Whether to enable vsync.
    pub vsync: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            window_title: "Joshua".into(),
            window_width: 1280,
            window_height: 720,
            target_fps: 60,
            vsync: true,
        }
    }
}

// ---------------------------------------------------------------------------
// RenderHint
// ---------------------------------------------------------------------------

/// Hints for how an entity should be rendered by the engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub enum RenderHint {
    /// Render as a 3D mesh.
    Mesh {
        /// Asset path for the mesh.
        asset: String,
    },
    /// Render as a 2D sprite.
    Sprite {
        /// Asset path for the sprite.
        asset: String,
    },
    /// Render as a primitive shape.
    Primitive {
        /// Shape kind (cube, sphere, capsule, etc.).
        shape: String,
        /// Color as [r, g, b, a] in 0.0–1.0 range.
        color: [f32; 4],
    },
    /// Invisible (no rendering).
    Hidden,
}

// ---------------------------------------------------------------------------
// EngineEntityMapping
// ---------------------------------------------------------------------------

/// Maps a joshua entity to its kiran engine counterpart.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EngineEntityMapping {
    /// Joshua entity ID.
    pub joshua_id: EntityId,
    /// Kiran entity index (opaque to joshua).
    pub engine_entity: u64,
    /// Render hint for this entity.
    pub render_hint: Option<RenderHint>,
}

// ---------------------------------------------------------------------------
// EngineBridge trait
// ---------------------------------------------------------------------------

/// Trait for bridging joshua's world to a game engine.
///
/// Implementors translate between joshua's entity model and the engine's
/// native representation (ECS components, render objects, etc.).
pub trait EngineBridge {
    /// Sync a joshua entity to the engine (create or update).
    fn sync_entity(
        &mut self,
        entity: &crate::world::Entity,
        render_hint: Option<&RenderHint>,
    ) -> crate::error::Result<()>;

    /// Remove an entity from the engine.
    fn remove_entity(&mut self, entity_id: EntityId) -> crate::error::Result<()>;

    /// Process one frame of engine work (render, input, audio).
    fn process_frame(&mut self) -> crate::error::Result<()>;

    /// Whether the engine window has been closed / quit requested.
    fn should_quit(&self) -> bool;
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_config_serde_roundtrip() {
        let cfg = EngineConfig::default();
        let json = serde_json::to_string(&cfg).unwrap();
        let back: EngineConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.window_width, 1280);
        assert!(back.vsync);
    }

    #[test]
    fn render_hint_serde_roundtrip() {
        let hints = vec![
            RenderHint::Mesh {
                asset: "model.glb".into(),
            },
            RenderHint::Sprite {
                asset: "sprite.png".into(),
            },
            RenderHint::Primitive {
                shape: "cube".into(),
                color: [1.0, 0.0, 0.0, 1.0],
            },
            RenderHint::Hidden,
        ];
        for hint in hints {
            let json = serde_json::to_string(&hint).unwrap();
            let _back: RenderHint = serde_json::from_str(&json).unwrap();
        }
    }

    #[test]
    fn engine_entity_mapping_serde_roundtrip() {
        let mapping = EngineEntityMapping {
            joshua_id: EntityId::new(),
            engine_entity: 42,
            render_hint: Some(RenderHint::Hidden),
        };
        let json = serde_json::to_string(&mapping).unwrap();
        let back: EngineEntityMapping = serde_json::from_str(&json).unwrap();
        assert_eq!(back.engine_entity, 42);
    }
}
