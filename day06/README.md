# Day 6: Grafeo

Solved with GQL queries in the browser at [ide.grafeo.dev](https://ide.grafeo.dev).

## Load the input

```bash
uv run day06/loader.py
```

This reads `input.txt` and writes `load.gql`: one `INSERT` with every light as a `:Light` node and every wire as a `:WIRE` edge. Import it in the IDE using the "Import snapshot" button under the Data header.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="ide_load_dark.png">
  <img src="ide_load_light.png" alt="Grafeo IDE after importing load.gql: 1,681 Light nodes and 3,280 WIRE relationships in the graph view">
</picture>

## Part 1

Find the corners: the lights with the fewest connections.

```gql
MATCH (a:Light)-[e:WIRE]-(b:Light)
RETURN a.id AS light_id, count(e) AS connections
ORDER BY connections ASC
LIMIT 15;
```

Find the center: the light 40 wires away from all four corners.

```gql
MATCH ANY SHORTEST (c1:Light {id: 417})-[:WIRE]-{40}(mid:Light),
      ANY SHORTEST (c2:Light {id: 725})-[:WIRE]-{40}(mid),
      ANY SHORTEST (c3:Light {id: 1154})-[:WIRE]-{40}(mid),
      ANY SHORTEST (c4:Light {id: 1505})-[:WIRE]-{40}(mid)
RETURN mid.id AS center_light_id;
```

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="ide_query_dark.png">
  <img src="ide_query_light.png" alt="Grafeo IDE running the center query, result: center_light_id 770">
</picture>

## Part 2

Measure each corner's distance to lights 1, 2, 3 and 2026, to work out which corner is which.

```gql
MATCH p1 = ANY SHORTEST (c:Light)-[:WIRE]-{1,80}(a1:Light {id: 1})
WHERE c.id IN [417, 725, 1154, 1505]
MATCH p2 = ANY SHORTEST (c)-[:WIRE]-{1,80}(a2:Light {id: 2})
MATCH p3 = ANY SHORTEST (c)-[:WIRE]-{1,80}(a3:Light {id: 3})
MATCH pt = ANY SHORTEST (c)-[:WIRE]-{1,80}(target:Light {id: 2026})
RETURN c.id AS corner_id,
       path_length(p1) AS d_to_1,
       path_length(p2) AS d_to_2,
       path_length(p3) AS d_to_3,
       path_length(pt) AS d_to_2026;
```

Then place light 2026 from its distances to the bottom-left (1154) and bottom-right (417) corners.

```gql
MATCH p_bl = ANY SHORTEST (bl:Light {id: 1154})-[:WIRE]-{1,80}(target:Light {id: 2026})
MATCH p_br = ANY SHORTEST (br:Light {id: 417})-[:WIRE]-{1,80}(target)
RETURN 20 + (path_length(p_bl) - path_length(p_br) + 40) / 2 AS x,
       26 + (path_length(p_bl) + path_length(p_br) - 40) / 2 AS y;
```
