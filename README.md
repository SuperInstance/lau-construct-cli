# lau-construct-cli

**Data types that render as ASCII panels, and an in-memory room deployment list, for building a PLATO construct CLI.** It is a library: there is no command, and it shows only what you give it.

A Rust library providing the data types and rendering primitives you'd need to build a CLI for the LAU Construct system. Every major type implements a `Render` trait that produces ASCII dashboard panels, making it trivial to build terminal-based status views, inspection tools, and deployment managers.

---

## What This Does

`lau-construct-cli` provides four subsystems:

1. **Status Dashboard** (`ConstructStatus`) — aggregate view of rooms, conservation, providers, and ports
2. **Room Inspector** (`ConstructInspector`) — deep inspection of individual rooms (tiles, gravity, deadband, provenance, circuits, correlations)
3. **Deployer** (`ConstructDeployer`) — deploy rooms and ensign profiles with manifest-based configuration
4. **Debugger** (`ConstructDebug`) — keep the trace steps and energy flows you record, and compare input with output

Everything renders as ASCII box-drawing panels suitable for terminal output.

---

## Key Idea

Every displayable type implements the `Render` trait:

```rust,ignore
pub trait Render {
    fn render(&self) -> String;  // Returns ASCII dashboard string
}
```

This means you can compose complex dashboards by nesting rendered panels. A `ConstructStatus` renders a full dashboard by embedding the rendered output of each `RoomStatus`, `ConservationStatus`, `ProviderStatus`, and `PortStatus`.

---

## Install

```toml
[dependencies]
lau-construct-cli = "0.2"
```

Or:

```sh
cargo add lau-construct-cli
```

### Requirements

- Rust 2021 edition or later
- `serde` (transitive)

---

## Quick Start

```rust
use lau_construct_cli::{
    ConstructStatus, ConservationStatus, RoomStatus,
    EnsignState, PortStatus, ProviderStatus,
    ConstructInspector, RoomInspection, RoomConfig,
    ConstructDeployer, RoomManifest, EnsignProfile,
    ConstructDebug, TraceStep, Render,
};

fn main() {
    // 1. Build a status dashboard
    let status = ConstructStatus {
        rooms: vec![RoomStatus {
            id: "engineering-bay".to_string(),
            ensign_state: EnsignState::Active,
            gravity: 9.81,
            deadband: 0.05,
            tile_count: 42,
        }],
        conservation: ConservationStatus::new(1000.0, 450.0, 0.05),
        providers: vec![ProviderStatus {
            name: "openai".to_string(),
            available: true,
            models: vec!["gpt-4".to_string()],
            budget_remaining: 550.0,
        }],
        ports: vec![PortStatus {
            name: "telegram".to_string(),
            connected: true,
            messages_pending: 3,
        }],
        uptime_seconds: 3600,
        total_ticks: 1_000_000,
    };

    // 2. Render the dashboard
    println!("{}", status.render());

    // 3. Inspect a room
    let inspector = ConstructInspector::new();
    let room = inspector.inspect_room("engineering-bay");
    println!("{}", room.render());

    // 4. Deploy a room
    let mut deployer = ConstructDeployer::new();
    let manifest = RoomManifest {
        room_id: "bridge-1".to_string(),
        dimensions: [10.0, 10.0, 3.0],
        max_tiles: 100,
        gravity_setting: 1.0,
        ensign_profile: None,
    };
    let id = deployer.deploy_room(manifest).unwrap();

    // 5. Attach an ensign
    let profile = EnsignProfile {
        profile_name: "standard".to_string(),
        model: "v2".to_string(),
        priority: 5,
        flags: vec!["fast".to_string()],
    };
    deployer.deploy_ensign(&id, profile).unwrap();

    // 6. Debug: record a step, then read the trace back
    let mut debug = ConstructDebug::new();
    debug.record_step(
        "msg-42",
        TraceStep {
            timestamp: 1,
            agent: "router".to_string(),
            action: "receive".to_string(),
            duration_ms: 5,
            energy_cost: 0.1,
        },
    );
    let trace = debug.trace_message("msg-42");
    for step in &trace {
        println!("{}", step.render());
    }

    // 7. Verify conservation
    assert!(debug.record_flow(1000.0, 999.999));
    let report = debug.verify_conservation();
    println!("{}", report.render());
}
```

---

## API Reference

### Status Types

#### `ConstructStatus`

The top-level dashboard.

```rust,ignore
pub struct ConstructStatus {
    pub rooms: Vec<RoomStatus>,
    pub conservation: ConservationStatus,
    pub providers: Vec<ProviderStatus>,
    pub ports: Vec<PortStatus>,
    pub uptime_seconds: u64,
    pub total_ticks: u64,
}
```

Implements `Render` → full ASCII dashboard with sections for rooms, conservation, providers, and ports.

