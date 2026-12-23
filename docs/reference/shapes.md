# Shapes

[Documentation](../README.md)

A shape is the form of a maze's cells. Amazeing has 25 shapes in five families: 5 Regular, 4 Bricks and weaves,
6 Tilings, 6 Pentagons and duals and 4 Round and irregular. On the command line the default is `square`.

## Choosing a shape

- **In the app:** choose a **Shape** on Build ([app guide](gui.md)).
- **From the command line:** `--shape <NAME>` on `build` and `generate`, with the names below.
  `amazeing list shapes` lists them with their family.

  ```sh
  amazeing generate --shape cairo --rows 20 --cols 20 -o cairo.maze
  ```

Some options work on some shapes only; the [algorithms guide](algorithms.md) says why and what else each needs:

- **Wrap** (cylinder or torus): square, hexagon and triangle. See [wrapped grids](algorithms.md#wrapped-grids).
- **Floors**: flat square and hexagon grids. See [floors](algorithms.md#floors).
- **Weave**: flat square and hexagon grids. See [weave crossings](algorithms.md#weave-crossings).
- **Symmetry**: every shape but `voronoi`, some only one way. See [symmetric mazes](algorithms.md#symmetric-mazes).
- **Generators**: most work on every shape. Those that link rooms (`recursive-division`, `eller`, `wilson`, `roman`
  and others), and `cellular` and `mazectric`, need a square grid; `classical` a square or circular one, `chartres`
  a circular one. The [Limits column](algorithms.md#generators) lists each.

## The shapes

Each picture is a 10 by 10 maze in the shape, made by depth-first search, with the route between its two farthest
ends drawn in. The pictures come from `amazeing shape-preview` (`cargo shapes` in the repository).

### Regular

One or two regular polygons, every cell alike or nearly.

#### `triangle`

Equilateral triangles, pointing up and down in turn. Each cell has 3 neighbours.

![triangle](../assets/shapes/triangle.svg)

#### `square`

The classic grid. Each cell has 4 neighbours. Every [generator](algorithms.md#generators) but `chartres` works on it.

![square](../assets/shapes/square.svg)

#### `rhombus`

Squares turned on their corners, in diamond rows. Each cell has 4 neighbours.

![rhombus](../assets/shapes/rhombus.svg)

#### `hexagon`

Hexagons in offset rows. Each cell has 6 neighbours.

![hexagon](../assets/shapes/hexagon.svg)

#### `octagon-square`

Octagons with small squares in the gaps between them (the truncated square tiling). An octagon has 8 neighbours,
a square 4.

![octagon-square](../assets/shapes/octagon-square.svg)

### Bricks and weaves

Rectangles and squares laid like bricks, tiles or cloth.

#### `brick`

Rectangles in rows, each row shifted half a brick. Each cell has 6 neighbours.

![brick](../assets/shapes/brick.svg)

#### `herringbone`

Rectangles laid at right angles in a zigzag, as in a wood floor. Each cell has 6 neighbours.

![herringbone](../assets/shapes/herringbone.svg)

#### `pythagorean`

Large and small squares, each small square held between four large ones.

![pythagorean](../assets/shapes/pythagorean.svg)

#### `basketweave`

Pairs of rectangles, the pairs turning a quarter turn from one to the next, as in woven cane.

![basketweave](../assets/shapes/basketweave.svg)

### Tilings

Mixes of regular polygons that meet the same way at every corner.

#### `elongated-triangular`

Rows of squares between rows of triangles.

![elongated-triangular](../assets/shapes/elongated-triangular.svg)

#### `trihexagonal`

Hexagons, each ringed by triangles that join it to the next.

![trihexagonal](../assets/shapes/trihexagonal.svg)

#### `snub-square`

Squares at two angles, with triangles between them.

![snub-square](../assets/shapes/snub-square.svg)

#### `rhombitrihexagonal`

Hexagons, squares and triangles.

![rhombitrihexagonal](../assets/shapes/rhombitrihexagonal.svg)

#### `snub-hexagonal`

Hexagons, each in a pinwheel of triangles.

![snub-hexagonal](../assets/shapes/snub-hexagonal.svg)

#### `truncated-trihexagonal`

Dodecagons (12 sides), hexagons and squares: the shape with the largest cells.

![truncated-trihexagonal](../assets/shapes/truncated-trihexagonal.svg)

### Pentagons and duals

Pentagons, kites and triangles: the tilings made by swapping the faces and corners of the ones above.

#### `cairo`

Pentagons, four to a cross, like the street tiles of Cairo.

![cairo](../assets/shapes/cairo.svg)

#### `floret-pentagonal`

Pentagons in six-petalled flowers.

![floret-pentagonal](../assets/shapes/floret-pentagonal.svg)

#### `deltoidal`

Kites, six meeting in each hexagon.

![deltoidal](../assets/shapes/deltoidal.svg)

#### `tetrakis-square`

Squares, each cut corner to corner into four right triangles.

![tetrakis-square](../assets/shapes/tetrakis-square.svg)

#### `prismatic-pentagonal`

House-shaped pentagons in rows, the rows pointing up and down in turn.

![prismatic-pentagonal](../assets/shapes/prismatic-pentagonal.svg)

#### `kisrhombille`

Right triangles, twelve to each hexagon, fanning out from its centre.

![kisrhombille](../assets/shapes/kisrhombille.svg)

### Round and irregular

Shapes that are not a repeating grid.

#### `circular`

A centre cell inside rings of wedge-shaped cells; a ring doubles its cells once they grow too wide. Rows are rings,
counted from the centre, and columns go clockwise from twelve o'clock. The labyrinth generators
[`classical`](algorithms.md#classical) and [`chartres`](algorithms.md#chartres) work on it.

![circular](../assets/shapes/circular.svg)

#### `voronoi`

Irregular cells, each the area nearest one of a set of scattered points. The seed places the points, so the same
seed gives the same cells.

![voronoi](../assets/shapes/voronoi.svg)

#### `penrose`

Thick and thin rhombi that cover the plane with no repeating period: no shift of the whole tiling lands it on itself,
though small patches of it recur throughout.

![penrose](../assets/shapes/penrose.svg)

#### `ammann-beenker`

Squares and 45° rhombi form an eightfold aperiodic tiling. Its pattern does not repeat, and its mixture of tile shapes
gives it a different maze-cell graph from Penrose.

![ammann-beenker](../assets/shapes/ammann-beenker.svg)

## Redrawing the pictures

```sh
cargo shapes                                     # every shape -> docs/assets/shapes/<name>.svg
amazeing shape-preview cairo --here              # -> ./cairo.svg
amazeing -C assets/theme/paper-day.toml shape-preview -o out/shapes
```

The pictures use the default theme, or the one given with `--colors`. The maze, its size and its seed are fixed, so
a shape draws the same picture until its geometry changes.
