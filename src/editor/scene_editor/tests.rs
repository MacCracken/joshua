use super::*;
use crate::rng::SimRng;
use crate::simulation::{Simulation, SimulationConfig};
use crate::world::EntityKind;

const SCENE: &str = r#"
name = "Yard"
description = "A yard with a guard"
seed = 7

[[templates]]
name = "guard"
kind = "Npc"
tags = ["armed"]
properties = { armor = 3, rank = "sergeant" }

[templates.npc]
personality_prompt = "You are a guard."

[[templates]]
name = "crate"
kind = "Prop"

[[entities]]
name = "gate"
kind = "Trigger"
position = [1.0, 0.0, 0.0]
tags = ["exit"]

[[entities]]
name = "alice"
kind = "Npc"
template = "guard"
position = [2.0, 0.0, 0.0]
tags = ["night shift"]
properties = { armor = 5 }

[[entities]]
name = "bob"
kind = "Npc"
position = [3.0, 0.0, 0.0]
active = false

[entities.npc]
personality_prompt = "You are Bob."
speed = 1.5
"#;

fn editor() -> SceneEditor {
    SceneEditor::open(&SceneDefinition::from_toml(SCENE).unwrap()).unwrap()
}

fn id(editor: &SceneEditor, name: &str) -> EntityId {
    let found = editor.world().entities().find(|e| e.name == name);
    found.unwrap_or_else(|| panic!("no {name}")).id
}

fn names(editor: &SceneEditor) -> Vec<String> {
    editor.world().entities().map(|e| e.name.clone()).collect()
}

/// Everything that a user would see or save.
fn look(editor: &SceneEditor) -> String {
    let scene = editor.to_scene();
    serde_json::to_string(&(scene, editor.world(), &editor.state().selection)).unwrap()
}

fn move_to(entity_id: EntityId, to: [f64; 3]) -> EditorCommand {
    EditorCommand::MoveEntity {
        entity_id,
        from: [f64::NAN; 3], // is not used
        to,
    }
}

fn spawn(template: &str) -> EditorCommand {
    EditorCommand::SpawnFromTemplate {
        template: template.into(),
        position: [9.0, 0.0, 9.0],
    }
}

#[test]
fn opening_and_saving_changes_nothing() {
    let original = SceneDefinition::from_toml(SCENE).unwrap();
    let editor = SceneEditor::open(&original).unwrap();
    assert_eq!(
        serde_json::to_string(&editor.to_scene()).unwrap(),
        serde_json::to_string(&original).unwrap()
    );
    let toml = editor.to_scene().to_toml().unwrap();
    SceneDefinition::from_toml(&toml)
        .unwrap()
        .validate()
        .unwrap();
}

#[test]
fn commands_change_the_scene_and_are_undone() {
    let mut editor = editor();
    let (gate, alice, bob) = (
        id(&editor, "gate"),
        id(&editor, "alice"),
        id(&editor, "bob"),
    );
    let mut looks = vec![look(&editor)];
    let mut renamed = editor.world().get(gate).unwrap().clone();
    renamed.name = "door".into();
    renamed.tags = vec!["locked".into()];
    let commands = [
        EditorCommand::Select { entity_id: alice },
        EditorCommand::ToggleSelection { entity_id: bob },
        move_to(bob, [4.0, 5.0, 6.0]),
        EditorCommand::RotateEntity {
            entity_id: alice,
            from: [0.0; 3],
            to: [0.0, 1.0, 0.0],
        },
        EditorCommand::UpdateEntity {
            entity: Box::new(renamed),
        },
        EditorCommand::SetNpc {
            entity_id: alice,
            npc: Some(SceneNpcConfig::new("You are asleep.")),
        },
        spawn("crate"),
        EditorCommand::DeleteEntity { entity_id: alice },
        EditorCommand::DeselectAll,
    ];
    let count = commands.len();
    for command in commands {
        editor.run(command).unwrap();
        assert_ne!(looks.last(), Some(&look(&editor)));
        looks.push(look(&editor));
    }
    assert_eq!(names(&editor), ["door", "bob", "crate"]);
    assert_eq!(editor.world().get(bob).unwrap().position, [4.0, 5.0, 6.0]);
    assert!(matches!(
        editor.state().undo_stack[2],
        EditorCommand::MoveEntity {
            from: [3.0, 0.0, 0.0],
            ..
        }
    ));

    for step in (0..count).rev() {
        assert!(editor.undo().is_some());
        assert_eq!(look(&editor), looks[step], "undo {step}");
    }
    assert!(editor.undo().is_none());
    assert_eq!(names(&editor), ["gate", "alice", "bob"]);
    for look_after in &looks[1..] {
        assert!(editor.redo().is_some());
        assert_eq!(&look(&editor), look_after);
    }
    assert!(editor.redo().is_none());
}

