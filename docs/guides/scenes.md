# Writing scenes

A scene says who and what is there when a game begins: where they stand, what they are, and with which personality. It is a TOML or a CYML file. Both say the
same things. CYML has room for longer texts.

A program loads one like this ([`src/scene.cyr`](../../src/scene.cyr)):

```cyr
var t, v = joshua_scene_definition_from_cyml(text, &err);          # or _from_toml
var scene: *JoshuaSceneDefinition = joshua_scene_definition_of(v);
t, v = joshua_simulation_load_scene(sim, scene, &err);             # the NPCs, for joshua_simulation_tick_npcs
```

## The same scene twice

In TOML:

```toml
name = "Gate"
description = "The north gate, at night"
seed = 1983

[[templates]]
name = "guard"
kind = "Npc"
tags = ["guard"]
properties = { armor = 3 }

[templates.npc]
personality_prompt = "You guard the gate. You are polite, and you let nobody in after sunset."
perception_radius = 30.0

[[entities]]
name = "alice"
kind = "Npc"
template = "guard"
position = [3.0, 0.0, 4.0]

[[entities]]
name = "crate"
kind = "Prop"
position = [5.0, 0.0, 0.0]
properties = { heavy = true }
```

In CYML each `[[entries]]` is an entity, or a template when it says so. The text below the `---` is the personality, without the empty lines before and after it:

```cyml
name = "Gate"
description = "The north gate, at night"
seed = 1983

[[entries]]
entry = "template"
name = "guard"
kind = "Npc"
tags = ["guard"]
properties = { armor = 3 }
npc = { perception_radius = 30.0 }
---
You guard the gate. You are polite, and you let nobody in after sunset.

[[entries]]
name = "alice"
kind = "Npc"
template = "guard"
position = [3.0, 0.0, 4.0]

[[entries]]
name = "crate"
kind = "Prop"
position = [5.0, 0.0, 0.0]
properties = { heavy = true }
```

## What can be said

Of the scene:

| Word | What it is | Left out |
|---|---|---|
| `name` | its name | has to be there |
| `description` | a text for people | empty |
| `seed` | a whole number that all chance and all IDs come from | that of the simulation |

Of an entity. A template has all of these but `position`, `rotation`, `active` and `template`:

| Word | What it is | Left out |
|---|---|---|
| `name` | its name; that of a template is used once | has to be there |
| `kind` | `"Npc"`, `"Prop"`, `"Trigger"`, `"Player"`, `"Projectile"`, or one of your own: `{ Custom = "boss" }` | has to be there |
| `position`, `rotation` | three numbers; the rotation is in radians | zeros |
| `active` | whether it takes part yet | `true` |
| `tags` | a list of texts | none |
| `properties` | whatever your game wants to know, under any name | none |
| `npc` | who it is, if it is somebody | nobody, or what its template says |
| `template` | the name of the template that it is made by | none |

Of an `npc`:

| Word | What it is | Left out |
|---|---|---|
| `personality_prompt` | who they are, for a language model. In CYML it can be the text below | has to be there |
| `perception_radius` | how far they see and hear; `inf` is everything | 50 |
| `memory_capacity` | how many memories they keep | 100 |
| `speed` | how fast they walk, in units for each second | 3 |
| `strategy` | how they decide, see below | `"Random"` |

A strategy is one of these:

```toml
strategy = "Random"                                         # waits for what the game decides
strategy = { AiDriven = { model = "" } }                    # waits for a language model, here any
strategy = { Scripted = { actions = ["Wait", { Move = { x = 1.0, y = 0.0, z = 2.0 } }, { Speak = { message = "Halt!" } }] } }
strategy = { RuleBased = { rules = [{ condition = "at night", action = "Think", priority = 5 }] } }
```

An action is `"Wait"`, `"Think"`, `{ Move = { x, y, z } }`, `{ Speak = { message } }` or `{ Interact = { target } }`. Of the rules the one with the highest
`priority` wins, which is 0 when it is left out.

## Templates

An entity with a template has that one's kind, whatever it says itself. It gets the template's tags, and its own behind them, and the template's properties, where
its own win. With an `npc` of its own it is that one alone: nothing of the template's is mixed in.

## Mistakes

A scene with a mistake is not loaded, and nothing of it is there then. The error says what is wrong and where. Lists count from 0:

- `entities[1]: there is no such word: postion`. joshua doesn't pass over words that it doesn't know. What only your game knows belongs in `properties`.
- `line 10, column 6: invalid value`
- `scene 'Gate': template 'gard' of entity 'alice' not found`

A date in `properties` is kept as its text, and `inf` and `nan` are refused there, because neither can be saved.