#### `RoomStatus`

```rust,ignore
pub struct RoomStatus {
    pub id: String,
    pub ensign_state: EnsignState,
    pub gravity: f64,
    pub deadband: f64,
    pub tile_count: usize,
}
```

#### `EnsignState`

| Variant | Render |
|---------|--------|
| `Active` | `[ACTIVE]` |
| `Standby` | `[STANDBY]` |
| `Error` | `[ERROR!]` |
| `Offline` | `[OFFLINE]` |

#### `ConservationStatus`

```rust,ignore
pub struct ConservationStatus {
    pub total_budget: f64,
    pub total_spent: f64,
    pub degradation_level: f64,  // 0.0–1.0
}
```

Renders with a progress bar (`[##########----------]`).

#### `ProviderStatus`

```rust,ignore
pub struct ProviderStatus {
    pub name: String,
    pub available: bool,
    pub models: Vec<String>,
    pub budget_remaining: f64,
}
```

#### `PortStatus`

```rust,ignore
pub struct PortStatus {
    pub name: String,
    pub connected: bool,
    pub messages_pending: u64,
}
```

### Inspection Types

#### `ConstructInspector`

| Method | Returns | Description |
|--------|---------|-------------|
| `new()` | `Self` | Create an empty inspector |
| `register_room(inspection)` | `()` | Register a room inspection |
| `inspect_room(room_id)` | `RoomInspection` | Get inspection (offline default if unknown) |

#### `RoomInspection`

Deep inspection result for a single room.

```rust,ignore
pub struct RoomInspection {
    pub room_config: RoomConfig,
    pub ensign_status: EnsignState,
    pub recent_tiles: Vec<Tile>,
    pub gravity_vector: [f64; 3],
    pub deadband_status: DeadbandStatus,
    pub provenance_entries: Vec<ProvenanceEntry>,
    pub circuit_status: CircuitStatus,
    pub penrose_correlations: Vec<PenroseCorrelation>,
}
```

Implements `Render` → full inspection panel with tiles, deadband, circuit, and correlations.

#### `RoomConfig`

```rust,ignore
pub struct RoomConfig {
    pub room_id: String,
    pub dimensions: [f64; 3],
    pub max_tiles: usize,
    pub gravity_setting: f64,
}
```

#### `Tile`

```rust,ignore
pub struct Tile {
    pub id: String,
    pub content: String,
    pub timestamp: u64,
}
```

Renders as `[timestamp] id | content`.

#### `DeadbandStatus`

```rust,ignore
pub struct DeadbandStatus {
    pub active: bool,
    pub lower_bound: f64,
    pub upper_bound: f64,
    pub current_value: f64,
}
```

#### `CircuitState` / `CircuitStatus`

```rust,ignore
pub enum CircuitState { Open, Closed, Tripped, Maintenance }
pub struct CircuitStatus {
    pub state: CircuitState,
    pub load: f64,
    pub temperature: f64,
}
```

#### `PenroseCorrelation`

```rust,ignore
pub struct PenroseCorrelation {
    pub tile_a: String,
    pub tile_b: String,
    pub correlation: f64,
}
```

Renders as `tile_a <-> tile_b : 0.9500`.

#### `ProvenanceEntry`

```rust,ignore
pub struct ProvenanceEntry {
    pub source: String,
    pub action: String,
    pub timestamp: u64,
    pub checksum: String,
}
```

### Deployer Types

#### `ConstructDeployer`

| Method | Returns | Description |
|--------|---------|-------------|
| `new()` | `Self` | Create empty deployer |
| `deploy_room(config)` | `Result<String, DeployError>` | Deploy a room from manifest |
| `deploy_ensign(room_id, profile)` | `Result<String, DeployError>` | Attach an ensign to a room, replacing any before |
| `remove_room(room_id)` | `Result<(), DeployError>` | Remove a deployment |
| `list_deployments()` | `Vec<Deployment>` | All current deployments, by room id |

#### `RoomManifest`

```rust,ignore
pub struct RoomManifest {
    pub room_id: String,
    pub dimensions: [f64; 3],
    pub max_tiles: usize,
    pub gravity_setting: f64,
    pub ensign_profile: Option<EnsignProfile>,
}
```

#### `EnsignProfile`

```rust,ignore
pub struct EnsignProfile {
    pub profile_name: String,
    pub model: String,
    pub priority: u32,
    pub flags: Vec<String>,
}
```

#### `Deployment`

```rust,ignore
pub struct Deployment {
    pub room_id: String,
    pub manifest: RoomManifest,
    pub deployed_at: String,
}
```

Implements `Render`.

#### `DeployError`

