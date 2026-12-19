# Machining

A small Rust command-line tool that generates **G-code** for a CNC mill from
**DXF** drawings or from simple, scripted toolpaths. It can contour (root) DXF
geometry, surface rectangular areas, and surface annular (ring) areas. The
generated program is written to standard output, so it can be redirected
straight to a file.

## Features

- **DXF contouring (`mill root`)** — loads lines, splines, polylines,
  light-weight polylines, vertices, arcs, circles and MLines, optionally
  filtered by DXF layer, then chains contiguous entities into continuous paths.
- **Rectangular surfacing (`mill rect`)** — generates a clockwise rectangular
  spiral with a configurable step-over.
- **Ring surfacing (`mill ring`)** — generates concentric circular passes
  linked by arcs, between a minimum and maximum radius.
- **Multi-pass depth cuts** — split a total cutting depth into equal passes
  (`--deep-per-race`).
- **Scripting (`script`)** — describe several operations in one JSON or YAML
  file, get the JSON Schema for editor validation, and render a single program.

## Requirements

- A recent Rust toolchain (the crate uses the **2024 edition**).
- A [Dev Container](.devcontainer/) definition is included for VS Code if you
  prefer a ready-to-use environment.

## Build

```sh
cargo build --release
```

The binary is then available at `target/release/machining`. The examples below
use `cargo run --quiet -- ...` instead; run them from the repository root so
that relative DXF paths such as `testdata/rectangle.dxf` resolve correctly.

## Usage

```text
machining <COMMAND>

Commands:
  mill     Generate a milling program
  script   Run or inspect a script file
```

### Milling options

These options are shared by all `mill` subcommands and can be placed before or
after the subcommand:

| Option | Default | Description |
| --- | --- | --- |
| `-f, --feed <FEED>` | `800` | Feed rate (the CLI help labels it "m/s") |
| `-d, --deep <DEEP>` | `1` | Total cutting depth in mm |
| `--deep-per-race <DEEP_PER_RACE>` | none | Depth in mm per pass; when omitted, the cut is done in one pass |
| `--security-z <SECURITY_Z>` | `5` | Safe Z height in mm used between paths |

#### Root a DXF file

```sh
cargo run --quiet -- mill root --dxf testdata/rectangle.dxf \
    --deep 2 --deep-per-race 0.5 --accuracy 0.1
```

| Option | Default | Description |
| --- | --- | --- |
| `--dxf <DXF>` | required | DXF file to load |
| `-l, --layers <LAYERS>` | none | Only keep entities from these layers (repeatable) |
| `--accuracy <ACCURACY>` | `0.1` | Maximum gap in mm between two entities to consider them connected |

Entities whose endpoints are closer than `accuracy` are joined into a single
path, and each entity is automatically reversed when needed so the path flows
continuously. Every path starts and ends with a rapid move to the security Z
height.

Try the other sample drawings in `testdata/` (`arc.dxf`, `baloon.dxf`,
`points.dxf`, `polyline.dxf`, `spline.dxf`, `square.dxf`, ...).

#### Surface a rectangle

```sh
cargo run --quiet -- mill rect --rect '10,5,5,12' --step-over 2 --deep 1
```

| Option | Default | Description |
| --- | --- | --- |
| `--rect <RECT>` | required | Rectangle as four numbers: origin `x, y`, then `width, height` |
| `--step-over <STEP_OVER>` | `2` | Spacing between passes in mm |

The rectangle parser extracts the first four numbers from the string, so
formats such as `"10,5,5,12"` or `"(10, 5) (5, 12)"` both work.

#### Surface a ring

```sh
cargo run --quiet -- mill ring --min-radius 5 --max-radius 20 --step-over 2
```

| Option | Default | Description |
| --- | --- | --- |
| `--min-radius <MIN_RADIUS>` | required | Inner radius in mm |
| `--max-radius <MAX_RADIUS>` | required | Outer radius in mm |
| `--step-over <STEP_OVER>` | `2` | Radial spacing between passes in mm |

Radii are normalized (signs and order do not matter) and the final pass is
always exactly at `max_radius`.

### Scripting

A script combines any number of `root`, `rect` and `ring` commands into one
program, with shared milling settings. Files are parsed as JSON first, then as
YAML, regardless of their extension.

Get the JSON Schema (useful for editor completion and validation):

```sh
cargo run --quiet -- script schema > machining.schema.json
```

Run a script:

```sh
cargo run --quiet -- script run --filename job.json > job.nc
```

| Option | Default | Description |
| --- | --- | --- |
| `--filename <FILENAME>` | required | JSON or YAML script to load |
| `--accuracy <ACCURACY>` | `0.1` | Minimum distance in mm between two points (used when approximating splines) |

Top-level fields use `camelCase` (`deepPerRace`, `securityZ`); command fields
use `snake_case` (`step_over`, `min_radius`, `max_radius`). Unknown fields are
rejected. `feed` and `commands` are required; `deep` (1 mm), `deepPerRace`
(none) and `securityZ` (5 mm) are optional. In commands, `accuracy` (0.1 mm)
and `step_over` (2 mm) are also optional. The schema additionally documents
that numeric depths, radii, accuracies and step-overs must not be negative.

Example JSON:

```json
{
  "feed": 800,
  "deep": 1,
  "deepPerRace": 0.5,
  "securityZ": 5,
  "commands": [
    { "root": { "dxf": "testdata/rectangle.dxf", "accuracy": 0.1 } },
    { "rect": { "rect": { "x": 0, "y": 0, "width": 40, "height": 30 }, "step_over": 2 } },
    { "ring": { "min_radius": 5, "max_radius": 20, "step_over": 2 } }
  ]
}
```

The equivalent YAML uses YAML tags to select each command type:

```yaml
feed: 800
deep: 1
deepPerRace: 0.5
securityZ: 5
commands:
  - !root
    dxf: testdata/rectangle.dxf
    accuracy: 0.1
  - !rect
    rect:
      x: 0
      y: 0
      width: 40
      height: 30
    step_over: 2
  - !ring
    min_radius: 5
    max_radius: 20
    step_over: 2
```

## Generated G-code

Every program starts with absolute positioning (`G90`), millimeter units
(`G21`), a short pause (`G4 P1000`) and a rapid move to the security height.
Each toolpath then rapids to its start, plunges at the requested feed, cuts at
a negative Z depth, and retracts to the security height. Lines are numbered
(`N0001`, `N0002`, ...) and consecutive duplicate instructions are removed.
Depth passes are emitted in increasing depth order, and the program ends by
returning to `X0 Y0` at the security height.

For example:

```sh
cargo run --quiet -- mill rect --rect '10,5,5,12' > rectangle.nc
```

> Always inspect and simulate the generated G-code before running it on a
> machine: feeds, depths and units must match your setup and tool.

## Project layout

```text
src/
  main.rs           CLI definition and command dispatch
  entities/         DXF loading and path chaining
  gcode/            G-code instructions, programs and per-entity toolpaths
  geometry/         Rectangles, rings and surface definitions
  script/           JSON/YAML script model and schema
testdata/           Sample DXF drawings
```

## License

No license has been specified yet.