#[test]
fn spawned_entity_is_selected_and_has_a_name_of_its_own() {
    let mut editor = editor();
    for _ in 0..3 {
        editor.run(spawn("guard")).unwrap();
    }
    assert_eq!(names(&editor)[3..], ["guard", "guard 2", "guard 3"]);
    let third = id(&editor, "guard 3");
    assert_eq!(editor.state().selection.entities, [third]);
    let entity = editor.world().get(third).unwrap();
    assert_eq!(
        (&entity.kind, entity.position),
        (&EntityKind::Npc, [9.0, 0.0, 9.0])
    );
    assert!(entity.has_tag("armed"));
    assert_eq!(
        editor.npc(third).unwrap().personality_prompt,
        "You are a guard."
    );

    // It is the same entity again after undo and redo.
    editor.undo();
    editor.redo();
    assert_eq!(id(&editor, "guard 3"), third);
}

#[test]
fn deleted_entity_comes_back_to_its_place() {
    let mut editor = editor();
    for name in ["gate", "alice", "bob"] {
        let before = look(&editor);
        let entity_id = id(&editor, name);
        editor
            .run(EditorCommand::DeleteEntity { entity_id })
            .unwrap();
        assert_eq!(names(&editor).len(), 2);
        editor.undo();
        assert_eq!(look(&editor), before);
    }
}

#[test]
fn selection_is_moved_and_deleted_as_one() {
    let mut editor = editor();
    let before = look(&editor);
    editor.move_selection([1.0; 3]).unwrap();
    editor.delete_selection().unwrap();
    assert!(!editor.state().can_undo(), "nothing was selected");

    for name in ["gate", "bob"] {
        let entity_id = id(&editor, name);
        editor
            .run(EditorCommand::ToggleSelection { entity_id })
            .unwrap();
    }
    editor.move_selection([0.0, 0.0, 5.0]).unwrap();
    let positions = editor.world().entities().map(|e| e.position[2]);
    assert_eq!(positions.collect::<Vec<_>>(), [5.0, 0.0, 5.0]);
    editor.delete_selection().unwrap();
    assert_eq!(names(&editor), ["alice"]);
    assert!(editor.state().selection.is_empty());
    for _ in 0..4 {
        editor.undo();
    }
    assert_eq!(look(&editor), before);
}

