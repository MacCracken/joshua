# Conflicts with 0.2.0

Every place that is known where Rust 0.2.0 gives something else than exact mathematics or its own documentation, with both values. Accuracy wins ([0003](../adr/0003-one-error-limit.md)). A row that changes what a game does, and
not only digits, needs the maintainer's word before it is built.

"Exact" comes from the [oracle](../guides/oracle.md). The values of 0.2.0 are worked out from its formulas, in its order, in f64 and f32 (`scripts/oracle/old.py`). The Rust code was not run. What no formula shows was read in the code.

**State, 2027-01-01**: the sweep of phase 0.5 is done. The maintainer has accepted section A as it was proposed ("Accept all"); the others follow from the rule that was accepted with the plan (D6). New rows are added in the phase that finds them. None waits for an answer.

**Built so far**: C3 and C6, and how a setting is read (phase 1.1); C5, C19, C20, C21 and C23 (phase 2.1); C8, C24 and C25 (phase 3.1); C26, C27 and C28 (phase 3.2); C1, C12, C15, C16, C18, C29, C30 and C31 (phase 4.1); C32 and C33 (phase 4.2); C13, C34 and C35 (phase 5.1); C11, C14, C36, C37 and C38 (phase 6.1); C7, C39, C40 and C41 (phase 6.2); C2, C42 and C43 (phase 6.3). C4 and C22 are gone with PCG32: random numbers are tyche's since 3.1 (D15).

## A. What a game does changes: decided by the maintainer, 2027-01-01

### Settings: what does 0.1 mean? (C2, C9, C13)

The f64 that is nearest to 0.1 is a little more than 1/10, and the one for 0.3 a little less than 3/10. Taken to the last digit, a grid with cells of "0.1" is not the grid that somebody meant.

| # | Call | Rust 0.2.0 | By the f64 | As it is written |
|---|---|---|---|---|
| **C2** | `world_to_grid`, x = 101.5, cells of 0.1 | 1015 | 1014 | 1015 |
| | whole places from −1000 to 1000, cells of 0.1: how many are in another cell than the decimals say | 0 | 1000 | 0 |
| | the same with cells of 0.7 | 26 | 142 | 0 |
| **C9** | physics in steps of 0.01 s, after 114 ticks at 60 Hz | 190 | 189 | 190 |
| | a step of `dt()` at 11 Hz: steps in the first tick. It is the same at 83 of the rates from 1 to 240 | 1, by a tolerance of 10⁻⁶ steps | 0 | – |
| **C13** | `EditorState::snap`, 0.3 on a grid of 0.1 | 0.30000000000000004 | 0.30000000000000004 | 0.3 |
| | tenths up to 100 that such a grid moves, though they are on it | 352 | 352 | 0 |
| **C1** | walking 3 units at 0.3 units/s and 60 Hz arrives in tick | 601 | 601 | 600 |
| | walking 7 units at 0.7 units/s | 600 | 601 | 600 |

**Decided: a setting is the decimal that is written**, which is the shortest one that names its f64. That holds for the size of cells, the spacing of a grid, speeds, radii, half-lives, the scale of time and the length of a step of physics.
Places and whatever else a run works out are taken as the numbers that they are. And physics makes one step for each tick unless a game asks for something else, so that nobody has to pass a rounded 1/60.

*Costs*: a setting is turned into a fraction once, when it is set. Where a number is next to an edge, the decision is made with whole numbers, which takes longer. kiran has answered the same question otherwise: there the f64 counts, and beside it
there is a call that takes whole numbers.

### Feelings that grow with the tick rate (C14)

| # | Case | 20 Hz | 60 Hz | 144 Hz |
|---|---|---|---|---|
| **C14** | joy of an NPC after 0.2 s beside a friend, from 0 | 0.2 | 0.6 | 1.0 |