| Variant | Meaning |
|---------|---------|
| `RoomNotFound(String)` | Room doesn't exist |
| `InvalidConfig(String)` | Bad configuration |
| `DeploymentFailed(String)` | Deployment failed |
| `AlreadyExists(String)` | Room already deployed |

Implements `Display` and `std::error::Error`.

### Debug Types

#### `ConstructDebug`

| Method | Returns | Description |
|--------|---------|-------------|
| `new()` | `Self` | Create debug toolkit |
| `record_step(msg_id, step)` | `()` | Keep a trace step |
| `record_flow(total_in, total_out)` | `bool` | Add energy in and out |
| `trace_message(msg_id)` | `Vec<TraceStep>` | The recorded steps (empty if none) |
| `verify_conservation()` | `ConservationReport` | Compare recorded input and output |

#### `TraceStep`

```rust,ignore
pub struct TraceStep {
    pub timestamp: u64,
    pub agent: String,
    pub action: String,
    pub duration_ms: u64,
    pub energy_cost: f64,
}
```

Renders as `[timestamp] agent action Nms X.XXJ`.

#### `ConservationReport`

```rust,ignore
pub struct ConservationReport {
    pub law_holds: bool,
    pub total_in: f64,
    pub total_out: f64,
    pub discrepancy: f64,
    pub tolerance: f64,
}
```

Renders PASS, FAIL, or UNKNOWN when nothing was recorded.

---

## How It Works

### The Render Trait

Every displayable type implements `Render`, which returns a pre-formatted ASCII string. The rendering follows a consistent pattern:

```text
+------------------------------+
| Label: value                 |
| Label: value                 |
+------------------------------+
```

Composite types (like `ConstructStatus`) embed the rendered output of their sub-types, creating nested dashboard panels.

### Progress Bars

`ConservationStatus` uses a helper `render_bar(fraction, width)` that converts a 0.0–1.0 fraction into a visual bar:

```text
[##########----------]  // 50% used, width=20
```

The bar is clamped to [0.0, 1.0] and rounded to the nearest whole cell.

### Inspector Pattern

`ConstructInspector` stores `RoomInspection` objects keyed by room ID. When you call `inspect_room()` for an unknown room, it returns a default "offline" inspection with zero values and `EnsignState::Offline`. This ensures the CLI always has something to display.

### Deployer State Machine

The deployer maintains a `HashMap<String, Deployment>`:

1. `deploy_room()` — validates room_id is non-empty and new, dimensions finite and not negative, gravity finite, then inserts, dated in Unix seconds
2. `deploy_ensign()` — validates the room exists, then attaches the profile
3. `remove_room()` — validates the room exists, then removes
4. `list_deployments()` — returns all values

### Debug Tracing

`ConstructDebug` returns what you record with `record_step` and `record_flow`. It does not watch a running system.

---

## The Math

### Conservation Verification

The debug report checks:

```text
|total_in - total_out| ≤ tolerance
```

`law_holds` is true only when something was recorded and the difference is at most 0.01.

### Deadband Control

The deadband status displays these values (it does not control anything):

```text
lower_bound ≤ current_value ≤ upper_bound
```

The "deadband" is the range where no corrective action is taken. Values within `[lower, upper]` are considered stable.

### Degradation Level

`ConservationStatus.degradation_level` is a 0.0–1.0 fraction:

```text
degradation_level = how_degraded_the_system_is
```

Rendered as a percentage in the dashboard. This feeds into the broader LAU conservation system's graceful degradation strategy.

### Penrose Correlations

The library only displays the correlation you give it, expected to be a coefficient:

```text
correlation ∈ [-1.0, 1.0]
```

Where 1.0 means tiles are perfectly correlated, -1.0 means anti-correlated, and 0.0 means no relationship. In the LAU system, these represent the non-periodic tiling relationships that underlie the Penrose-style spatial organization.

---

## Testing

The tests cover:

- All `EnsignState` and `CircuitState` variants and their render output
- `RoomStatus`, `ConservationStatus`, `ProviderStatus`, `PortStatus` rendering
- `ConservationStatus` progress bar at different fractions
- `ConstructStatus` empty and populated dashboard rendering
- `Tile`, `DeadbandStatus`, `ProvenanceEntry`, `PenroseCorrelation` serde
- `CircuitStatus` rendering with different states
- `RoomConfig`, `RoomInspection` serde and rendering
- `ConstructInspector` known-room lookup and unknown-room fallback
- `ConstructDeployer` full lifecycle: deploy, deploy ensign, list, remove
- Deployer error cases: empty ID, duplicate, not found
- `DeployError` display and `std::error::Error` implementation
- `ConstructDebug` trace (normal and empty message), conservation verification
- `TraceStep` and `ConservationReport` rendering
- Comprehensive "all renders are non-empty" coverage test
- Serde roundtrip for every serializable type

Run them:

```sh
cargo test
```

---

## License

MIT