#[test]
fn failed_commands_change_nothing() {
    let mut editor = editor();
    let gate = id(&editor, "gate");
    editor
        .run(EditorCommand::Select { entity_id: gate })
        .unwrap();
    editor.run(move_to(gate, [8.0; 3])).unwrap();
    editor.undo();
    let before = look(&editor);

    let stranger = EntityId::new();
    let mut slow = SceneNpcConfig::new("");
    slow.speed = -1.0;
    let mut nowhere = editor.world().get(gate).unwrap().clone();
    nowhere.position = [f64::INFINITY; 3];
    let bad = [
        EditorCommand::Select {
            entity_id: stranger,
        },
        EditorCommand::ToggleSelection {
            entity_id: stranger,
        },
        EditorCommand::DeleteEntity {
            entity_id: stranger,
        },
        move_to(stranger, [0.0; 3]),
        move_to(gate, [f64::NAN; 3]),
        EditorCommand::RotateEntity {
            entity_id: gate,
            from: [0.0; 3],
            to: [f64::NAN; 3],
        },
        EditorCommand::UpdateEntity {
            entity: Box::new(Entity::new("new", EntityKind::Prop)),
        },
        EditorCommand::UpdateEntity {
            entity: Box::new(nowhere),
        },
        EditorCommand::SetNpc {
            entity_id: gate,
            npc: Some(slow),
        },
        spawn("dragon"),
        EditorCommand::SpawnFromTemplate {
            template: "crate".into(),
            position: [f64::NAN; 3],
        },
    ];
    for command in bad {
        assert!(editor.run(command.clone()).is_err(), "{command:?}");
        assert_eq!(look(&editor), before);
        // As the last one of a group, it takes the others with it.
        let commands = vec![
            EditorCommand::DeleteEntity { entity_id: gate },
            spawn("guard"),
            command,
        ];
        assert!(editor.run(EditorCommand::Group { commands }).is_err());
        assert_eq!(look(&editor), before);
    }
    assert!(editor.redo().is_some(), "redo is still there");
}

#[test]
fn positions_snap_to_the_grid() {
    let mut editor = editor();
    let gate = id(&editor, "gate");
    let place = |editor: &mut SceneEditor| {
        editor.run(move_to(gate, [1.3, -0.2, 7.6])).unwrap();
        editor.world().get(gate).unwrap().position
    };
    assert_eq!(place(&mut editor), [1.3, -0.2, 7.6]);
    editor.set_grid(true, 0.5, true);
    assert_eq!(place(&mut editor), [1.5, 0.0, 7.5]);
    for spacing in [0.0, -1.0, f64::NAN] {
        editor.set_grid(true, spacing, true);
        assert_eq!(place(&mut editor), [1.3, -0.2, 7.6]);
    }
}

#[test]
fn templates_are_kept_as_long_as_they_fit() {
    let mut editor = editor();
    let alice = id(&editor, "alice");
    let update = |editor: &mut SceneEditor, change: &dyn Fn(&mut Entity)| {
        let mut entity = editor.world().get(alice).unwrap().clone();
        change(&mut entity);
        let entity = Box::new(entity);
        editor.run(EditorCommand::UpdateEntity { entity }).unwrap();
        let scene = editor.to_scene();
        // Whatever it is written as, it has to be the same entity when it is loaded.
        let (loaded, npc) = scene.resolve(&scene.entities[1]).unwrap();
        let entity = editor.world().get(alice).unwrap();
        assert_eq!(loaded.tags, entity.tags);
        assert_eq!(loaded.properties, entity.properties);
        assert_eq!(loaded.kind, entity.kind);
        assert_eq!(npc.unwrap().0.personality_prompt, "You are a guard.");
        scene.entities[1].clone()
    };

    let own = update(&mut editor, &|e| {
        e.tags.push("tired".into());
        e.properties.insert("armor".into(), 3.into()); // as in the template
        e.properties.insert("mood".into(), "bad".into());
    });
    assert_eq!(own.template.as_deref(), Some("guard"));
    assert_eq!(own.tags, ["night shift", "tired"]);
    assert_eq!(own.properties.len(), 1);

    let changes: [fn(&mut Entity); 3] = [
        |e| drop(e.tags.remove(0)),
        |e| drop(e.properties.remove("rank")),
        |e| e.kind = EntityKind::Player,
    ];
    for change in changes {
        let own = update(&mut editor, &change);
        assert_eq!(own.template, None);
        editor.undo();
    }
}

