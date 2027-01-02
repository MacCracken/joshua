# The ledger of the port

> Written by `scripts/ledger.py`, which says how it works. The gate checks it with `--check`. Every test, public item and bench of 0.2.0 gets
> a counterpart, or a reason why not. Each is due when the plan ticks its phase. The right values of what computes a number come from the
> [oracle](../guides/oracle.md), by the reference that is named here.

| Phase | Tests | Public items | Benches |
|---|---:|---:|---:|
| 1.1, done | 11 of 11 | 20 of 20 |  |
| 1.2, done | 4 of 4 | 3 of 3 |  |
| 2.1, done | 31 of 31 | 34 of 34 | 8 of 8 |
| 3.1, done | 37 of 37 | 54 of 54 | 2 of 2 |
| 3.2, done | 20 of 20 | 38 of 38 | 1 of 1 |
| 4.1, done | 30 of 30 | 42 of 42 | 2 of 2 |
| 4.2, done | 21 of 21 | 23 of 23 | 1 of 1 |
| 4.3 | 0 of 1 | 0 of 1 |  |
| 5.1, done | 22 of 22 | 46 of 46 | 1 of 1 |
| 6.1, done | 12 of 12 | 11 of 11 |  |
| 6.2, done | 20 of 20 | 12 of 12 |  |
| 6.3, done | 15 of 15 | 25 of 25 |  |
| 7.1 | 0 of 24 | 0 of 33 | 0 of 1 |
| 7.2 | 0 of 24 | 0 of 40 |  |
| 8.1 | 0 of 19 | 0 of 40 | 0 of 1 |
| 8.2 | 0 of 4 | 0 of 1 |  |
| 8.3 | 0 of 12 | 0 of 23 |  |
| 8.4 | 0 of 5 | 0 of 13 |  |
| 9.1 | 0 of 27 | 0 of 59 |  |
| 9.2 | 0 of 7 | 0 of 24 | 0 of 1 |
| 10.1 | 0 of 1 |  |  |
| **All** | 223 of 347 | 308 of 542 | 15 of 18 |

## Not carried

- Deprecated in 0.2.0: `act` does what it was meant to do (0002, row 12): `src/creature.rs`: `CreatureState::instinct_action`, `src/creature.rs`: `creature_instinct_action`
- Files of the Rust versions are not promised to load (D12, and 0002, row 9): `src/world.rs`: `world_reads_the_format_of_0_1_0`, `src/simulation.rs`: `simulation_reads_the_format_of_0_1_0`
- Video comes after 1.0.0 (D1). It gets phases of its own then: `benches/integrations.rs`: `video_frame_720p`
- Video comes after 1.0.0 (D1). It gets phases of its own then: the 44 tests and items of `src/media.rs` and `src/media/`

## Tests