In each tick a friend in sight gives 0.05 of joy and trust, a rival 0.1 of arousal, somebody unknown 0.02 of interest, and a projectile up to 0.4 of arousal. Feelings *fade* by time, and a test of 0.2.0 holds them to it ("emotions fade at the pace of
the simulation"). Drives go by time as well ("drives grow with time and not with ticks").

**Decided: they grow by time, as fast as now at 60 Hz**: joy by 3 each second, and so on. *Costs*: a game at another rate than 60 Hz has other feelings than before. At 60 Hz nothing changes.

### Small rules (C15 to C18)

| # | Case | Rust 0.2.0 | Decided |
|---|---|---|---|
| **C15** | Who hears what is said. A listener is 50.04 units away, hears as far as 50, and comes nearer by 0.05 in this tick | It depends on the order of the list: who stands in it before the speaker has moved already, and hears it. Who stands behind doesn't | Everybody is where they were when the tick began, as for seeing. The listener doesn't hear it, whatever the order |
| **C16** | An NPC near an entity of the kind `Trigger`, "an invisible zone that fires events" | Sees it, remembers it ("Saw: trap(3.0m)"), tells the language model, and curious creatures walk up to it | Doesn't see it |
| **C17** | `step_physics` while the simulation is paused, or is over | Physics goes on, and things fall. `step` and `tick_npcs` return an error | An error as well |
| **C18** | "Ticks after which an NPC tries again to get where it could not": 60 | Tries again when its age is a multiple of 60, so after 1 to 60 ticks. NPCs that began together all look for a way in the same tick | 60 ticks after it has tried |

### Corners of random numbers (C3, C4, C6)

| # | Call | Rust 0.2.0 | Decided |
|---|---|---|---|
| **C3** | `rand_range(10, 10 + 2⁻²⁰)`, the largest draw | the upper end, which the documentation excludes | the largest number below it. Ranges such as 0 to 1, 0 to 2π or −100 to 100 never reach their end, and don't change |
| **C4** | `next_normal`, a first draw of 0 | 37.17. The next smallest draw gives at most 6.66 | 6.76: a draw of 0 stands for everything from 0 to 2⁻³², and its middle is taken. It happens once in 4 billion draws. **Gone with 3.1**: tyche's normal numbers come from a point in a circle, and none is further than 12.01 from 0 |
| **C6** | `rand_range(-1e308, 1e308)` | infinite | the number in between |

## B. The same answer, more exactly (D6)

What a game does changes at the edge, and only there, or in the last digits.

| # | Call | Rust 0.2.0 | Exact | Cause |
|---|---|---|---|---|
| **C1** | an NPC walks 0.5 units at 3 units/s and 60 Hz | after 10 ticks at 0.49999999999999994, arrives in tick 11 | at 0.5 in tick 10 | the place is added up. One tick late in 2,954 of 6,000 distances and speeds tried |
| **C7** | hunger of 0.5 after 300 ticks | 0.7999961 | 0.8 | a sum in f32: 65 ulp, up to 17,000 in the sweep |
| **C8** | `sim_time`, tick 3 at 20 Hz | 0.15000000000000002 | 0.15 | the length of a tick is rounded before it is multiplied. Mostly within 1 ulp |
| **C10** | `sync_world` takes stale entities out of kiran | in the order of a hash table, which is another in every run | in the order of the world | read, not run. What kiran numbers anew afterwards depends on it |
| **C11** | a joy of 0.8 with a half-life of 300 s, after 300 s | 0.40002063 | 0.4 | f32, tick after tick, with the time cut to whole microseconds. The port keeps the mood of its last change and the ticks since, and asks bhava for what is left, rounded once. bhava has that call since 3.2.2, at the maintainer's word; its `apply_decay` gives 0.4000000000002755 |
| **C12** | the yaw of an NPC that walks exactly towards +Z | −π | π | half a turn has two names. −π comes from a negative zero |
| **C19** | somebody at (4.8, 1.6, −2.4), and a radius of 5.6 | is not seen, but hears and is infected by moods | one answer for all three: within, with 5.6 as it is written. By its f64 they would be a hair outside | two ways to ask the same question: the squares, and the root |

Digits alone, in 1,500 random calls of the sizes that a game has, with settings as they are written:

| Function | Past 1 ulp | Worst |
|---|---|---|
| `next_f64_range` | 197 | 95 ulp |
| `next_normal` | 670 | 9,012 ulp, near 0 |
| `Entity::distance_to` | 20 | 1.5 ulp |
| `dt`, `sim_time` | 3, 21 | 1.2 and 1.4 ulp |
| `EditorState::snap` | 5 | 1.3 ulp |
| `grid_to_world` | 155 | 29 ulp |
| `NavPath::new`, the length | 65 | 1.8 ulp |
| a creature's place to wander to, to flee to | 183, 367 | 2,714 and 191 ulp, near 0 |
| a rotation as a quaternion, and back | 903, 902 | 203 and 168 ulp, near 0 |

Near straight up or down the pitch that comes back is off in the eighth digit: 1.5707963057 for π/2 = 1.5707963268.

Without any difference: the random numbers themselves, `next_f64`, `next_f32`, the IDs of a seed, who is within a radius, when a waypoint is reached, whether a creature goes on fleeing, and places of nested entities.

## C. Lost to overflow or underflow, although the result fits

| # | Call | Rust 0.2.0 | Exact |
|---|---|---|---|
| **C5** | `query_radius`, an entity at 1e200 and a radius of 1e160 | found | not found |
| | an entity at 1e−170 and a radius of 1e−200 | found | not found |
| **C20** | `distance_to`, places some 1e165 apart | infinite | 3.5e165 |

## D. Not conflicts, and noticed on the way

- **Numbers without a source**: how fast creatures get hungry, tired and bored, how near they have to be to eat, how far they flee, how much a friend cheers up, and how much of a mood is caught. They are ported as they are. Better ones can come from ethology and psychology after 1.0.0.
- **Physics isn't saved with a simulation.** One that is saved in the middle and has bodies doesn't go on exactly as the original would. impetus can write its world, so this can be added after 1.0.0.
- **The rotation that `sync_world` hands to kiran** was not swept: it goes through f32 sines of a library. It is exact in the port.

## E. Found in phase 1.2

| # | Case | Rust 0.2.0 | joshua 1.0.0 |
|---|---|---|---|
| **C21** | Something whose place is no number, or infinite, is saved | It is saved as `null`, without a word. Loading it then fails: "invalid type: null, expected f64". bayan writes `null` as well, as serde_json does | **Decided by the maintainer, 2027-01-01**: saving it is an error that says so, before bayan gets to write it. A game hears of it at once, and gets no file. It is built with the first type that has a place (2.1), and holds for every f64 that is saved |
| **C22** | A saved generator whose `inc` is even, which none that joshua has made can be. PCG needs an odd one: with an even one the draws repeat much sooner | It is loaded, and gives bad numbers | **Gone with 3.1**: tyche's generator has no `inc`. A file that has one is from 0.2.0, and refused: its `state` would be taken for tyche's, and the run would go on with other numbers |
| **C23** | A property whose value is nested so deep that nobody can load it again. A document may have 127 levels, for serde_json and for joshua. Around a property a world puts 4 of them, a recording and a simulation 5, a message with a snapshot 6, and a player 7 around the payload of an event | It is saved or sent, and can't be read: "recursion limit exceeded" | **Decided by the maintainer, 2027-01-01**: an error when the property is set, as in C21. The most is 120 levels, which can be read wherever joshua writes them, and holds for loading an entity as well. A world of 0.2.0's with a property of 121 to 123 levels, which 0.2.0 itself could still load, is refused |
| **C24** | A saved simulation that is running or paused, although it has had its last tick, such as 100 of at most 100. joshua never writes one | It is loaded, and runs one tick more than it may | **Decided by the maintainer, 2027-01-01**: loading it is an error that says so |
| **C25** | `run_ticks(0)`, and `run_to_completion` with a limit of 0 ticks, while the simulation isn't started or is paused. The documentation calls that an error | An empty list | **Decided by the maintainer, 2027-01-01**: an error, as documented |
| **C26** | A recording of 0.2.0, whose version is 1. Since random numbers are tyche's, the same seed gives other numbers | Its inputs, run again, give another run, and nobody is told | **Decided by the maintainer, 2027-01-01**: joshua's recordings have version 2, and no other is read |
| **C27** | A recording that contradicts itself: an input that says another tick than the frame that it is in, or a rate or a scale of time with which no simulation runs, such as 0 | It is finished and loaded | **Decided by the maintainer, 2027-01-01**: an error that says what doesn't fit, when it is finished and when it is loaded. The recorder keeps its frames, so that the game can put it right |
| **C28** | A saved player that stands at a tick which its recording doesn't reach, such as 999 of 100. joshua never writes one | It is loaded, and counts as finished. `seek` to the same tick is an error | **Decided by the maintainer, 2027-01-01**: loading it is the same error |
| **C29** | An NPC remembers when it sees others than before, but not when the last one goes: its memory ends with "Saw: stranger(3.0m)" | Nothing | **Decided by the maintainer, 2027-01-01**: it remembers "Saw: nothing", once |
| **C30** | An NPC is told to go where it stands already, as by a rule that holds on. "What an NPC begins is emitted. Going on is not" | It looks for a way and emits the event in every tick, 60 times a second | **Decided by the maintainer, 2027-01-01**: nothing begins. Pushed away, it goes back, which is one event |
| **C31** | A rule that says or does something and holds on | In every tick: everybody around remembers it 60 times a second, and a memory of 100 is full after two seconds | **Decided by the maintainer, 2027-01-01**: with rules, the same words or the same deed as in the tick before are no new beginning. Scripts, and what a game decides, repeat whenever they say so |
| **C32** | A word in a scene that joshua doesn't know, such as `postion = [5, 0, 0]` | Passed over without a word: the chair stands at the origin | **Decided by the maintainer, 2027-01-01**: the scene is refused, with the word and where it stands. What is a game's own goes into `properties`. In what programs save, such as simulations and recordings, such words are passed over as before |
| **C33** | Scenes in CYML, which 0.2.0 doesn't have (D12) | – | **Decided by the maintainer, 2027-01-01**: each `[[entries]]` is an entity, or a template with `entry = "template"`, and the text below its `---` is the personality of its `npc`. kiran's own CYML scenes have another layout, and there the text is a note for people |
| **C34** | Several entities are moved together while places snap to the grid: a table at 0 and a chair at 0.6, by 1 on a grid of 1. "Move all selected entities by a distance" | Each snaps by itself: the table to 1 and the chair to 2. They are 1.0 apart then | **Decided by the maintainer, 2027-01-01**: the one that was selected first goes to the grid, and the others move exactly as far as that one. A command that names a place for each snaps each, as before |
| **C35** | Whether there is something to save, after somebody has only clicked on an entity. "Selecting counts as well" | Yes | **Decided by the maintainer, 2027-01-01**: no. Only a command that has changed an entity or its NPC counts, and a new template. One that leaves all as it is doesn't either |
| **C36** | How fast a mood spreads. A joy of 0.8, and a friend with an affinity of 0.7: the friend's joy after 0.1 s | By the tick: 0.10 at 20 Hz, 0.34 at 60, 1.0 at 144 | **Decided by the maintainer, 2027-01-01**: by time, as at 60 Hz: 0.31, 0.34 and 0.35. `joshua_simulation_apply_mood_contagion` takes the simulation for that. That less than 0.01 isn't felt is a rule for a tick at 60 Hz, at any rate |
| **C37** | How long a tick is for feelings, in a simulation of 20 Hz | A 60th of a second, unless the game has told each NPC: `with_tick_secs` | **Decided by the maintainer, 2027-01-01**: as long as the simulation's. An NPC's own `tick_secs` counts where it is ticked alone |
| **C38** | A mood that is caught from several others, one of them a rival | Added up one by one, and cut at −1 and 1 after each: another order of the list gives another sum | **Decided by the maintainer, 2027-01-01**: the exact sum, cut at the end. The same holds for all that an NPC sees in a tick |
| **C39** | A creature that eats for 1.7 s: how often the game hears of it | In every tick: 103 times at 60 Hz, 35 times at 20. Fighting is the same | **Decided by the maintainer, 2027-01-01**: once, when it begins, as with rules (C31). `joshua_npc_go_on_with` decides something that goes on; what a game decides by `joshua_npc_decide` still begins every time |
| **C40** | A creature whose NPC has a script or rules, and so doesn't listen to what is decided for it | It gets hungry, and "eats" when its NPC happens to stand at food | **Decided by the maintainer, 2027-01-01**: an error that says so, and nothing changes |
| **C41** | The nearest food is behind a fence, and there is no way to it. Other food is a little farther away | It stands at the fence, tries again every 60 ticks, and never eats | **Decided by the maintainer, 2027-01-01**: it takes the next nearest. What there was no way to is left out for 60 ticks, and as long as it is on its way to something else. The same holds for water, company and things to look at |
| **C42** | Where a path of `find_path` begins. Cells of 1 at height 0, an NPC at (0.9, 1, 0.5) that wants to go to (1.1, 1, 0.5) | In the middle of its cell, at the height of the grid: it goes back to (0.5, 0, 0.5) first, and sinks to the ground. The path is 0.6 long, and within one cell 0. `route` leaves that point out | **Decided by the maintainer, 2027-01-01**: where the NPC stands, and at that height up to the goal. Its length is the way that is walked, 0.2. `route` gives the same |
| **C43** | A navigator with cells of size 0, or of no number | `new` warns in the log, and gives a grid of one cell, on which nearly every search finds nothing. `try_new` is an error | **Decided by the maintainer, 2027-01-01**: there is one function, and that is an error |
| **D17** | Saved NPCs that joshua never writes: more memories than there is room for, a script that has waited longer than the NPC is old, a try for a way at an age that it hasn't reached or without a place, a walk without a route, or with a speed or a clock that none has | They are loaded | Refused, by the rule for all files |
| **D17** | Saved feelings that joshua never writes: an emotion or an affinity beyond 1, a half-life that isn't above 0, the same person or the same cause twice, more than 64 causes, and a mood that isn't what its own history makes of it | They are loaded, some of them cut | Refused, by the rule for all files |
| **D17** | Saved creatures that joshua never writes: an instinct twice, a drive that isn't how it has come about, a goal that is none of its instincts, more than 64 things that it knows, or something missed at an age that it hasn't reached | They are loaded | Refused, by the rule for all files |
| **D17** | Saved paths and navigators that joshua never writes: a length that isn't that of the path, a waypoint beyond the last one, a grid whose cells have another size than the navigator's, or a cost of 0 | They are loaded, and the cost is made larger than 0 | Refused, by the rule for all files |
