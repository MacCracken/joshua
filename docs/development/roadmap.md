# Joshua Roadmap

## Completed

- [x] Initial scaffold — error, simulation, NPC, world, replay, editor, scene, script modules

## Backlog

- [ ] Simulation engine — deterministic tick loop, headless mode, time scaling
- [ ] NPC system — perception, memory, reasoning, action pipeline via agnosai + bhava
- [ ] Deterministic replay — frame recording, playback, seed management, input logs
- [ ] Scene format — TOML scene definition, entity templates, prefabs
- [ ] WASM scripting — script loading, hot reload, sandboxed execution via kavach
- [ ] Visual editor — scene editing, entity inspector, simulation controls (egui)
- [ ] Multiplayer — networked sessions via majra
- [ ] kiran integration — engine bridge for rendering, ECS, audio
- [ ] impetus physics integration — rigid body simulation, collision

## Future

- [ ] Training harness — headless batch runs for RL agent training
- [ ] Scenario DSL — declarative scenario definitions
- [ ] Replay analysis — post-hoc analysis of simulation recordings
- [ ] Multi-agent tournaments — competitive evaluation of NPC strategies
- [ ] Video export — simulation recording to video via tarang

## v1.0 Criteria

- Deterministic tick loop with headless mode
- NPC perception + memory + reasoning pipeline
- Replay record/playback with seed verification
- TOML scene format with entity templates
- kiran engine integration
- 80%+ test coverage
- Benchmark suite with regression tracking