| File | Name | Phase | Ported by |
|---|---|---|---|
| `src/audit.rs` | `genuine_recording_is_accepted` | 9.2 |  |
| `src/audit.rs` | `changes_to_the_recording_are_located` | 9.2 |  |
| `src/audit.rs` | `changes_to_the_trail_are_noticed` | 9.2 |  |
| `src/audit.rs` | `signature_covers_the_whole_trail` | 9.2 |  |
| `src/audit.rs` | `other_events_can_be_tracked` | 9.2 |  |
| `src/audit.rs` | `loaded_unfinished_trail_cannot_be_continued` | 9.2 |  |
| `src/audit.rs` | `doc 7` | 9.2 |  |
| `src/blocking.rs` | `blocks_inside_and_outside_of_a_runtime` | 8.3 |  |
| `src/creature.rs` | `creature_state_defaults` | 6.2 | `tests/creatures/creatures.tcyr:6` |
| `src/creature.rs` | `creature_set_get_drive` | 6.2 | `tests/creatures/creatures.tcyr:7` |
| `src/creature.rs` | `creature_dominant_instinct` | 6.2 | `tests/creatures/creatures.tcyr:8` |
| `src/creature.rs` | `creature_instinct_action` | 6.2 | not carried |
| `src/creature.rs` | `creature_state_serde_roundtrip` | 6.2 | `tests/creatures/saved.tcyr:43` |
| `src/creature.rs` | `creature_tick_drives_increase` | 6.2 | `tests/creatures/creatures.tcyr:33` |
| `src/creature.rs` | `doc 9` | 6.2 | `tests/creatures/creatures.tcyr:250` |
| `src/editor.rs` | `selection_operations` | 5.1 | `tests/editor.tcyr:44` |
| `src/editor.rs` | `editor_state_undo_redo` | 5.1 | `tests/editor.tcyr:81` |
| `src/editor.rs` | `editor_state_execute_clears_redo` | 5.1 | `tests/editor.tcyr:81` |
| `src/editor.rs` | `editor_mode_serde_roundtrip` | 5.1 | `tests/editor.tcyr:116` |
| `src/editor.rs` | `editor_command_serde_roundtrip` | 5.1 | `tests/editor.tcyr:153` |
| `src/editor.rs` | `editor_state_serde_roundtrip` | 5.1 | `tests/editor.tcyr:211` |
| `src/editor.rs` | `selection_serde_roundtrip` | 5.1 | `tests/editor.tcyr:211` |
| `src/editor.rs` | `inspector_panel_serde_roundtrip` | 5.1 | `tests/editor.tcyr:116` |
| `src/editor.rs` | `doc 7` | 5.1 | `tests/scene_editor.tcyr:191` |
| `src/editor/scene_editor/tests.rs` | `opening_and_saving_changes_nothing` | 5.1 | `tests/scene_editor.tcyr:208` |
| `src/editor/scene_editor/tests.rs` | `commands_change_the_scene_and_are_undone` | 5.1 | `tests/scene_editor.tcyr:245` |
| `src/editor/scene_editor/tests.rs` | `spawned_entity_is_selected_and_has_a_name_of_its_own` | 5.1 | `tests/scene_editor.tcyr:292` |
| `src/editor/scene_editor/tests.rs` | `deleted_entity_comes_back_to_its_place` | 5.1 | `tests/scene_editor.tcyr:335` |
| `src/editor/scene_editor/tests.rs` | `selection_is_moved_and_deleted_as_one` | 5.1 | `tests/scene_editor.tcyr:372` |
| `src/editor/scene_editor/tests.rs` | `failed_commands_change_nothing` | 5.1 | `tests/scene_editor.tcyr:422` |
| `src/editor/scene_editor/tests.rs` | `positions_snap_to_the_grid` | 5.1 | `tests/scene_editor.tcyr:473` |
| `src/editor/scene_editor/tests.rs` | `templates_are_kept_as_long_as_they_fit` | 5.1 | `tests/scene_editor.tcyr:560` |
| `src/editor/scene_editor/tests.rs` | `it_knows_whether_there_is_something_to_save` | 5.1 | `tests/scene_editor.tcyr:592` |
| `src/editor/scene_editor/tests.rs` | `history_has_an_end` | 5.1 | `tests/scene_editor.tcyr:648` |
| `src/editor/scene_editor/tests.rs` | `edited_scene_runs_in_a_simulation` | 5.1 | `tests/scene_editor.tcyr:672` |
| `src/editor/scene_editor/tests.rs` | `random_edits_can_be_undone` | 5.1 | `tests/scene_editor.tcyr:732` |
| `src/engine.rs` | `engine_config_serde_roundtrip` | 7.2 |  |
| `src/engine.rs` | `render_hint_serde_roundtrip` | 7.2 |  |
| `src/engine.rs` | `engine_entity_mapping_serde_roundtrip` | 7.2 |  |
| `src/engine.rs` | `entity_map_bidirectional` | 7.2 |  |
| `src/engine.rs` | `kiran_bridge_spawn_and_sync` | 7.2 |  |
| `src/engine.rs` | `kiran_bridge_update_existing` | 7.2 |  |
| `src/engine.rs` | `kiran_bridge_remove` | 7.2 |  |
| `src/engine.rs` | `kiran_bridge_sync_world` | 7.2 |  |
| `src/engine.rs` | `kiran_bridge_sync_positions_to_joshua` | 7.2 |  |
| `src/engine.rs` | `kiran_bridge_process_frame` | 7.2 |  |
| `src/engine.rs` | `kiran_bridge_should_quit` | 7.2 |  |
| `src/engine.rs` | `scene_conversion_roundtrip` | 7.2 |  |
| `src/engine.rs` | `joshua_system_creation` | 7.2 |  |
| `src/engine.rs` | `joshua_system_install_and_run` | 7.2 |  |
| `src/engine.rs` | `rotation_is_only_pushed_when_it_changes` | 7.2 |  |
| `src/engine.rs` | `system_removes_despawned_and_ignores_nan` | 7.2 |  |
| `src/engine.rs` | `own_tags_can_override_the_kind_of_a_prefab` | 7.2 |  |
| `src/error.rs` | `error_display` | 1.1 | `tests/errors.tcyr:11` |
| `src/error.rs` | `error_from_io` | 1.1 | `tests/errors.tcyr:49` |
| `src/lib.rs` | `doc 40` | 4.2 | `tests/scene.tcyr:778` |
| `src/logging.rs` | `second_init_does_not_panic` | 1.1 | `tests/logging/level.tcyr:53` |
| `src/multiplayer.rs` | `session_id_serde_roundtrip` | 9.1 |  |
| `src/multiplayer.rs` | `player_id_serde_roundtrip` | 9.1 |  |
| `src/multiplayer.rs` | `player_info_serde_roundtrip` | 9.1 |  |
| `src/multiplayer.rs` | `session_config_serde_roundtrip` | 9.1 |  |
| `src/multiplayer.rs` | `session_state_serde_roundtrip` | 9.1 |  |
| `src/multiplayer.rs` | `net_message_serde_roundtrip` | 9.1 |  |
| `src/multiplayer.rs` | `session_lifecycle` | 9.1 |  |
| `src/multiplayer.rs` | `session_full_rejects_player` | 9.1 |  |
| `src/multiplayer.rs` | `session_serde_roundtrip` | 9.1 |  |
| `src/multiplayer.rs` | `joining_needs_the_password` | 9.1 |  |
| `src/multiplayer.rs` | `joining_as_the_host_is_an_error` | 9.1 |  |
| `src/multiplayer.rs` | `ended_session_takes_no_players` | 9.1 |  |
| `src/multiplayer.rs` | `password_is_saved_but_not_sent` | 9.1 |  |
| `src/multiplayer/net.rs` | `doc 150` | 9.1 |  |
| `src/multiplayer/net/tests.rs` | `players_join_talk_and_leave` | 9.1 |  |
| `src/multiplayer/net/tests.rs` | `password_and_places_are_checked` | 9.1 |  |
| `src/multiplayer/net/tests.rs` | `world_is_synchronized` | 9.1 |  |
| `src/multiplayer/net/tests.rs` | `messages_to_one_player_reach_only_that_one` | 9.1 |  |
| `src/multiplayer/net/tests.rs` | `players_cannot_speak_for_others` | 9.1 |  |
| `src/multiplayer/net/tests.rs` | `garbage_and_floods_end_the_connection` | 9.1 |  |
| `src/multiplayer/net/tests.rs` | `other_protocol_versions_are_told_so` | 9.1 |  |
| `src/multiplayer/net/tests.rs` | `silent_players_are_removed` | 9.1 |  |
| `src/multiplayer/net/tests.rs` | `kicked_player_is_out` | 9.1 |  |
| `src/multiplayer/net/tests.rs` | `unusable_messages_and_settings_are_refused` | 9.1 |  |
| `src/navigation.rs` | `nav_path_lifecycle` | 6.3 | `tests/navigation/navigation.tcyr:6` |
| `src/navigation.rs` | `nav_path_serde_roundtrip` | 6.3 | `tests/navigation/saved.tcyr:30` |
| `src/navigation.rs` | `path_target_serde_roundtrip` | 6.3 | `tests/navigation/saved.tcyr:85` |
| `src/navigation.rs` | `navigator_world_grid_conversion` | 6.3 | `tests/navigation/navigation.tcyr:97` |
| `src/navigation.rs` | `navigator_find_path` | 6.3 | `tests/navigation/navigation.tcyr:127` |
| `src/navigation.rs` | `navigator_blocked_path_errors` | 6.3 | `tests/navigation/navigation.tcyr:164` |
| `src/navigation.rs` | `navigator_find_path_for_npc` | 6.3 | `tests/navigation/navigation.tcyr:255` |
| `src/navigation.rs` | `navigator_step_path` | 6.3 | `tests/navigation/navigation.tcyr:45` |
| `src/navigation.rs` | `navigator_next_move` | 6.3 | `tests/navigation/navigation.tcyr:44` |
| `src/navigation.rs` | `navigator_rejects_unusable_arguments` | 6.3 | `tests/navigation/navigation.tcyr:218` |
| `src/navigation.rs` | `navigator_serde_roundtrip` | 6.3 | `tests/navigation/saved.tcyr:102` |
| `src/npc.rs` | `npc_id_display` | 1.1 | `tests/ids.tcyr:8` |
| `src/npc.rs` | `npc_id_serde_roundtrip` | 1.2 | `tests/ids.tcyr:123` |
| `src/npc.rs` | `npc_config_serde_roundtrip` | 4.1 | `tests/npc.tcyr:81` |
| `src/npc.rs` | `npc_action_serde_roundtrip` | 3.1 | `tests/simulation.tcyr:442` |
| `src/npc.rs` | `npc_action_move_to` | 3.1 | `tests/simulation.tcyr:442` |
| `src/npc.rs` | `memory_push_and_evict` | 4.1 | `tests/npc.tcyr:132` |
| `src/npc.rs` | `memory_recent` | 4.1 | `tests/npc.tcyr:132` |
| `src/npc.rs` | `memory_serde_roundtrip` | 4.1 | `tests/npc.tcyr:172` |
| `src/npc.rs` | `perception_serde_roundtrip` | 4.1 | `tests/npc.tcyr:211` |
| `src/npc.rs` | `npc_perceive_in_world` | 4.1 | `tests/npc.tcyr:211` |
| `src/npc.rs` | `npc_perceive_excludes_self` | 4.1 | `tests/npc.tcyr:211` |
| `src/npc.rs` | `npc_scripted_strategy` | 4.1 | `tests/npc.tcyr:321` |
| `src/npc.rs` | `npc_tick_updates_memory` | 4.1 | `tests/npc.tcyr:269` |
| `src/npc.rs` | `npc_serde_roundtrip` | 4.1 | `tests/npc.tcyr:428` |
| `src/npc.rs` | `reasoning_strategy_serde_roundtrip` | 4.1 | `tests/npc.tcyr:383` |
| `src/npc.rs` | `memory_entry_serde_roundtrip` | 4.1 | `tests/npc.tcyr:172` |
| `src/npc.rs` | `failed_tick_changes_nothing` | 4.1 | `tests/npc.tcyr:212` |
| `src/npc.rs` | `highest_priority_wins` | 4.1 | `tests/npc.tcyr:321` |
| `src/npc.rs` | `npc_and_entity_ids_of_a_seed_differ` | 1.1 | `tests/ids.tcyr:68` |
| `src/npc.rs` | `npc_has_emotional_state` | 6.1 | `tests/feelings/feelings.tcyr:6` |
| `src/npc.rs` | `npc_stimulate_and_classify` | 6.1 | `tests/feelings/feelings.tcyr:21` |
| `src/npc.rs` | `npc_apply_mood_trigger` | 6.1 | `tests/feelings/feelings.tcyr:52` |
| `src/npc.rs` | `npc_relationships` | 6.1 | `tests/feelings/feelings.tcyr:372` |
| `src/npc.rs` | `npc_emotional_baseline` | 6.1 | `tests/feelings/feelings.tcyr:68` |
| `src/npc.rs` | `npc_tick_with_emotions` | 6.1 | `tests/feelings/feelings.tcyr:276` |
| `src/npc.rs` | `mood_contagion_between_npcs` | 6.1 | `tests/feelings/contagion.tcyr:19` |
| `src/npc.rs` | `emotions_fade_at_the_pace_of_the_simulation` | 6.1 | `tests/feelings/feelings.tcyr:113` |
| `src/npc.rs` | `emotions_fade_after_a_reset_and_in_old_saves` | 6.1 | `tests/feelings/feelings.tcyr:165` |
| `src/npc.rs` | `extreme_ticks_do_not_break_the_mood` | 6.1 | `tests/feelings/feelings.tcyr:179` |
| `src/npc/ai.rs` | `doc 166` | 8.3 |  |
| `src/npc/ai/tests.rs` | `model_is_told_who_and_where_the_npc_is` | 8.3 |  |
| `src/npc/ai/tests.rs` | `each_npc_gets_its_own_decision` | 8.3 |  |
| `src/npc/ai/tests.rs` | `update_does_not_wait_and_does_not_ask_too_often` | 8.3 |  |
| `src/npc/ai/tests.rs` | `only_ai_driven_npcs_are_asked` | 8.3 |  |
| `src/npc/ai/tests.rs` | `answers_are_checked` | 8.3 |  |
| `src/npc/ai/tests.rs` | `unusable_answers_and_silence_are_reported` | 8.3 |  |
| `src/npc/ai/tests.rs` | `long_texts_do_not_break_the_prompt` | 8.3 |  |
| `src/npc/ai/tests.rs` | `npcs_discuss_and_remember` | 8.3 |  |
| `src/npc/ai/tests.rs` | `decisions_can_be_replayed` | 8.3 |  |
| `src/npc/ai/tests.rs` | `guard_keeps_injections_from_the_model_and_npcs_to_the_policy` | 8.3 |  |
| `src/physics.rs` | `body_type_serde_roundtrip` | 7.1 |  |
| `src/physics.rs` | `collider_shape_serde_roundtrip` | 7.1 |  |
| `src/physics.rs` | `physics_material_serde_roundtrip` | 7.1 |  |
| `src/physics.rs` | `rigid_body_desc_serde_roundtrip` | 7.1 |  |
| `src/physics.rs` | `physics_event_serde_roundtrip` | 7.1 |  |
| `src/physics.rs` | `physics_config_serde_roundtrip` | 7.1 |  |
| `src/physics.rs` | `new_body_is_at_rest` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `ball_falls_lands_and_rests` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `free_fall_follows_gravity` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `gravity_can_be_off` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `impulses_and_forces_move_bodies` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `moving_an_entity_moves_its_body` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `kinematic_body_carries_its_velocity` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `removing_the_floor_ends_contact_and_wakes_the_ball` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `bouncing_starts_and_ends_contact_in_turn` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `all_shapes_land_on_the_floor` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `turned_box_collides_as_it_is_turned` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `turning_an_entity_turns_its_body` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `euler_angles_survive_the_conversion` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `rays_find_entities` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `unusable_bodies_are_refused` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `time_is_split_into_steps` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `physics_is_deterministic` | 7.1 |  |
| `src/physics/impetus_bridge/tests.rs` | `simulation_steps_physics_and_reports_it` | 7.1 |  |
| `src/replay.rs` | `input_entry_serde_roundtrip` | 3.2 | `tests/replay.tcyr:237` |
| `src/replay.rs` | `frame_record_serde_roundtrip` | 3.2 | `tests/replay.tcyr:237` |
| `src/replay.rs` | `replay_header_serde_roundtrip` | 3.2 | `tests/replay.tcyr:237` |
| `src/replay.rs` | `recorder_finish_without_snapshot_errors` | 3.2 | `tests/replay.tcyr:85` |
| `src/replay.rs` | `recorder_produces_recording` | 3.2 | `tests/replay.tcyr:85` |
| `src/replay.rs` | `recording_frame_at` | 3.2 | `tests/replay.tcyr:85` |
| `src/replay.rs` | `recording_serde_roundtrip` | 3.2 | `tests/replay.tcyr:238` |
| `src/replay.rs` | `player_playback` | 3.2 | `tests/replay.tcyr:197` |
| `src/replay.rs` | `player_peek` | 3.2 | `tests/replay.tcyr:197` |
| `src/replay.rs` | `player_seek` | 3.2 | `tests/replay.tcyr:197` |
| `src/replay.rs` | `player_rewind` | 3.2 | `tests/replay.tcyr:197` |
| `src/replay.rs` | `player_serde_roundtrip` | 3.2 | `tests/replay.tcyr:238` |
| `src/replay.rs` | `recorder_serde_roundtrip` | 3.2 | `tests/replay.tcyr:238` |
| `src/replay.rs` | `recording_with_gaps` | 3.2 | `tests/replay.tcyr:152` |
| `src/replay.rs` | `empty_recording_is_finished` | 3.2 | `tests/replay.tcyr:197` |
| `src/replay.rs` | `broken_recordings_are_not_loaded` | 3.2 | `tests/replay.tcyr:329` |
| `src/replay.rs` | `frame_from_a_tick_result` | 3.2 | `tests/replay.tcyr:471` |
| `src/rng.rs` | `same_numbers_as_hisab` | 1.1 | `tests/rng.tcyr:25` |
| `src/rng.rs` | `next_f32_stays_below_one` | 1.1 | `tests/rng.tcyr:96` |
| `src/rng.rs` | `serde_roundtrip_keeps_the_position` | 1.2 | `tests/rng.tcyr:69` |
| `src/scene.rs` | `scene_entity_serde_roundtrip` | 4.2 | `tests/scene.tcyr:451` |
| `src/scene.rs` | `entity_template_serde_roundtrip` | 4.2 | `tests/scene.tcyr:451` |
| `src/scene.rs` | `scene_definition_from_toml` | 4.2 | `tests/scene.tcyr:139` |
| `src/scene.rs` | `scene_definition_to_toml_roundtrip` | 4.3 |  |
| `src/scene.rs` | `scene_spawn_into_world` | 4.2 | `tests/scene.tcyr:572` |
| `src/scene.rs` | `scene_spawn_with_template` | 4.2 | `tests/scene.tcyr:606` |
| `src/scene.rs` | `scene_spawn_missing_template_errors` | 4.2 | `tests/scene.tcyr:516` |
| `src/scene.rs` | `scene_invalid_toml_errors` | 4.2 | `tests/scene.tcyr:202` |
| `src/scene.rs` | `scene_definition_serde_roundtrip` | 4.2 | `tests/scene.tcyr:427` |
| `src/scene.rs` | `scene_npc_config_serde_roundtrip` | 4.2 | `tests/scene.tcyr:451` |
| `src/scene.rs` | `spawn_npcs_keeps_the_strategy` | 4.2 | `tests/scene.tcyr:649` |
| `src/scene.rs` | `validate_finds_mistakes` | 4.2 | `tests/scene.tcyr:516` |
| `src/scene.rs` | `properties_of_the_entity_win` | 4.2 | `tests/scene.tcyr:606` |
| `src/script.rs` | `script_id_display` | 8.1 |  |
| `src/script.rs` | `script_id_serde_roundtrip` | 8.1 |  |
| `src/script.rs` | `script_config_serde_roundtrip` | 8.1 |  |
| `src/script.rs` | `script_event_serde_roundtrip` | 8.1 |  |
| `src/script.rs` | `script_state_serde_roundtrip` | 8.1 |  |
| `src/script.rs` | `script_registry_lifecycle` | 8.1 |  |
| `src/script.rs` | `script_registry_serde_roundtrip` | 8.1 |  |
| `src/script.rs` | `script_handle_serde_roundtrip` | 8.1 |  |
| `src/script.rs` | `script_language_serde_roundtrip` | 8.1 |  |
| `src/script/runner.rs` | `doc 84` | 8.1 |  |
| `src/script/runner/tests.rs` | `script_gets_the_call_and_answers` | 8.1 |  |
| `src/script/runner/tests.rs` | `script_cannot_reach_the_system` | 8.2 |  |
| `src/script/runner/tests.rs` | `script_does_not_see_the_environment_of_the_game` | 8.2 |  |
| `src/script/runner/tests.rs` | `failing_script_is_not_run_again` | 8.1 |  |
| `src/script/runner/tests.rs` | `slow_script_is_stopped` | 8.1 |  |
| `src/script/runner/tests.rs` | `nothing_outlives_a_script` | 8.2 |  |
| `src/script/runner/tests.rs` | `only_scripts_in_the_directory_are_run` | 8.1 |  |
| `src/script/runner/tests.rs` | `changed_script_needs_hot_reload` | 8.1 |  |
| `src/script/runner/tests.rs` | `large_calls_are_refused` | 8.1 |  |
| `src/script/runner/tests.rs` | `memory_limit_is_exact` | 8.1 |  |
| `src/script/runner/tests.rs` | `lua_script_runs_within_its_memory` | 8.2 |  |
| `src/script/runner/tests.rs` | `wasm_module_runs_within_its_memory` | 8.1 |  |
| `src/security.rs` | `policy_is_enforced` | 8.4 |  |
| `src/security.rs` | `ordinary_speech_is_allowed_and_injections_are_not` | 8.4 |  |
| `src/security.rs` | `rate_is_limited` | 8.4 |  |
| `src/security.rs` | `answers_are_logged` | 8.4 |  |
| `src/security.rs` | `doc 8` | 8.4 |  |
| `src/simulation.rs` | `default_config` | 3.1 | `tests/simulation.tcyr:77` |
| `src/simulation.rs` | `config_validate_ok` | 3.1 | `tests/simulation.tcyr:77` |
| `src/simulation.rs` | `config_validate_zero_tick_rate` | 3.1 | `tests/simulation.tcyr:77` |
| `src/simulation.rs` | `config_validate_bad_time_scale` | 3.1 | `tests/simulation.tcyr:78` |
| `src/simulation.rs` | `config_dt` | 3.1 | `tests/simulation.tcyr:78` |
| `src/simulation.rs` | `config_serde_roundtrip` | 3.1 | `tests/simulation.tcyr:78` |
| `src/simulation.rs` | `state_serde_roundtrip` | 3.1 | `tests/simulation.tcyr:133` |
| `src/simulation.rs` | `metrics_serde_roundtrip` | 3.1 | `tests/simulation.tcyr:344` |
| `src/simulation.rs` | `simulation_lifecycle` | 3.1 | `tests/simulation.tcyr:132` |
| `src/simulation.rs` | `simulation_invalid_transitions` | 3.1 | `tests/simulation.tcyr:132` |
| `src/simulation.rs` | `simulation_step` | 3.1 | `tests/simulation.tcyr:178` |
| `src/simulation.rs` | `simulation_step_requires_running` | 3.1 | `tests/simulation.tcyr:132` |
| `src/simulation.rs` | `simulation_max_ticks_auto_stop` | 3.1 | `tests/simulation.tcyr:230` |
| `src/simulation.rs` | `simulation_run_to_completion` | 3.1 | `tests/simulation.tcyr:230` |
| `src/simulation.rs` | `simulation_run_to_completion_requires_max_ticks` | 3.1 | `tests/simulation.tcyr:231` |
| `src/simulation.rs` | `simulation_reset` | 3.1 | `tests/simulation.tcyr:231` |
| `src/simulation.rs` | `simulation_rng_deterministic` | 3.1 | `tests/simulation.tcyr:295` |
| `src/simulation.rs` | `simulation_rng_reset_reseeds` | 3.1 | `tests/simulation.tcyr:295` |
| `src/simulation.rs` | `simulation_rand_range` | 3.1 | `tests/simulation.tcyr:295` |
| `src/simulation.rs` | `simulation_world_access` | 3.1 | `tests/simulation.tcyr:344` |
| `src/simulation.rs` | `simulation_metrics` | 3.1 | `tests/simulation.tcyr:344` |
| `src/simulation.rs` | `simulation_serde_roundtrip` | 3.1 | `tests/simulation.tcyr:604` |
| `src/simulation.rs` | `tick_event_serde_roundtrip` | 3.1 | `tests/simulation.tcyr:443` |
| `src/simulation.rs` | `tick_result_serde_roundtrip` | 3.1 | `tests/simulation.tcyr:604` |
| `src/simulation.rs` | `events_are_delivered_once` | 3.1 | `tests/simulation.tcyr:371` |
| `src/simulation.rs` | `reset_drops_pending_events` | 3.1 | `tests/simulation.tcyr:371` |
| `src/simulation.rs` | `issued_ids_are_not_in_use` | 3.1 | `tests/simulation.tcyr:296` |
| `src/simulation.rs` | `sim_time_does_not_drift` | 3.1 | `tests/simulation.tcyr:178` |
| `src/simulation.rs` | `simulation_reads_the_format_of_0_1_0` | 3.1 | not carried |
| `src/simulation.rs` | `load_scene_takes_over_the_seed_only_before_the_start` | 4.2 | `tests/scene.tcyr:708` |
| `src/world.rs` | `entity_id_display` | 1.1 | `tests/ids.tcyr:7` |
| `src/world.rs` | `entity_id_serde_roundtrip` | 1.2 | `tests/ids.tcyr:84` |
| `src/world.rs` | `entity_kind_serde_roundtrip` | 2.1 | `tests/entity.tcyr:188` |
| `src/world.rs` | `entity_new_defaults` | 2.1 | `tests/entity.tcyr:17` |
| `src/world.rs` | `entity_serde_roundtrip` | 2.1 | `tests/entity.tcyr:206` |
| `src/world.rs` | `entity_position_vec` | 2.1 | `tests/entity.tcyr:43` |
| `src/world.rs` | `entity_distance` | 2.1 | `tests/entity.tcyr:43` |
| `src/world.rs` | `world_spawn_and_get` | 2.1 | `tests/world.tcyr:87` |
| `src/world.rs` | `world_despawn` | 2.1 | `tests/world.tcyr:87` |
| `src/world.rs` | `world_query_radius` | 2.1 | `tests/world.tcyr:164` |
| `src/world.rs` | `world_query_radius_indexed` | 2.1 | `tests/world.tcyr:164` |
| `src/world.rs` | `world_spatial_index_invalidated_on_spawn` | 2.1 | `tests/world.tcyr:164` |
| `src/world.rs` | `world_query_radius_indexed_with_inactive_entities` | 2.1 | `tests/world.tcyr:232` |
| `src/world.rs` | `world_query_kind` | 2.1 | `tests/world.tcyr:232` |
| `src/world.rs` | `world_query_tag` | 2.1 | `tests/world.tcyr:232` |
| `src/world.rs` | `world_snapshot_restore` | 2.1 | `tests/world.tcyr:361` |
| `src/world.rs` | `world_snapshot_serde_roundtrip` | 2.1 | `tests/world.tcyr:392` |
| `src/world.rs` | `world_move_entity` | 2.1 | `tests/world.tcyr:313` |
| `src/world.rs` | `world_move_missing_entity` | 2.1 | `tests/world.tcyr:314` |
| `src/world.rs` | `world_serde_roundtrip` | 2.1 | `tests/world.tcyr:392` |
| `src/world.rs` | `world_default` | 2.1 | `tests/world.tcyr:87` |
| `src/world.rs` | `entity_ids_from_seed` | 1.1 | `tests/ids.tcyr:30` |
| `src/world.rs` | `despawning_keeps_order_and_lookups` | 2.1 | `tests/world.tcyr:105` |
| `src/world.rs` | `spawning_an_id_again_replaces_the_entity` | 2.1 | `tests/world.tcyr:144` |
| `src/world.rs` | `indexed_query_equals_the_scan` | 2.1 | `tests/world.tcyr:275` |
| `src/world.rs` | `indexed_query_with_extreme_values` | 2.1 | `tests/world.tcyr:313` |
| `src/world.rs` | `moving_to_nan_is_an_error` | 2.1 | `tests/world.tcyr:313` |
| `src/world.rs` | `world_reads_the_format_of_0_1_0` | 2.1 | not carried |
| `tests/creatures.rs` | `creature_eats_and_then_drinks_until_it_has_had_enough` | 6.2 | `tests/creatures/creatures.tcyr:94` |
| `tests/creatures.rs` | `creature_searches_for_what_it_does_not_see` | 6.2 | `tests/creatures/creatures.tcyr:111` |
| `tests/creatures.rs` | `creature_flees_from_threats_and_calms_down` | 6.2 | `tests/creatures/creatures.tcyr:127` |
| `tests/creatures.rs` | `creature_on_top_of_a_threat_gets_away` | 6.2 | `tests/creatures/creatures.tcyr:154` |
| `tests/creatures.rs` | `strong_and_aggressive_creature_fights` | 6.2 | `tests/creatures/creatures.tcyr:165` |
| `tests/creatures.rs` | `slow_creature_freezes` | 6.2 | `tests/creatures/creatures.tcyr:182` |
| `tests/creatures.rs` | `creatures_seek_company_and_rest` | 6.2 | `tests/creatures/creatures.tcyr:197` |
| `tests/creatures.rs` | `curious_creature_looks_at_everything_once` | 6.2 | `tests/creatures/creatures.tcyr:213` |
| `tests/creatures.rs` | `content_creature_does_nothing` | 6.2 | `tests/creatures/creatures.tcyr:236` |
| `tests/creatures.rs` | `drives_grow_with_time_and_not_with_ticks` | 6.2 | `tests/creatures/creatures.tcyr:34` |
| `tests/creatures.rs` | `rivals_are_threats` | 6.2 | `tests/rivals/rivals.tcyr:3` |
| `tests/creatures.rs` | `life_is_reproducible_also_after_saving` | 6.2 | `tests/creatures/saved.tcyr:149` |
| `tests/determinism.rs` | `two_runs_are_identical` | 4.2 | `tests/determinism.tcyr:172` |
| `tests/determinism.rs` | `saving_and_loading_makes_no_difference` | 4.2 | `tests/determinism.tcyr:189` |
| `tests/determinism.rs` | `recording_of_a_run_plays_back` | 4.2 | `tests/determinism.tcyr:205` |
| `tests/everything.rs` | `everything_works_together_and_is_reproducible` | 10.1 |  |
| `tests/integration.rs` | `error_types_accessible` | 1.1 | `tests/errors.tcyr:12` |
| `tests/integration.rs` | `simulation_config_defaults` | 3.1 | `tests/simulation.tcyr:79` |
| `tests/integration.rs` | `npc_id_roundtrip` | 1.2 | `tests/ids.tcyr:124` |
| `tests/integration.rs` | `simulation_full_lifecycle` | 3.1 | `tests/simulation.tcyr:232` |
| `tests/integration.rs` | `world_spawn_query_snapshot` | 2.1 | `tests/world.tcyr:165` |
| `tests/integration.rs` | `replay_record_and_playback` | 3.2 | `tests/replay.tcyr:198` |
| `tests/integration.rs` | `scene_load_and_spawn` | 4.2 | `tests/scene.tcyr:573` |
| `tests/integration.rs` | `npc_perceive_and_tick` | 4.1 | `tests/npc.tcyr:270` |
| `tests/integration.rs` | `multiplayer_session` | 9.1 |  |
| `tests/integration.rs` | `script_registry` | 8.1 |  |
| `tests/integration.rs` | `editor_undo_redo` | 5.1 | `tests/editor.tcyr:82` |
| `tests/npcs.rs` | `npc_walks_at_its_speed_until_it_arrives` | 4.1 | `tests/acting.tcyr:119` |
| `tests/npcs.rs` | `npc_faces_where_it_goes` | 4.1 | `tests/acting.tcyr:170` |
| `tests/npcs.rs` | `npc_can_change_its_mind` | 4.1 | `tests/acting.tcyr:192` |
| `tests/npcs.rs` | `script_goes_on_after_the_npc_has_arrived` | 4.1 | `tests/acting.tcyr:212` |
| `tests/npcs.rs` | `rule_is_followed_as_long_as_it_is_there` | 4.1 | `tests/acting.tcyr:236` |
| `tests/npcs.rs` | `speech_is_heard_by_those_around` | 4.1 | `tests/acting.tcyr:298` |
| `tests/npcs.rs` | `memory_reaches_back_further_than_a_second` | 4.1 | `tests/acting.tcyr:340` |
| `tests/npcs.rs` | `npcs_see_the_same_world_whatever_their_order` | 4.1 | `tests/acting.tcyr:340` |
| `tests/npcs.rs` | `absent_npcs_do_nothing` | 4.1 | `tests/acting.tcyr:377` |
| `tests/npcs.rs` | `impossible_moves_do_no_harm` | 4.1 | `tests/acting.tcyr:377` |
| `tests/npcs.rs` | `unreachable_places_are_remembered_and_tried_again_later` | 4.1 | `tests/acting.tcyr:459` |
| `tests/npcs.rs` | `walking_survives_saving` | 4.1 | `tests/acting.tcyr:533` |
| `tests/npcs.rs` | `speed_comes_from_the_scene` | 4.2 | `tests/scene.tcyr:274` |
| `tests/npcs.rs` | `npc_finds_the_way_around_a_wall` | 6.3 | `tests/navigation/navigation.tcyr:302` |
| `tests/regressions.rs` | `world_order_is_spawn_order` | 2.1 | `tests/world.tcyr:106` |
| `tests/regressions.rs` | `world_order_survives_saving` | 2.1 | `tests/world.tcyr:393` |
| `tests/regressions.rs` | `indexed_query_sees_moves_through_get_mut` | 2.1 | `tests/world.tcyr:166` |
| `tests/regressions.rs` | `indexed_query_is_exact_far_from_the_origin` | 2.1 | `tests/world.tcyr:167` |
| `tests/regressions.rs` | `negative_radius_finds_nothing` | 2.1 | `tests/world.tcyr:166` |
| `tests/regressions.rs` | `properties_are_saved_in_order` | 2.1 | `tests/world.tcyr:393` |
| `tests/regressions.rs` | `loaded_simulation_continues_with_the_same_random_numbers` | 3.1 | `tests/simulation.tcyr:605` |
| `tests/regressions.rs` | `invalid_config_is_rejected_when_loading` | 3.1 | `tests/simulation.tcyr:653` |
| `tests/regressions.rs` | `zero_max_ticks_runs_no_tick` | 3.1 | `tests/simulation.tcyr:233` |
| `tests/regressions.rs` | `running_an_idle_or_paused_simulation_is_an_error` | 3.1 | `tests/simulation.tcyr:233` |
| `tests/regressions.rs` | `metrics_count_active_npcs` | 3.1 | `tests/simulation.tcyr:345` |
| `tests/regressions.rs` | `recording_can_start_in_the_middle_of_a_run` | 3.2 | `tests/replay.tcyr:153` |
| `tests/regressions.rs` | `frames_out_of_order_are_an_error` | 3.2 | `tests/replay.tcyr:115` |
| `tests/regressions.rs` | `memory_without_capacity_stays_empty` | 4.1 | `tests/npc.tcyr:133` |
| `tests/regressions.rs` | `script_starts_with_its_first_action` | 4.1 | `tests/npc.tcyr:322` |
| `tests/regressions.rs` | `first_of_equal_rules_wins` | 4.1 | `tests/npc.tcyr:322` |
| `tests/regressions.rs` | `bad_scene_spawns_nothing` | 4.2 | `tests/scene.tcyr:517` |
| `tests/regressions.rs` | `positions_that_are_not_finite_are_rejected` | 4.2 | `tests/scene.tcyr:273` |
| `tests/regressions.rs` | `player_ids_and_hosts_are_unique` | 9.1 |  |
| `tests/regressions.rs` | `debug_output_hides_the_password` | 9.1 |  |
| `tests/regressions.rs` | `logging_can_be_initialized_twice` | 1.1 | `tests/logging/level.tcyr:54` |
| `tests/regressions.rs` | `emotions_fade` | 6.1 | `tests/feelings/feelings.tcyr:114` |
| `tests/regressions.rs` | `contagion_with_an_npc_that_is_gone` | 6.1 | `tests/feelings/contagion.tcyr:71` |
| `tests/regressions.rs` | `a_threat_does_not_calm_down` | 6.2 | `tests/creatures/creatures.tcyr:69` |
| `tests/regressions.rs` | `any_drive_can_be_set` | 6.2 | `tests/creatures/creatures.tcyr:9` |
| `tests/regressions.rs` | `positions_left_of_the_grid_are_outside` | 6.3 | `tests/navigation/navigation.tcyr:98` |
| `tests/regressions.rs` | `path_ends_at_the_goal` | 6.3 | `tests/navigation/navigation.tcyr:128` |
| `tests/regressions.rs` | `nan_is_not_a_position` | 6.3 | `tests/navigation/navigation.tcyr:129` |
| `tests/regressions.rs` | `remapped_entities_leave_nothing_behind` | 7.2 |  |
| `tests/regressions.rs` | `rotation_reaches_kiran` | 7.2 |  |
| `tests/regressions.rs` | `unmoved_positions_keep_their_precision` | 7.2 |  |
| `tests/regressions.rs` | `system_syncs_both_ways` | 7.2 |  |
| `tests/regressions.rs` | `scene_conversion_keeps_positions_tags_and_kinds` | 7.2 |  |
| `tests/regressions.rs` | `scene_conversion_keeps_children_and_prefabs` | 7.2 |  |
| `tests/regressions.rs` | `tags_reach_kiran_without_the_component` | 7.2 |  |

