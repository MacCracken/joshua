# Ways around obstacles

With the bundle `joshua-navigation` NPCs walk around walls. The ground is a grid of cells in the plane of X and Z, of which some are closed. The search is that of [raasta](https://github.com/MacCracken/raasta).

## A wall

A game lists `dist/raasta.cyr` of raasta 2.1.1 or later and `dist/joshua-navigation.cyr`, behind `dist/joshua.cyr`. [tests/consumer_navigation.cyr](../../tests/consumer_navigation.cyr) is a whole program.

```cyr
var corner: HVec3d;                                        # where cell (0, 0) begins
hvec3d_set(&corner, 0.0, 0.0, 0.0);
var t, v = joshua_navigator_new(20, 20, 1.0, &corner, &err);           # 20 by 20 cells with a side of 1
var ways: *JoshuaNavigator = joshua_navigator_of(v);
var wall: RaastaGridPos;
t, v = joshua_navigator_world_to_grid(ways, &place, &wall, &err);      # the cell that a place is in
joshua_navigator_block(ways, &wall);

# In each tick, in place of joshua_simulation_tick_npcs:
t, v = joshua_simulation_tick_npcs_on(sim, npcs, &joshua_navigator_route, ways, &err);
```

That is all. Whoever is sent somewhere, by a decision, a script, rules or as a [creature](creatures.md), goes around what is closed. An NPC to whose goal there is no way remembers it, and looks for one again after 60 ticks if it still wants to go there.

Whoever is on the way already doesn't notice a cell that is closed in front of it, and walks through. A game that closes one stops those who are on their way with `joshua_npc_walk(npc, 0, 0, &err)` and sends them again.

## What a way is like

It begins where the NPC stands and ends exactly where it wants to go. Between them it leads through the middles of cells, at the height where it began. It goes diagonally where both cells beside that step are open, so it cuts no corner. Of several ways that are as short it is
always the same one, on every target.

There is none out of a closed cell, nor into one: an NPC can't go to a chest whose own cell is closed. `raasta_nav_grid_nearest_walkable` gives the open cell that is the nearest to one, and `joshua_navigator_grid_to_world` its middle.

The side of a cell is the decimal that is written. On a grid of 0.1 the place 101.5 is in cell 1015, as one would think, and not in cell 1014, as its f64 says.

## Ground that is slow

`joshua_navigator_grid` gives raasta's grid, and all of raasta's functions for grids work on it:

```cyr
var grid: *RaastaNavGrid = joshua_navigator_grid(ways);
raasta_nav_grid_set_cost_rect(grid, 3, 1, 5, 4, 10.0);     # a swamp: each step costs as much as ten
raasta_nav_grid_block_rect(grid, 10, 0, 10, 17);           # a wall in one call
grid.allow_diagonal = 0;
```

NPCs avoid a swamp when the way around is cheaper. They don't walk more slowly in it. Places have to be turned into cells by `joshua_navigator_world_to_grid`: raasta's own function doesn't know where the grid begins, and takes a cell of 0.1 for the f32 beside it.

## A way by hand

`joshua_navigator_find_path` gives a `JoshuaNavPath` for other uses, such as drawing it, and `joshua_navigator_find_path_for_npc` one to a place or to an entity. `total_distance` is how long it is in the plane, whatever it costs. `joshua_nav_path_step` gives the next move for
somebody who walks along it, `joshua_nav_path_remaining` how many points are still to come.

## What it costs

On a map of 100 by 100 cells a way of a few steps takes 14 µs, one across the map 0.11 ms, and one that winds through all of it 2.8 ms. On a map of a million cells it can take 0.1 s, so that is for larger cells. NPCs look for a way once, when they set off.

## Saving

`joshua_navigator_to_json` saves the grid with its walls and costs. A navigator that is loaded finds the same ways. NPCs save the way that they are on themselves, and go on without a new search.
