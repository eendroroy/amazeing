# amazeing

Build a maze, race pathfinding algorithms, or walk it yourself as the passages change. Written in Rust for the desktop, browser and command line.

[![CI](https://github.com/eendroroy/amazeing/actions/workflows/ci.yml/badge.svg)](https://github.com/eendroroy/amazeing/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/amazeing.svg)](https://crates.io/crates/amazeing)
[![License](https://img.shields.io/badge/license-AGPL--3.0-blue.svg)](LICENSE)
[![Demo videos on YouTube](https://img.shields.io/badge/YouTube-demos-FF0000.svg?logo=youtube)](docs/examples/demos.md)

[![Depth-first search builds a hexagonal maze, then A* finds a route through it.](contrib/image/hexagon_dfs_astar_manhattan.gif)](https://eendroroy.github.io/amazeing/app/)

**[Try it in your browser](https://eendroroy.github.io/amazeing/app/)** · [Download a release](https://github.com/eendroroy/amazeing/releases) · [Documentation](docs/README.md)

## Highlights

- **Build** with 32 generators and 25 cell shapes. Carve tunnels, wrap the edges or connect floors with stairs.
- **Compare** 27 solvers. Race up to nine side by side, then overlay their searches to see where they diverged.
- **Experiment** with terrain. Paint water across a shortcut and see when a longer path becomes cheaper.
- **Play** with fog and hints, feed a snake in a changing maze or watch a micromouse learn a course before its speed run.
- **Animate** each step with torchlight, trails and ripples. Export a GIF, record a video or print puzzles with answer sheets.
- **Share** a generated maze by link so someone else can try it with your solver and theme.

## Quick start

1. On **Build**, click **Generate**.
2. On **Solve**, select **BFS** and click **+ Compare another** to add **A-Star**.
3. Click **Watch** to start the race. Press **Space** to pause or resume.
4. Compare **Path** and **Visited**. Were the two routes equally long? How many cells did each explore?

## Install

For macOS, Windows or Linux, choose an available build from [Releases](https://github.com/eendroroy/amazeing/releases).
To install from source, use [Rust 1.95 or newer](https://www.rust-lang.org/tools/install) and Cargo.

```sh
cargo install --git https://github.com/eendroroy/amazeing.git amazeing
amazeing
```

## Command line

Generate a heart-shaped maze with hexagonal cells and save it as a scalable drawing.

```sh
amazeing generate --shape hexagon --outline heart --rows 41 --cols 61 --generator dfs --seed 42 -o heart.maze
amazeing export heart.maze --thin-walls -o heart.svg
```

Print six puzzles on one A4 page, followed by their solutions.

```sh
amazeing generate --rows 21 --cols 31 --generator wilson --seed 42 --count 6 --per-page 2x3 --solution -o puzzles.pdf
```

## Documentation

- [Feature guide](docs/guide.md) · [Worked examples](docs/examples/README.md)
- [App controls and shortcuts](docs/reference/gui.md) · [CLI reference](docs/reference/cli.md)
- [Algorithms](docs/reference/algorithms.md) · [Shapes](docs/reference/shapes.md) · [Themes](docs/reference/themes.md)

## Contributing

[Report a bug or suggest a feature](https://github.com/eendroroy/amazeing/issues/new/choose).
For pull requests, see [Contributing](CONTRIBUTING.md) and the [developer guide](docs/development/README.md).
Please follow the [code of conduct](CODE_OF_CONDUCT.md) and [report security issues privately](SECURITY.md).

## License

amazeing is licensed under the [GNU AGPL-3.0](https://www.gnu.org/licenses/agpl-3.0.html). See [LICENSE](LICENSE).