## Public items

| File | Name | Phase | Right values | Ported by |
|---|---|---|---|---|
| `src/audit.rs` | `SigningKey` | 9.2 |  |  |
| `src/audit.rs` | `SigningKey::generate` | 9.2 |  |  |
| `src/audit.rs` | `SigningKey::from_bytes` | 9.2 |  |  |
| `src/audit.rs` | `SigningKey::to_bytes` | 9.2 |  |  |
| `src/audit.rs` | `SigningKey::verifying_key` | 9.2 |  |  |
| `src/audit.rs` | `VerifyingKey` | 9.2 |  |  |
| `src/audit.rs` | `VerifyingKey::json` | 9.2 |  |  |
| `src/audit.rs` | `TrailSignature` | 9.2 |  |  |
| `src/audit.rs` | `TrailSignature::json` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::start` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::of_recording` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::record_frame` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::track` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::finish` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::entries` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::head_hash` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::is_finished` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::verify` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::verify_recording` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::sign` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::is_signed_by` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::save` | 9.2 |  |  |
| `src/audit.rs` | `AuditTrail::load` | 9.2 |  |  |
| `src/creature.rs` | `FOOD` | 6.2 |  | `src/creature.cyr:17` |
| `src/creature.rs` | `WATER` | 6.2 |  | `src/creature.cyr:20` |
| `src/creature.rs` | `THREAT` | 6.2 |  | `src/creature.cyr:23` |
| `src/creature.rs` | `CreatureState` | 6.2 |  | `src/creature.cyr:61` |
| `src/creature.rs` | `CreatureState::json` | 6.2 |  | `src/creature.cyr:615` |
| `src/creature.rs` | `CreatureState::default` | 6.2 |  | `src/creature.cyr:94` |
| `src/creature.rs` | `CreatureState::new` | 6.2 |  | `src/creature.cyr:94` |
| `src/creature.rs` | `CreatureState::set_drive` | 6.2 | `creature.drive` | `src/creature.cyr:161` |
| `src/creature.rs` | `CreatureState::drive` | 6.2 | `creature.drive` | `src/creature.cyr:178` |
| `src/creature.rs` | `CreatureState::dominant_instinct` | 6.2 |  | `src/creature.cyr:187` |
| `src/creature.rs` | `CreatureState::instinct_action` | 6.2 |  | not carried |
| `src/creature.rs` | `CreatureState::act` | 6.2 | `creature.drive`, `creature.wander`, `creature.flee`, `creature.keeps_going` | `src/creature.cyr:239` |
| `src/creature.rs` | `CreatureState::tick` | 6.2 | `creature.drive` | `src/creature.cyr:275` |
| `src/editor.rs` | `EditorMode` | 5.1 |  | `src/editor.cyr:8` |
| `src/editor.rs` | `EditorMode::json` | 5.1 |  | `src/editor.cyr:524` |
| `src/editor.rs` | `Selection` | 5.1 |  | `src/editor.cyr:66` |
| `src/editor.rs` | `Selection::default` | 5.1 |  | `src/editor.cyr:75` |
| `src/editor.rs` | `Selection::json` | 5.1 |  | `src/editor.cyr:562` |
| `src/editor.rs` | `Selection::new` | 5.1 |  | `src/editor.cyr:75` |
| `src/editor.rs` | `Selection::is_empty` | 5.1 |  | `src/editor.cyr:99` |
| `src/editor.rs` | `Selection::count` | 5.1 |  | `src/editor.cyr:94` |
| `src/editor.rs` | `Selection::select` | 5.1 |  | `src/editor.cyr:116` |
| `src/editor.rs` | `Selection::add` | 5.1 |  | `src/editor.cyr:125` |
| `src/editor.rs` | `Selection::remove` | 5.1 |  | `src/editor.cyr:136` |
| `src/editor.rs` | `Selection::toggle` | 5.1 |  | `src/editor.cyr:146` |
| `src/editor.rs` | `Selection::clear` | 5.1 |  | `src/editor.cyr:154` |
| `src/editor.rs` | `Selection::contains` | 5.1 |  | `src/editor.cyr:109` |
| `src/editor.rs` | `EditorCommand` | 5.1 |  | `src/editor.cyr:195` |
| `src/editor.rs` | `EditorCommand::json` | 5.1 |  | `src/editor.cyr:582` |
| `src/editor.rs` | `EditorState` | 5.1 |  | `src/editor.cyr:394` |
| `src/editor.rs` | `EditorState::json` | 5.1 |  | `src/editor.cyr:602` |
| `src/editor.rs` | `EditorState::default` | 5.1 |  | `src/editor.cyr:412` |
| `src/editor.rs` | `EditorState::new` | 5.1 |  | `src/editor.cyr:412` |
| `src/editor.rs` | `EditorState::snap` | 5.1 | `editor.snap` | `src/editor.cyr:447` |
| `src/editor.rs` | `EditorState::execute` | 5.1 |  | `src/editor.cyr:466` |
| `src/editor.rs` | `EditorState::undo` | 5.1 |  | `src/editor.cyr:492` |
| `src/editor.rs` | `EditorState::redo` | 5.1 |  | `src/editor.cyr:498` |
| `src/editor.rs` | `EditorState::can_undo` | 5.1 |  | `src/editor.cyr:512` |
| `src/editor.rs` | `EditorState::can_redo` | 5.1 |  | `src/editor.cyr:517` |
| `src/editor.rs` | `InspectorPanel` | 5.1 |  | `src/editor.cyr:19` |
| `src/editor.rs` | `InspectorPanel::json` | 5.1 |  | `src/editor.cyr:543` |
| `src/editor/scene_editor.rs` | `SceneEditor` | 5.1 |  | `src/scene_editor.cyr:22` |
| `src/editor/scene_editor.rs` | `SceneEditor::json` | 5.1 |  | `src/scene_editor.cyr:811` |
| `src/editor/scene_editor.rs` | `SceneEditor::open` | 5.1 |  | `src/scene_editor.cyr:62` |
| `src/editor/scene_editor.rs` | `SceneEditor::to_scene` | 5.1 |  | `src/scene_editor.cyr:188` |
| `src/editor/scene_editor.rs` | `SceneEditor::world` | 5.1 |  | `src/scene_editor.cyr:280` |
| `src/editor/scene_editor.rs` | `SceneEditor::state` | 5.1 |  | `src/scene_editor.cyr:285` |
| `src/editor/scene_editor.rs` | `SceneEditor::templates` | 5.1 |  | `src/scene_editor.cyr:290` |
| `src/editor/scene_editor.rs` | `SceneEditor::npc` | 5.1 |  | `src/scene_editor.cyr:295` |
| `src/editor/scene_editor.rs` | `SceneEditor::set_mode` | 5.1 |  | `src/scene_editor.cyr:316` |
| `src/editor/scene_editor.rs` | `SceneEditor::set_grid` | 5.1 |  | `src/scene_editor.cyr:323` |
| `src/editor/scene_editor.rs` | `SceneEditor::add_template` | 5.1 |  | `src/scene_editor.cyr:333` |
| `src/editor/scene_editor.rs` | `SceneEditor::run` | 5.1 |  | `src/scene_editor.cyr:380` |
| `src/editor/scene_editor.rs` | `SceneEditor::undo` | 5.1 |  | `src/scene_editor.cyr:387` |
| `src/editor/scene_editor.rs` | `SceneEditor::redo` | 5.1 |  | `src/scene_editor.cyr:397` |
| `src/editor/scene_editor.rs` | `SceneEditor::is_modified` | 5.1 |  | `src/scene_editor.cyr:348` |
| `src/editor/scene_editor.rs` | `SceneEditor::mark_saved` | 5.1 |  | `src/scene_editor.cyr:369` |
| `src/editor/scene_editor.rs` | `SceneEditor::move_selection` | 5.1 |  | `src/scene_editor.cyr:409` |
| `src/editor/scene_editor.rs` | `SceneEditor::delete_selection` | 5.1 |  | `src/scene_editor.cyr:465` |
| `src/engine.rs` | `EngineConfig` | 7.2 |  |  |
| `src/engine.rs` | `EngineConfig::json` | 7.2 |  |  |
| `src/engine.rs` | `EngineConfig::default` | 7.2 |  |  |
| `src/engine.rs` | `RenderHint` | 7.2 |  |  |
| `src/engine.rs` | `RenderHint::json` | 7.2 |  |  |
| `src/engine.rs` | `EngineEntityMapping` | 7.2 |  |  |
| `src/engine.rs` | `EngineEntityMapping::json` | 7.2 |  |  |
| `src/engine.rs` | `EngineEntityMapping::new` | 7.2 |  |  |
| `src/engine.rs` | `EngineBridge` | 7.2 |  |  |
| `src/engine.rs` | `EngineBridge::sync_entity` | 7.2 |  |  |
| `src/engine.rs` | `EngineBridge::remove_entity` | 7.2 |  |  |
| `src/engine.rs` | `EngineBridge::process_frame` | 7.2 |  |  |
| `src/engine.rs` | `EngineBridge::should_quit` | 7.2 |  |  |
| `src/engine.rs` | `EntityMap` | 7.2 |  |  |
| `src/engine.rs` | `EntityMap::default` | 7.2 |  |  |
| `src/engine.rs` | `EntityMap::new` | 7.2 |  |  |
| `src/engine.rs` | `EntityMap::insert` | 7.2 |  |  |
| `src/engine.rs` | `EntityMap::remove_by_joshua` | 7.2 |  |  |
| `src/engine.rs` | `EntityMap::get_kiran` | 7.2 |  |  |
| `src/engine.rs` | `EntityMap::get_joshua` | 7.2 |  |  |
| `src/engine.rs` | `EntityMap::len` | 7.2 |  |  |
| `src/engine.rs` | `EntityMap::is_empty` | 7.2 |  |  |
| `src/engine.rs` | `KiranBridge` | 7.2 |  |  |
| `src/engine.rs` | `KiranBridge::new` | 7.2 |  |  |
| `src/engine.rs` | `KiranBridge::with_world` | 7.2 |  |  |
| `src/engine.rs` | `KiranBridge::kiran_world` | 7.2 |  |  |
| `src/engine.rs` | `KiranBridge::kiran_world_mut` | 7.2 |  |  |
| `src/engine.rs` | `KiranBridge::entity_map` | 7.2 |  |  |
| `src/engine.rs` | `KiranBridge::request_quit` | 7.2 |  |  |
| `src/engine.rs` | `KiranBridge::sync_world` | 7.2 | `engine.rotation` |  |
| `src/engine.rs` | `KiranBridge::sync_positions_to_joshua` | 7.2 |  |  |
| `src/engine.rs` | `KiranBridge::default` | 7.2 |  |  |
| `src/engine.rs` | `JoshuaSystem` | 7.2 |  |  |
| `src/engine.rs` | `JoshuaSystem::new` | 7.2 |  |  |
| `src/engine.rs` | `JoshuaSystem::install` | 7.2 |  |  |
| `src/engine.rs` | `JoshuaSystem::default` | 7.2 |  |  |
| `src/engine.rs` | `JoshuaSimulationResource` | 7.2 |  |  |
| `src/engine.rs` | `JoshuaBridgeMapResource` | 7.2 |  |  |
| `src/engine.rs` | `to_kiran_scene` | 7.2 |  |  |
| `src/engine.rs` | `from_kiran_scene` | 7.2 | `engine.nested` |  |
| `src/error.rs` | `JoshuaError` | 1.1 |  | `src/error.cyr:15` |
| `src/error.rs` | `Result` | 1.1 |  | `src/error.cyr:15` |
| `src/logging.rs` | `try_init` | 1.1 |  | `src/log.cyr:21` |
| `src/multiplayer.rs` | `SessionId` | 9.1 |  |  |
| `src/multiplayer.rs` | `SessionId::json` | 9.1 |  |  |
| `src/multiplayer.rs` | `SessionId::new` | 9.1 |  |  |
| `src/multiplayer.rs` | `SessionId::default` | 9.1 |  |  |
| `src/multiplayer.rs` | `SessionId::display` | 9.1 |  |  |
| `src/multiplayer.rs` | `PlayerId` | 9.1 |  |  |
| `src/multiplayer.rs` | `PlayerId::json` | 9.1 |  |  |
| `src/multiplayer.rs` | `PlayerId::new` | 9.1 |  |  |
| `src/multiplayer.rs` | `PlayerId::default` | 9.1 |  |  |
| `src/multiplayer.rs` | `PlayerId::display` | 9.1 |  |  |
| `src/multiplayer.rs` | `PlayerInfo` | 9.1 |  |  |
| `src/multiplayer.rs` | `PlayerInfo::json` | 9.1 |  |  |
| `src/multiplayer.rs` | `PlayerInfo::new` | 9.1 |  |  |
| `src/multiplayer.rs` | `PlayerInfo::with_host` | 9.1 |  |  |
| `src/multiplayer.rs` | `SessionConfig` | 9.1 |  |  |
| `src/multiplayer.rs` | `SessionConfig::json` | 9.1 |  |  |
| `src/multiplayer.rs` | `SessionConfig::has_password` | 9.1 |  |  |
| `src/multiplayer.rs` | `SessionConfig::default` | 9.1 |  |  |
| `src/multiplayer.rs` | `SessionState` | 9.1 |  |  |
| `src/multiplayer.rs` | `SessionState::json` | 9.1 |  |  |
| `src/multiplayer.rs` | `NetMessage` | 9.1 |  |  |
| `src/multiplayer.rs` | `NetMessage::json` | 9.1 |  |  |
| `src/multiplayer.rs` | `NetMessage::state_sync` | 9.1 |  |  |
| `src/multiplayer.rs` | `NetMessage::snapshot` | 9.1 |  |  |
| `src/multiplayer.rs` | `Session` | 9.1 |  |  |
| `src/multiplayer.rs` | `Session::json` | 9.1 |  |  |
| `src/multiplayer.rs` | `Session::new` | 9.1 |  |  |
| `src/multiplayer.rs` | `Session::player_count` | 9.1 |  |  |
| `src/multiplayer.rs` | `Session::is_full` | 9.1 |  |  |
| `src/multiplayer.rs` | `Session::join` | 9.1 |  |  |
| `src/multiplayer.rs` | `Session::add_player` | 9.1 |  |  |
| `src/multiplayer.rs` | `Session::without_password` | 9.1 |  |  |
| `src/multiplayer.rs` | `Session::remove_player` | 9.1 |  |  |
| `src/multiplayer.rs` | `Session::get_player` | 9.1 |  |  |
| `src/multiplayer.rs` | `Session::host` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `NetConfig` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `NetConfig::json` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `NetConfig::default` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `ServerEvent` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `ServerEvent::json` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameServer` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameServer::bind` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameServer::address` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameServer::session` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameServer::poll` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameServer::broadcast` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameServer::send_to` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameServer::sync` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameServer::set_state` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameServer::set_entity` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameServer::kick` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameClient` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameClient::connect` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameClient::player_id` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameClient::session` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameClient::closed` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameClient::poll` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameClient::chat` | 9.1 |  |  |
| `src/multiplayer/net.rs` | `GameClient::send_input` | 9.1 |  |  |
| `src/navigation.rs` | `PathTarget` | 6.3 |  | `src/path.cyr:8` |
| `src/navigation.rs` | `PathTarget::json` | 6.3 |  | `src/path.cyr:50` |
| `src/navigation.rs` | `NavPath` | 6.3 |  | `src/path.cyr:108` |
| `src/navigation.rs` | `NavPath::json` | 6.3 |  | `src/path.cyr:311` |
| `src/navigation.rs` | `NavPath::new` | 6.3 | `nav.length` | `src/path.cyr:118` |
| `src/navigation.rs` | `NavPath::is_complete` | 6.3 |  | `src/path.cyr:185` |
| `src/navigation.rs` | `NavPath::next_waypoint` | 6.3 | a point that was given | `src/path.cyr:190` |
| `src/navigation.rs` | `NavPath::advance` | 6.3 |  | `src/path.cyr:197` |
| `src/navigation.rs` | `NavPath::remaining` | 6.3 |  | `src/path.cyr:205` |
| `src/navigation.rs` | `Navigator` | 6.3 |  | `src/navigator.cyr:15` |
| `src/navigation.rs` | `Navigator::json` | 6.3 |  | `src/navigator.cyr:372` |
| `src/navigation.rs` | `Navigator::new` | 6.3 |  | `src/navigator.cyr:65` |
| `src/navigation.rs` | `Navigator::try_new` | 6.3 |  | `src/navigator.cyr:65` |
| `src/navigation.rs` | `Navigator::grid` | 6.3 |  | `src/navigator.cyr:32` |
| `src/navigation.rs` | `Navigator::grid_mut` | 6.3 |  | `src/navigator.cyr:32` |
| `src/navigation.rs` | `Navigator::cell_size` | 6.3 | a number that was given | `src/navigator.cyr:160` |
| `src/navigation.rs` | `Navigator::world_to_grid` | 6.3 | `nav.cell` | `src/navigator.cyr:168` |
| `src/navigation.rs` | `Navigator::grid_to_world` | 6.3 | `nav.centre` | `src/navigator.cyr:186` |
| `src/navigation.rs` | `Navigator::block` | 6.3 |  | `src/navigator.cyr:200` |
| `src/navigation.rs` | `Navigator::unblock` | 6.3 |  | `src/navigator.cyr:206` |
| `src/navigation.rs` | `Navigator::find_path` | 6.3 | raasta finds the cells. Their places are `nav.grid_to_world`, the length `nav.length` | `src/navigator.cyr:257` |
| `src/navigation.rs` | `Navigator::route` | 6.3 | the points of `find_path` | `src/navigator.cyr:327` |
| `src/navigation.rs` | `Navigator::find_path_for_npc` | 6.3 | the same, from where the NPC is | `src/navigator.cyr:340` |
| `src/navigation.rs` | `Navigator::next_move` | 6.3 |  | `src/path.cyr:214` |
| `src/navigation.rs` | `Navigator::step_path` | 6.3 | `nav.reached` | `src/path.cyr:225` |
| `src/npc.rs` | `NpcId` | 1.1 |  | `src/ids.cyr:19` |
| `src/npc.rs` | `NpcId::json` | 1.2 |  | `src/ids.cyr:87` |
| `src/npc.rs` | `NpcId::new` | 1.1 |  | `src/ids.cyr:28` |
| `src/npc.rs` | `NpcId::from_seed` | 1.1 | `ids.npc` | `src/ids.cyr:38` |
| `src/npc.rs` | `NpcId::default` | 1.1 |  | `src/ids.cyr:28` |
| `src/npc.rs` | `NpcId::display` | 1.1 |  | `src/ids.cyr:74` |
| `src/npc.rs` | `NpcConfig` | 4.1 |  | `src/npc.cyr:19` |
| `src/npc.rs` | `NpcConfig::json` | 4.1 |  | `src/npc.cyr:886` |
| `src/npc.rs` | `NpcConfig::new` | 4.1 |  | `src/npc.cyr:37` |
| `src/npc.rs` | `NpcConfig::with_speed` | 4.1 |  | `src/npc.cyr:19` |
| `src/npc.rs` | `NpcConfig::with_personality` | 4.1 |  | `src/npc.cyr:72` |
| `src/npc.rs` | `NpcConfig::with_perception_radius` | 4.1 |  | `src/npc.cyr:19` |
| `src/npc.rs` | `NpcConfig::with_memory_capacity` | 4.1 |  | `src/npc.cyr:20` |
| `src/npc.rs` | `NpcAction` | 3.1 |  | `src/action.cyr:7` |
| `src/npc.rs` | `NpcAction::json` | 3.1 |  | `src/action.cyr:123` |
| `src/npc.rs` | `NpcAction::move_to` | 3.1 |  | `src/action.cyr:30` |
| `src/npc.rs` | `Perception` | 4.1 |  | `src/npc.cyr:247` |
| `src/npc.rs` | `Perception::json` | 4.1 |  | `src/npc.cyr:912` |
| `src/npc.rs` | `PerceivedEntity` | 4.1 |  | `src/npc.cyr:236` |
| `src/npc.rs` | `PerceivedEntity::json` | 4.1 |  | `src/npc.cyr:905` |
| `src/npc.rs` | `MemoryEntry` | 4.1 |  | `src/memory.cyr:8` |
| `src/npc.rs` | `MemoryEntry::json` | 4.1 |  | `src/memory.cyr:228` |
| `src/npc.rs` | `MemoryEntry::tick` | 4.1 |  | `src/memory.cyr:23` |
| `src/npc.rs` | `NpcMemory` | 4.1 |  | `src/memory.cyr:126` |
| `src/npc.rs` | `NpcMemory::json` | 4.1 |  | `src/memory.cyr:247` |
| `src/npc.rs` | `NpcMemory::new` | 4.1 |  | `src/memory.cyr:135` |
| `src/npc.rs` | `NpcMemory::push` | 4.1 |  | `src/memory.cyr:169` |
| `src/npc.rs` | `NpcMemory::len` | 4.1 |  | `src/memory.cyr:191` |
| `src/npc.rs` | `NpcMemory::is_empty` | 4.1 |  | `src/memory.cyr:191` |
| `src/npc.rs` | `NpcMemory::capacity` | 4.1 |  | `src/memory.cyr:196` |
| `src/npc.rs` | `NpcMemory::iter` | 4.1 |  | `src/memory.cyr:201` |
| `src/npc.rs` | `NpcMemory::recent` | 4.1 |  | `src/memory.cyr:210` |
| `src/npc.rs` | `NpcMemory::clear` | 4.1 |  | `src/memory.cyr:217` |
| `src/npc.rs` | `ReasoningStrategy` | 4.1 |  | `src/strategy.cyr:8` |
| `src/npc.rs` | `ReasoningStrategy::json` | 4.1 |  | `src/strategy.cyr:267` |
| `src/npc.rs` | `NpcRule` | 4.1 |  | `src/strategy.cyr:27` |
| `src/npc.rs` | `NpcRule::json` | 4.1 |  | `src/strategy.cyr:248` |
| `src/npc.rs` | `NpcRule::new` | 4.1 |  | `src/strategy.cyr:47` |
| `src/npc.rs` | `NpcRule::with_priority` | 4.1 |  | `src/strategy.cyr:47` |
| `src/npc.rs` | `Npc` | 4.1 |  | `src/npc.cyr:103` |
| `src/npc.rs` | `Npc::json` | 4.1 |  | `src/npc.cyr:932` |
| `src/npc.rs` | `Npc::new` | 4.1 |  | `src/npc.cyr:160` |
| `src/npc.rs` | `Npc::with_tick_secs` | 4.1 |  | `src/npc.cyr:103` |
| `src/npc.rs` | `Npc::perceive` | 4.1 | `world.distance` | `src/npc.cyr:263` |
| `src/npc.rs` | `Npc::select_action` | 4.1 |  | `src/npc.cyr:448` |
| `src/npc.rs` | `Npc::destination` | 4.1 | a point that was given | `src/npc.cyr:581` |
| `src/npc.rs` | `Npc::walk` | 4.1 | `npc.walk` | `src/npc.cyr:594` |
| `src/npc.rs` | `Npc::decide` | 4.1 |  | `src/npc.cyr:430` |
| `src/npc.rs` | `Npc::tick` | 4.1 | `text.tenths` | `src/npc.cyr:496` |
| `src/npc.rs` | `Npc::with_emotional_baseline` | 6.1 |  | `src/feelings.cyr:140` |
| `src/npc.rs` | `Npc::with_decay_half_life` | 6.1 | `feelings.fade` | `src/feelings.cyr:154` |
| `src/npc.rs` | `Npc::apply_mood_trigger` | 6.1 |  | `src/feelings.cyr:165` |
| `src/npc.rs` | `Npc::stimulate` | 6.1 |  | `src/feelings.cyr:194` |
| `src/npc.rs` | `Npc::mood_state` | 6.1 |  | `src/feelings.cyr:255` |
| `src/npc.rs` | `Npc::mood` | 6.1 | `feelings.grow`, `feelings.threat` | `src/feelings.cyr:263` |
| `src/npc.rs` | `Npc::record_interaction` | 6.1 |  | `src/feelings.cyr:283` |
| `src/npc.rs` | `Npc::relationship_to` | 6.1 |  | `src/feelings.cyr:300` |
| `src/npc.rs` | `Npc::allies` | 6.1 |  | `src/feelings.cyr:311` |
| `src/npc.rs` | `Npc::rivals` | 6.1 |  | `src/feelings.cyr:320` |
| `src/npc.rs` | `apply_mood_contagion` | 6.1 | `feelings.caught` | `src/contagion.cyr:41` |
| `src/npc/ai.rs` | `AiConfig` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiConfig::json` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiConfig::new` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiConfig::with_timeout_ms` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiConfig::with_ticks_between` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiOutcome` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiOutcome::json` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDecision` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDecision::json` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDecision::to_input` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDecision::from_input` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDecision::apply` | 8.3 |  |  |
| `src/npc/ai.rs` | `Statement` | 8.3 |  |  |
| `src/npc/ai.rs` | `Statement::json` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDirector` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDirector::new` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDirector::with_guard` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDirector::guard` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDirector::pending_count` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDirector::total_cost_usd` | 8.3 | a sum of whole millionths, as hoosh tells them |  |
| `src/npc/ai.rs` | `AiDirector::update` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDirector::decide_now` | 8.3 |  |  |
| `src/npc/ai.rs` | `AiDirector::discuss` | 8.3 |  |  |
| `src/physics.rs` | `BodyType` | 7.1 |  |  |
| `src/physics.rs` | `BodyType::json` | 7.1 |  |  |
| `src/physics.rs` | `ColliderShape` | 7.1 |  |  |
| `src/physics.rs` | `ColliderShape::json` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsMaterial` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsMaterial::json` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsMaterial::default` | 7.1 |  |  |
| `src/physics.rs` | `RigidBodyDesc` | 7.1 |  |  |
| `src/physics.rs` | `RigidBodyDesc::json` | 7.1 |  |  |
| `src/physics.rs` | `RigidBodyDesc::for_entity` | 7.1 |  |  |
| `src/physics.rs` | `RigidBodyDesc::new` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsEvent` | 3.1 |  | `src/event.cyr:10` |
| `src/physics.rs` | `PhysicsEvent::json` | 3.1 |  | `src/event.cyr:229` |
| `src/physics.rs` | `PhysicsConfig` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsConfig::json` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsConfig::default` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsBridge` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsBridge::add_body` | 7.1 | `body.rotation` |  |
| `src/physics.rs` | `PhysicsBridge::remove_body` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsBridge::apply_force` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsBridge::apply_impulse` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsBridge::step` | 7.1 | `body.steps` |  |
| `src/physics.rs` | `PhysicsBridge::sync_from_world` | 7.1 |  |  |
| `src/physics.rs` | `PhysicsBridge::sync_to_world` | 7.1 | `body.euler` |  |
| `src/physics/impetus_bridge.rs` | `PhysicsRayHit` | 7.1 |  |  |
| `src/physics/impetus_bridge.rs` | `PhysicsRayHit::json` | 7.1 |  |  |
| `src/physics/impetus_bridge.rs` | `ImpetusBridge` | 7.1 |  |  |
| `src/physics/impetus_bridge.rs` | `ImpetusBridge::new` | 7.1 |  |  |
| `src/physics/impetus_bridge.rs` | `ImpetusBridge::body_count` | 7.1 |  |  |
| `src/physics/impetus_bridge.rs` | `ImpetusBridge::has_body` | 7.1 |  |  |
| `src/physics/impetus_bridge.rs` | `ImpetusBridge::are_touching` | 7.1 |  |  |
| `src/physics/impetus_bridge.rs` | `ImpetusBridge::velocity` | 7.1 | impetus's own |  |
| `src/physics/impetus_bridge.rs` | `ImpetusBridge::set_velocity` | 7.1 |  |  |
| `src/physics/impetus_bridge.rs` | `ImpetusBridge::raycast` | 7.1 |  |  |
| `src/replay.rs` | `InputEntry` | 3.2 |  | `src/replay.cyr:27` |
| `src/replay.rs` | `InputEntry::json` | 3.2 |  | `src/replay.cyr:583` |
| `src/replay.rs` | `InputEntry::new` | 3.2 |  | `src/replay.cyr:37` |
| `src/replay.rs` | `FrameRecord` | 3.2 |  | `src/replay.cyr:95` |
| `src/replay.rs` | `FrameRecord::json` | 3.2 |  | `src/replay.cyr:602` |
| `src/replay.rs` | `FrameRecord::new` | 3.2 |  | `src/replay.cyr:105` |
| `src/replay.rs` | `REPLAY_VERSION` | 3.2 |  | `src/replay.cyr:20` |
| `src/replay.rs` | `ReplayHeader` | 3.2 |  | `src/replay.cyr:188` |
| `src/replay.rs` | `ReplayHeader::json` | 3.2 |  | `src/replay.cyr:621` |
| `src/replay.rs` | `Recording` | 3.2 |  | `src/replay.cyr:192` |
| `src/replay.rs` | `Recording::json` | 3.2 |  | `src/replay.cyr:643` |
| `src/replay.rs` | `Recording::validate` | 3.2 |  | `src/replay.cyr:219` |
| `src/replay.rs` | `Recording::last_tick` | 3.2 |  | `src/replay.cyr:275` |
| `src/replay.rs` | `Recording::verify_seed` | 3.2 |  | `src/replay.cyr:285` |
| `src/replay.rs` | `Recording::frame_at` | 3.2 |  | `src/replay.cyr:290` |
| `src/replay.rs` | `Recording::frame_count` | 3.2 |  | `src/replay.cyr:270` |
| `src/replay.rs` | `ReplayRecorder` | 3.2 |  | `src/replay.cyr:323` |
| `src/replay.rs` | `ReplayRecorder::json` | 3.2 |  | `src/replay.cyr:662` |
| `src/replay.rs` | `ReplayRecorder::new` | 3.2 |  | `src/replay.cyr:340` |
| `src/replay.rs` | `ReplayRecorder::set_initial_snapshot` | 3.2 |  | `src/replay.cyr:369` |
| `src/replay.rs` | `ReplayRecorder::set_recorded_at` | 3.2 |  | `src/replay.cyr:377` |
| `src/replay.rs` | `ReplayRecorder::record_frame` | 3.2 |  | `src/replay.cyr:389` |
| `src/replay.rs` | `ReplayRecorder::record` | 3.2 |  | `src/replay.cyr:398` |
| `src/replay.rs` | `ReplayRecorder::frame_count` | 3.2 |  | `src/replay.cyr:409` |
| `src/replay.rs` | `ReplayRecorder::finish` | 3.2 |  | `src/replay.cyr:416` |
| `src/replay.rs` | `ReplayPlayer` | 3.2 |  | `src/replay.cyr:460` |
| `src/replay.rs` | `ReplayPlayer::json` | 3.2 |  | `src/replay.cyr:681` |
| `src/replay.rs` | `ReplayPlayer::new` | 3.2 |  | `src/replay.cyr:469` |
| `src/replay.rs` | `ReplayPlayer::recording` | 3.2 |  | `src/replay.cyr:487` |
| `src/replay.rs` | `ReplayPlayer::current_tick` | 3.2 |  | `src/replay.cyr:492` |
| `src/replay.rs` | `ReplayPlayer::is_finished` | 3.2 |  | `src/replay.cyr:497` |
| `src/replay.rs` | `ReplayPlayer::total_frames` | 3.2 |  | `src/replay.cyr:504` |
| `src/replay.rs` | `ReplayPlayer::initial_snapshot` | 3.2 |  | `src/replay.cyr:509` |
| `src/replay.rs` | `ReplayPlayer::next_frame` | 3.2 |  | `src/replay.cyr:516` |
| `src/replay.rs` | `ReplayPlayer::peek_frame` | 3.2 |  | `src/replay.cyr:524` |
| `src/replay.rs` | `ReplayPlayer::seek` | 3.2 |  | `src/replay.cyr:531` |
| `src/replay.rs` | `ReplayPlayer::rewind` | 3.2 |  | `src/replay.cyr:566` |
| `src/replay.rs` | `ReplayPlayer::verify_seed` | 3.2 |  | `src/replay.cyr:573` |
| `src/rng.rs` | `SimRng` | 1.1 | `rng.draw` | `src/rng.cyr:12` |
| `src/rng.rs` | `SimRng::json` | 1.2 |  | `src/rng.cyr:55` |
| `src/rng.rs` | `SimRng::new` | 1.1 | `rng.draw` | `src/rng.cyr:19` |
| `src/rng.rs` | `SimRng::next_u32` | 1.1 | `rng.draw` | `src/rng.cyr:23` |
| `src/rng.rs` | `SimRng::next_f64` | 1.1 | `rng.f64` | `src/rng.cyr:27` |
| `src/rng.rs` | `SimRng::next_f32` | 1.1 | `rng.f32` | `src/rng.cyr:34` |
| `src/rng.rs` | `SimRng::next_f64_range` | 1.1 | `rng.range` | `src/rng.cyr:39` |
| `src/rng.rs` | `SimRng::next_normal` | 1.1 | `rng.normal` | `src/rng.cyr:46` |
| `src/scene.rs` | `SceneEntity` | 4.2 |  | `src/scene.cyr:137` |
| `src/scene.rs` | `SceneEntity::json` | 4.2 |  | `src/scene.cyr:906` |
| `src/scene.rs` | `SceneNpcConfig` | 4.2 |  | `src/scene.cyr:31` |
| `src/scene.rs` | `SceneNpcConfig::json` | 4.2 |  | `src/scene.cyr:867` |
| `src/scene.rs` | `SceneNpcConfig::new` | 4.2 |  | `src/scene.cyr:48` |
| `src/scene.rs` | `SceneNpcConfig::with_strategy` | 4.2 |  | `src/scene.cyr:109` |
| `src/scene.rs` | `EntityTemplate` | 4.2 |  | `src/scene.cyr:127` |
| `src/scene.rs` | `EntityTemplate::json` | 4.2 |  | `src/scene.cyr:887` |
| `src/scene.rs` | `EntityTemplate::new` | 4.2 |  | `src/scene.cyr:147` |
| `src/scene.rs` | `EntityTemplate::with_npc` | 4.2 |  | `src/scene.cyr:249` |
| `src/scene.rs` | `SceneDefinition` | 4.2 |  | `src/scene.cyr:283` |
| `src/scene.rs` | `SceneDefinition::json` | 4.2 |  | `src/scene.cyr:925` |
| `src/scene.rs` | `SceneEntity::new` | 4.2 |  | `src/scene.cyr:154` |
| `src/scene.rs` | `SceneEntity::with_position` | 4.2 |  | `src/scene.cyr:154` |
| `src/scene.rs` | `SceneEntity::with_npc` | 4.2 |  | `src/scene.cyr:257` |
| `src/scene.rs` | `SceneEntity::with_template` | 4.2 |  | `src/scene.cyr:265` |
| `src/scene.rs` | `SceneDefinition::new` | 4.2 |  | `src/scene.cyr:292` |
| `src/scene.rs` | `SceneDefinition::from_toml` | 4.2 |  | `src/scene.cyr:750` |
| `src/scene.rs` | `SceneDefinition::to_toml` | 4.3 |  |  |
| `src/scene.rs` | `SceneDefinition::find_template` | 4.2 |  | `src/scene.cyr:388` |
| `src/scene.rs` | `SceneDefinition::validate` | 4.2 |  | `src/scene.cyr:403` |
| `src/scene.rs` | `SceneDefinition::spawn_into` | 4.2 |  | `src/scene.cyr:507` |
| `src/scene.rs` | `SceneDefinition::spawn_npcs` | 4.2 |  | `src/scene.cyr:515` |
| `src/script.rs` | `ScriptId` | 8.1 |  |  |
| `src/script.rs` | `ScriptId::json` | 8.1 |  |  |
| `src/script.rs` | `ScriptId::new` | 8.1 |  |  |
| `src/script.rs` | `ScriptId::default` | 8.1 |  |  |
| `src/script.rs` | `ScriptId::display` | 8.1 |  |  |
| `src/script.rs` | `ScriptLanguage` | 8.1 |  |  |
| `src/script.rs` | `ScriptLanguage::json` | 8.1 |  |  |
| `src/script.rs` | `ScriptConfig` | 8.1 |  |  |
| `src/script.rs` | `ScriptConfig::json` | 8.1 |  |  |
| `src/script.rs` | `ScriptConfig::wasm` | 8.1 |  |  |
| `src/script.rs` | `ScriptConfig::new` | 8.1 |  |  |
| `src/script.rs` | `ScriptEvent` | 8.1 |  |  |
| `src/script.rs` | `ScriptEvent::json` | 8.1 |  |  |
| `src/script.rs` | `ScriptEvent::npc_action` | 8.1 |  |  |
| `src/script.rs` | `ScriptState` | 8.1 |  |  |
| `src/script.rs` | `ScriptState::json` | 8.1 |  |  |
| `src/script.rs` | `ScriptHandle` | 8.1 |  |  |
| `src/script.rs` | `ScriptHandle::json` | 8.1 |  |  |
| `src/script.rs` | `ScriptHandle::new` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::default` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::json` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::new` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::register` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::unregister` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::get` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::get_mut` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::count` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::iter` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::find_by_name` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::reset` | 8.1 |  |  |
| `src/script.rs` | `ScriptRegistry::mark_error` | 8.1 |  |  |
| `src/script/runner.rs` | `EVENT_VARIABLE` | 8.1 |  |  |
| `src/script/runner.rs` | `ScriptCall` | 8.1 |  |  |
| `src/script/runner.rs` | `ScriptCall::json` | 8.1 |  |  |
| `src/script/runner.rs` | `ScriptCall::new` | 8.1 |  |  |
| `src/script/runner.rs` | `ScriptRunner` | 8.1 |  |  |
| `src/script/runner.rs` | `ScriptRunner::new` | 8.1 |  |  |
| `src/script/runner.rs` | `ScriptRunner::with_interpreter` | 8.2 |  |  |
| `src/script/runner.rs` | `ScriptRunner::supports` | 8.1 |  |  |
| `src/script/runner.rs` | `ScriptRunner::call` | 8.1 |  |  |
| `src/security.rs` | `Verdict` | 8.4 |  |  |
| `src/security.rs` | `Verdict::json` | 8.4 |  |  |
| `src/security.rs` | `GuardEvent` | 8.4 |  |  |
| `src/security.rs` | `GuardEvent::json` | 8.4 |  |  |
| `src/security.rs` | `NpcGuard` | 8.4 |  |  |
| `src/security.rs` | `NpcGuard::new` | 8.4 |  |  |
| `src/security.rs` | `NpcGuard::set_policy` | 8.4 |  |  |
| `src/security.rs` | `NpcGuard::check_action` | 8.4 |  |  |
| `src/security.rs` | `NpcGuard::check_tool` | 8.4 |  |  |
| `src/security.rs` | `NpcGuard::check_text` | 8.4 |  |  |
| `src/security.rs` | `NpcGuard::risk` | 8.4 | t-ron's own |  |
| `src/security.rs` | `NpcGuard::log` | 8.4 |  |  |
| `src/security.rs` | `NpcGuard::verify_log` | 8.4 |  |  |
| `src/simulation.rs` | `SimulationConfig` | 3.1 |  | `src/simulation.cyr:31` |
| `src/simulation.rs` | `SimulationConfig::json` | 3.1 |  | `src/simulation.cyr:553` |
| `src/simulation.rs` | `SimulationConfig::default` | 3.1 |  | `src/simulation.cyr:37` |
| `src/simulation.rs` | `SimulationConfig::new` | 3.1 |  | `src/simulation.cyr:37` |
| `src/simulation.rs` | `SimulationConfig::with_tick_rate_hz` | 3.1 |  | `src/simulation.cyr:31` |
| `src/simulation.rs` | `SimulationConfig::with_max_ticks` | 3.1 |  | `src/simulation.cyr:31` |
| `src/simulation.rs` | `SimulationConfig::with_headless` | 3.1 |  | `src/simulation.cyr:32` |
| `src/simulation.rs` | `SimulationConfig::with_seed` | 3.1 |  | `src/simulation.cyr:32` |
| `src/simulation.rs` | `SimulationConfig::with_time_scale` | 3.1 |  | `src/simulation.cyr:33` |
| `src/simulation.rs` | `SimulationConfig::validate` | 3.1 |  | `src/simulation.cyr:48` |
| `src/simulation.rs` | `SimulationConfig::dt` | 3.1 | `sim.dt` | `src/simulation.cyr:61` |
| `src/simulation.rs` | `SimulationState` | 3.1 |  | `src/simulation.cyr:74` |
| `src/simulation.rs` | `SimulationState::json` | 3.1 |  | `src/simulation.cyr:574` |
| `src/simulation.rs` | `SimulationMetrics` | 3.1 |  | `src/simulation.cyr:138` |
| `src/simulation.rs` | `SimulationMetrics::json` | 3.1 |  | `src/simulation.cyr:593` |
| `src/simulation.rs` | `TickEvent` | 3.1 |  | `src/event.cyr:25` |
| `src/simulation.rs` | `TickEvent::json` | 3.1 |  | `src/event.cyr:250` |
| `src/simulation.rs` | `TickResult` | 3.1 |  | `src/simulation.cyr:102` |
| `src/simulation.rs` | `TickResult::json` | 3.1 |  | `src/simulation.cyr:614` |
| `src/simulation.rs` | `Simulation` | 3.1 |  | `src/simulation.cyr:145` |
| `src/simulation.rs` | `Simulation::json` | 3.1 |  | `src/simulation.cyr:634` |
| `src/simulation.rs` | `Simulation::new` | 3.1 |  | `src/simulation.cyr:165` |
| `src/simulation.rs` | `Simulation::with_defaults` | 3.1 |  | `src/simulation.cyr:165` |
| `src/simulation.rs` | `Simulation::config` | 3.1 |  | `src/simulation.cyr:238` |
| `src/simulation.rs` | `Simulation::state` | 3.1 |  | `src/simulation.cyr:253` |
| `src/simulation.rs` | `Simulation::tick_count` | 3.1 |  | `src/simulation.cyr:258` |
| `src/simulation.rs` | `Simulation::sim_time` | 3.1 | `sim.time` | `src/simulation.cyr:263` |
| `src/simulation.rs` | `Simulation::seed` | 3.1 |  | `src/simulation.cyr:268` |
| `src/simulation.rs` | `Simulation::is_headless` | 3.1 |  | `src/simulation.cyr:273` |
| `src/simulation.rs` | `Simulation::world` | 3.1 |  | `src/simulation.cyr:279` |
| `src/simulation.rs` | `Simulation::world_mut` | 3.1 |  | `src/simulation.cyr:279` |
| `src/simulation.rs` | `Simulation::next_entity_id` | 3.1 | `ids.entity` | `src/simulation.cyr:334` |
| `src/simulation.rs` | `Simulation::spawn` | 3.1 |  | `src/simulation.cyr:362` |
| `src/simulation.rs` | `Simulation::despawn` | 3.1 |  | `src/simulation.cyr:381` |
| `src/simulation.rs` | `Simulation::emit` | 3.1 |  | `src/simulation.cyr:352` |
| `src/simulation.rs` | `Simulation::load_scene` | 4.2 |  | `src/scene.cyr:525` |
| `src/simulation.rs` | `Simulation::tick_npcs` | 4.1 | `world.within`, `npc.walk` | `src/npc.cyr:755` |
| `src/simulation.rs` | `Simulation::tick_npcs_on` | 4.1 | `npc.walk` | `src/npc.cyr:765` |
| `src/simulation.rs` | `Simulation::step_physics` | 7.1 | `body.steps` |  |
| `src/simulation.rs` | `Simulation::reseed_rng` | 3.1 | `rng.draw` | `src/simulation.cyr:311` |
| `src/simulation.rs` | `Simulation::rng` | 3.1 | the generator itself | `src/simulation.cyr:302` |
| `src/simulation.rs` | `Simulation::rand_f64` | 3.1 | `rng.f64` | `src/simulation.cyr:317` |
| `src/simulation.rs` | `Simulation::rand_range` | 3.1 | `rng.range` | `src/simulation.cyr:321` |
| `src/simulation.rs` | `Simulation::rand_u32` | 3.1 | `rng.draw` | `src/simulation.cyr:327` |
| `src/simulation.rs` | `Simulation::start` | 3.1 |  | `src/simulation.cyr:397` |
| `src/simulation.rs` | `Simulation::pause` | 3.1 |  | `src/simulation.cyr:415` |
| `src/simulation.rs` | `Simulation::resume` | 3.1 |  | `src/simulation.cyr:424` |
| `src/simulation.rs` | `Simulation::stop` | 3.1 |  | `src/simulation.cyr:433` |
| `src/simulation.rs` | `Simulation::reset` | 3.1 |  | `src/simulation.cyr:451` |
| `src/simulation.rs` | `Simulation::step` | 3.1 | `sim.time` | `src/simulation.cyr:479` |
| `src/simulation.rs` | `Simulation::run_ticks` | 3.1 |  | `src/simulation.cyr:512` |
| `src/simulation.rs` | `Simulation::run_to_completion` | 3.1 |  | `src/simulation.cyr:538` |
| `src/simulation.rs` | `Simulation::metrics` | 3.1 |  | `src/simulation.cyr:284` |
| `src/world.rs` | `EntityId` | 1.1 |  | `src/ids.cyr:15` |
| `src/world.rs` | `EntityId::json` | 1.2 |  | `src/ids.cyr:80` |
| `src/world.rs` | `EntityId::new` | 1.1 |  | `src/ids.cyr:23` |
| `src/world.rs` | `EntityId::from_seed` | 1.1 | `ids.entity` | `src/ids.cyr:34` |
| `src/world.rs` | `EntityId::default` | 1.1 |  | `src/ids.cyr:23` |
| `src/world.rs` | `EntityId::display` | 1.1 |  | `src/ids.cyr:63` |
| `src/world.rs` | `EntityKind` | 2.1 |  | `src/entity.cyr:16` |
| `src/world.rs` | `EntityKind::json` | 2.1 |  | `src/entity.cyr:399` |
| `src/world.rs` | `Entity` | 2.1 |  | `src/entity.cyr:38` |
| `src/world.rs` | `Entity::json` | 2.1 |  | `src/entity.cyr:399` |
| `src/world.rs` | `Entity::new` | 2.1 |  | `src/entity.cyr:61` |
| `src/world.rs` | `Entity::position_vec` | 2.1 | three numbers as they are | `src/entity.cyr:209` |
| `src/world.rs` | `Entity::set_position` | 2.1 |  | `src/entity.cyr:224` |
| `src/world.rs` | `Entity::distance_to` | 2.1 | `world.distance` | `src/entity.cyr:231` |
| `src/world.rs` | `Entity::has_tag` | 2.1 |  | `src/entity.cyr:286` |
| `src/world.rs` | `WorldSnapshot` | 2.1 |  | `src/world.cyr:504` |
| `src/world.rs` | `WorldSnapshot::json` | 2.1 |  | `src/world.cyr:664` |
| `src/world.rs` | `World` | 2.1 |  | `src/world.cyr:27` |
| `src/world.rs` | `World::default` | 2.1 |  | `src/world.cyr:36` |
| `src/world.rs` | `World::new` | 2.1 |  | `src/world.cyr:36` |
| `src/world.rs` | `World::reserve` | 2.1 |  | `src/world.cyr:100` |
| `src/world.rs` | `World::spawn` | 2.1 |  | `src/world.cyr:111` |
| `src/world.rs` | `World::despawn` | 2.1 |  | `src/world.cyr:235` |
| `src/world.rs` | `World::get` | 2.1 |  | `src/world.cyr:269` |
| `src/world.rs` | `World::get_mut` | 2.1 |  | `src/world.cyr:279` |
| `src/world.rs` | `World::entity_count` | 2.1 |  | `src/world.cyr:287` |
| `src/world.rs` | `World::entities` | 2.1 |  | `src/world.cyr:293` |
| `src/world.rs` | `World::entities_mut` | 2.1 |  | `src/world.cyr:305` |
| `src/world.rs` | `World::rebuild_spatial_index` | 2.1 |  | `src/world.cyr:346` |
| `src/world.rs` | `World::invalidate_spatial_index` | 2.1 |  | `src/world.cyr:381` |
| `src/world.rs` | `World::query_radius_indexed` | 2.1 | `world.within` | `src/world.cyr:433` |
| `src/world.rs` | `World::query_radius` | 2.1 | `world.within` | `src/world.cyr:390` |
| `src/world.rs` | `World::query_kind` | 2.1 |  | `src/world.cyr:468` |
| `src/world.rs` | `World::query_tag` | 2.1 |  | `src/world.cyr:485` |
| `src/world.rs` | `World::snapshot` | 2.1 |  | `src/world.cyr:513` |
| `src/world.rs` | `World::restore` | 2.1 |  | `src/world.cyr:559` |
| `src/world.rs` | `World::clear` | 2.1 |  | `src/world.cyr:332` |
| `src/world.rs` | `World::move_entity` | 2.1 |  | `src/world.cyr:314` |
| `src/world.rs` | `World::from_iter` | 2.1 |  | `src/world.cyr:569` |
| `src/world.rs` | `World::json` | 2.1 |  | `src/world.cyr:644` |

## Benches

| File | Name | Phase | Ported by |
|---|---|---|---|
| `benches/benchmarks.rs` | `world_spawn_100` | 2.1 | `tests/world.bcyr:19` |
| `benches/benchmarks.rs` | `world_query_radius_1000` | 2.1 | `tests/world.bcyr:24` |
| `benches/benchmarks.rs` | `world_query_radius_10000` | 2.1 | `tests/world.bcyr:24` |
| `benches/benchmarks.rs` | `world_rebuild_index_10000` | 2.1 | `tests/world.bcyr:41` |
| `benches/benchmarks.rs` | `world_query_radius_indexed_10000` | 2.1 | `tests/world.bcyr:30` |
| `benches/benchmarks.rs` | `world_despawn_1000` | 2.1 | `tests/world.bcyr:89` |
| `benches/benchmarks.rs` | `world_query_radius_indexed_1000` | 2.1 | `tests/world.bcyr:30` |
| `benches/benchmarks.rs` | `simulation_step` | 3.1 | `tests/simulation.bcyr:18` |
| `benches/benchmarks.rs` | `simulation_100_ticks` | 3.1 | `tests/simulation.bcyr:24` |
| `benches/benchmarks.rs` | `npc_tick` | 4.1 | `tests/npc.bcyr:34` |
| `benches/benchmarks.rs` | `tick_100_npcs` | 4.1 | `tests/npc.bcyr:39` |
| `benches/benchmarks.rs` | `editor_delete_undo_1000` | 5.1 | `tests/scene_editor.bcyr:19` |
| `benches/benchmarks.rs` | `world_snapshot_500` | 2.1 | `tests/world.bcyr:46` |
| `benches/benchmarks.rs` | `replay_record_100_frames` | 3.2 | `tests/replay.bcyr:20` |
| `benches/benchmarks.rs` | `scene_spawn_100` | 4.2 | `tests/scene.bcyr:36` |
| `benches/integrations.rs` | `physics_step_100_bodies` | 7.1 |  |
| `benches/integrations.rs` | `audit_1000_frames` | 9.2 |  |
| `benches/integrations.rs` | `video_frame_720p` |  | not carried |
| `benches/integrations.rs` | `script_call` | 8.1 |  |