#[test]
fn it_knows_whether_there_is_something_to_save() {
    let mut editor = editor();
    assert!(!editor.is_modified());
    editor.run(spawn("crate")).unwrap();
    assert!(editor.is_modified());
    editor.undo();
    assert!(!editor.is_modified());
    editor.redo();
    editor.mark_saved();
    assert!(!editor.is_modified());
    editor.undo();
    assert!(editor.is_modified());
    // There is no way back to the saved scene from here.
    editor.run(spawn("guard")).unwrap();
    assert!(editor.is_modified());

    editor.mark_saved();
    editor
        .add_template(EntityTemplate::new("lamp", EntityKind::Prop))
        .unwrap();
    assert!(editor.is_modified());
    editor.run(spawn("lamp")).unwrap();
    assert!(
        editor
            .add_template(EntityTemplate::new("lamp", EntityKind::Npc))
            .is_err()
    );
    assert_eq!(editor.templates().len(), 3);
}

#[test]
fn history_has_an_end() {
    let mut editor = editor();
    let gate = id(&editor, "gate");
    for i in 0..MAX_UNDO + 10 {
        editor.run(move_to(gate, [i as f64, 0.0, 0.0])).unwrap();
    }
    let mut count = 0;
    while editor.undo().is_some() {
        count += 1;
    }
    assert_eq!(count, MAX_UNDO);
    assert_eq!(editor.world().get(gate).unwrap().position[0], 9.0);
    assert!(!editor.state().can_undo());
    assert!(editor.is_modified());
}

#[test]
fn edited_scene_runs_in_a_simulation() {
    let mut editor = editor();
    editor.run(spawn("guard")).unwrap();
    let mut sim = Simulation::new(SimulationConfig::new()).unwrap();
    let npcs = sim.load_scene(&editor.to_scene()).unwrap();
    assert_eq!((sim.world().entity_count(), npcs.len()), (4, 3));
    assert_eq!(npcs[1].config.speed, 1.5);
}

/// Any commands in any order: undoing all leads back to the start, redoing all to the end, and
/// a saved editor is the same.
#[test]
fn random_edits_can_be_undone() {
    for seed in 0..40 {
        let mut rng = SimRng::new(seed, 0);
        let mut editor = editor();
        let start = look(&editor);
        for _ in 0..60 {
            let ids: Vec<_> = editor.world().entities().map(|e| e.id).collect();
            let mut pick = || {
                let n = rng.next_u32() as usize;
                ids.get(n % (ids.len() + 1)).copied().unwrap_or_default()
            };
            let (a, b) = (pick(), pick());
            let place = [f64::from(rng.next_u32() % 100), 0.0, 1.0];
            let command = |kind: u32| match kind {
                0 => EditorCommand::Select { entity_id: a },
                1 => EditorCommand::ToggleSelection { entity_id: a },
                2 | 3 => move_to(a, place),
                4 | 5 => spawn("guard"),
                6 | 7 => EditorCommand::DeleteEntity { entity_id: a },
                _ => EditorCommand::SetNpc {
                    entity_id: b,
                    npc: Some(SceneNpcConfig::new("x")),
                },
            };
            let kind = rng.next_u32();
            // Some of them fail, and that is fine.
            let result = match kind % 12 {
                9 => editor.run(EditorCommand::Group {
                    commands: vec![command(kind / 12 % 9), command(kind / 128 % 9)],
                }),
                10 | 11 => {
                    let undo = kind % 12 == 10;
                    let _ = if undo { editor.undo() } else { editor.redo() };
                    Ok(())
                }
                kind => editor.run(command(kind)),
            };
            drop(result);
            editor.to_scene().validate().unwrap();
        }
        let json = serde_json::to_string(&editor).unwrap();
        let mut editor: SceneEditor = serde_json::from_str(&json).unwrap();
        while editor.redo().is_some() {}
        let end = look(&editor);
        while editor.undo().is_some() {}
        assert_eq!(look(&editor), start, "seed {seed}");
        while editor.redo().is_some() {}
        assert_eq!(look(&editor), end, "seed {seed}");
    }
}
