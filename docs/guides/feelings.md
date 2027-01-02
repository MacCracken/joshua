# What NPCs feel

With the bundle `joshua-feelings` NPCs have moods and relationships: they are afraid of arrows, glad to see a friend, and catch each other's moods. The model is that of [bhava](https://github.com/MacCracken/bhava): six emotions
from −1 to 1, and a name for the mood that they make. Without the bundle NPCs feel nothing, and all else is the same.

## A game with feelings

It lists `dist/bhava-f64.cyr` of bhava 3.2.2 or later and `dist/joshua-feelings.cyr`, behind `dist/joshua.cyr`:

```cyr
include "lib/joshua.cyr"
include "lib/bhava-f64.cyr"
include "lib/joshua-feelings.cyr"
```

```cyr
var t, v = joshua_feelings_start(&err);                            # once, before the first tick and before NPCs are loaded

t, v = joshua_npc_record_interaction(guard, "Anna", 0.5, 0.3, &err);      # the guard likes Anna, by her name
t, v = joshua_npc_stimulate(guard, BHV_EMOTION_JOY, 0.8, tick, &err);     # and is happy now

# In each tick:
t, v = joshua_simulation_tick_npcs(sim, npcs, &err);               # moods fade, and grow by who is in sight
t, v = joshua_simulation_apply_mood_contagion(sim, npcs, &err);    # and spread among those who know each other
t, v = joshua_simulation_step(sim, &err);

if (joshua_npc_mood_state(guard) == BHV_MOOD_STATE_GUARDED) { … }
```

Every NPC feels then. Its feelings take about half a kilobyte, from its first tick on.

## What makes a mood

**It fades.** In each half-life it goes half of the way back to the baseline, which is 0 if nobody says otherwise. A half-life is 300 seconds, or what `joshua_npc_set_decay_half_life` says; `joshua_npc_set_emotional_baseline` sets how
the NPC feels in general.

**It grows by who is in sight**, by so much in a 60th of a second:

| In sight | |
|---|---|
| a projectile | arousal +0.4, trust −0.4, dominance −0.3, frustration +0.2 right here, and nothing at the edge of what is seen. When it comes into sight, the NPC remembers "Threatened by arrow at 5.0m" |
| an NPC that it likes, with an affinity above 0.1 | joy +0.05, trust +0.05 |
| one that it dislikes, below −0.1 | arousal +0.1, trust −0.1 |
| one that it doesn't know | interest +0.02 |

**It is caught.** From everybody whom an NPC has a relationship to, and who is within its radius of perception, it catches a quarter of what they feel, times the affinity. A rival's joy turns into its opposite. All shares are added up exactly,
so the order of the NPCs doesn't matter. Less than 0.01 altogether isn't felt.

**Something happens.** `joshua_npc_stimulate` changes one emotion, and `joshua_npc_apply_mood_trigger` takes a trigger of bhava's, such as `bhv64_trigger_praised`, or one of the game's own. The NPC remembers both.

All of this goes by time. A game at 20 ticks a second has the same feelings as one at 144, and a game at 60 those of 0.2.0. Time is that of the simulation, with its scale; an NPC that is ticked alone, by `joshua_npc_tick`, takes `tick_secs`.

## The rest of bhava

`joshua_npc_emotional_state` and `joshua_npc_relationships` give bhava's own records, for whatever bhava can do with them: a cause that holds an emotion until it is resolved, a snapshot for a history of moods, how far a mood is from its
baseline, relationships of a kind. A game may change them. The mood then fades from what it was changed to.

## Saving

An NPC that is saved has its feelings with it, in `emotional_state`, `relationships` and `mood_time`. Loaded again it feels the same, and goes on in the same bits.

- A program loads NPCs with feelings only if they were saved with feelings. One without the bundle passes over them, and they are gone when it saves the NPC again.
- An infinite half-life, which never fades, can't be saved: JSON has no such number. Saving it is an error. A very long one does the same.
- A file with a mood that no NPC can have, such as a joy of 7, is refused.
