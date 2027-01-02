# Creatures

With the bundle `joshua-creatures` an NPC can live by its instincts: it gets hungry and looks for food, flees from what it fears, rests, seeks company and looks at what is new. The instincts are those of
[jantu](https://github.com/MacCracken/jantu). Nobody writes a script for it.

## A game with a deer

It lists `dist/jantu.cyr` of jantu 2.2.0 or later and `dist/joshua-creatures.cyr`, behind `dist/joshua.cyr`, and behind `dist/joshua-feelings.cyr` if it has that as well. [tests/consumer_creatures.cyr](../../tests/consumer_creatures.cyr) is
a whole program.

```cyr
var t, v = joshua_entity_tag(berries, JOSHUA_FOOD, &err);          # what can be eaten has a tag
t, v = joshua_creature_new(&err);
var deer: *JoshuaCreature = joshua_creature_of(v);
joshua_creature_set_drive(deer, JNT_INSTINCT_TYPE_HUNGER, 0.9);

# In each tick, in front of joshua_simulation_tick_npcs:
t, v = joshua_creature_act(deer, npc, sim, &err);
```

The NPC has the strategy `joshua_reasoning_strategy_random`, which listens to what is decided for it. One with a script or with rules doesn't, and a creature for it is an error.

## What it does

Each instinct has a drive from 0, for having had enough, to 1. It does something about one that has reached 0.4, until that is below 0.2, and the most urgent one comes first.

| Drive | Grows in each second by | What it does | And then |
|---|---|---|---|
| hunger, thirst | 0.06 | goes to the nearest entity with the tag `food` or `water` | eats or drinks: −0.5 in each second |
| fear | at once to 0.8 with a threat in sight | see below | −0.2 in each second without one. Until then it hides |
| rest | 0.03 | stays where it is | −0.2 in each second |
| curiosity | 0.02 | goes to the nearest thing that it doesn't know | looks at it: −0.4 at once. It remembers the last 64 |
| company | 0.02 | goes to the nearest NPC | −0.3 in each second within 4 units |
| aggression | – | goes to the nearest NPC or player | fights: −0.5 in each second |

It is close enough to eat, to fight or to look at something within 1.5 units. When it doesn't see what it wants, it wanders around, 4 to 12 units at a time. What there is no way to is left out for 60 ticks, and as long as it is on its way to something else, so
a deer doesn't starve at a fence beside other berries.

**Threats** are entities with the tag `threat`, projectiles and, with `joshua-feelings`, whoever the NPC dislikes. What it does about them depends on its aggression and on `agility`, `relative_size` and `dominance`: it runs 15 units
away, more from those that are near, or fights the nearest one, or stays and doesn't move.

`survival` says how it is: thriving, stable, stressed, threatened, fleeing, fighting or freezing.

## What the game hears

Eating, drinking and fighting are `JOSHUA_ACTION_INTERACT` with the ID of the other entity, which `joshua_entity_id_from_text` reads. What happens to that one is up to the game. It hears of it once, when it begins, and again only after the
creature has done something else. Whoever wants to know whether it still goes on looks at `npc.last_action`.

## Time, chance and saving

All drives go by the time of the simulation, at any tick rate, and are exact: hunger of 0.5 is 0.8 after five seconds. Where a creature wanders to is drawn from the simulation's random numbers, in the order in which creatures act. So a game lets them act in
the same order in every run.

A creature is saved by `joshua_creature_to_json`, beside its NPC and the simulation. All three loaded again go on in the same bits.
