# QuantumQueue Rust Architecture

## 📊 Module Dependency Graph

```
┌─────────────────────────────────────────────────────────────┐
│                         main.rs                              │
│                    (Application Entry)                       │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│                        lib.rs                                │
│                  (Public API & Re-exports)                   │
└─┬───────┬───────┬───────┬───────┬─────────────────────────┬─┘
  │       │       │       │       │                         │
  ▼       ▼       ▼       ▼       ▼                         ▼
┌───┐  ┌────┐  ┌────┐  ┌────┐  ┌────┐                  ┌────┐
│cpu│  │pra │  │ ui │  │theme│ │utils│                  │...  │
└─┬─┘  └─┬──┘  └─┬──┘  └─┬──┘  └─┬──┘                  └────┘
  │      │       │       │       │
  │      │       │       │       └──────────────┐
  │      │       │       │                      │
  ▼      ▼       ▼       ▼                      ▼
```

## 🧩 CPU Module (`src/cpu/`)

```
cpu/
├── mod.rs              → Module exports
├── models.rs           → Process, SchedulingResult, ProcessMetrics
├── utils.rs            → generate_random_processes(), validate()
│
└── algorithms/
    ├── mod.rs          → Scheduler trait, SchedulerType enum
    ├── base.rs         → Base Scheduler trait definition
    │
    ├── fcfs.rs         ✅ Implemented
    ├── fcfs_priority.rs    🚧 TODO: Complete
    ├── sjf.rs          ✅ Implemented
    ├── sjf_priority.rs     🚧 TODO: Complete
    ├── srt.rs          ✅ Implemented
    ├── round_robin.rs  ✅ Implemented
    └── round_robin_priority.rs  🚧 TODO: Complete

Data Flow:
Process → Scheduler → SchedulingResult → UI
```

## 📄 PRA Module (`src/pra/`)

```
pra/
├── mod.rs              → Module exports
├── models.rs           → Frame, PageResult, PageStep
├── utils.rs            → generate_reference_string(), validate()
│
└── algorithms/
    ├── mod.rs          → PageReplacer trait, ReplacerType enum
    ├── base.rs         → Base PageReplacer trait definition
    │
    ├── fifo.rs         ✅ Implemented
    ├── lru.rs          ✅ Implemented
    ├── optimal.rs      ✅ Implemented
    ├── clock.rs        ✅ Implemented
    └── second_chance.rs ✅ Implemented

Data Flow:
Reference String → PageReplacer → PageResult → UI
```

## 🎨 UI Module (`src/ui/`)

```
ui/
├── mod.rs              → UI exports
├── app.rs              → QuantumQueueApp (main app state)
│
├── views/              → Full-page views
│   ├── cpu_view.rs     → CPU scheduling interface
│   ├── pra_view.rs     → Page replacement interface
│   ├── settings_view.rs → Settings & theme selection
│   └── help_view.rs    → Documentation & help
│
└── components/         → Reusable widgets
    ├── process_table.rs → Process input table
    └── timeline.rs     → Gantt chart visualization

UI Stack:
egui → eframe → native window
```

## 🎨 Themes Module (`src/themes/`)

```
themes/
└── mod.rs              → ThemeManager, Theme struct

Built-in Themes:
- Dark      (Default dark theme)
- Light     (Clean light theme)
- Nord      (Arctic, bluish-green palette)
- Dracula   (Purple-pink dark theme)
- Gruvbox   (Retro, warm colors)

Extensible: Add custom themes via ThemeManager
```

## 🛠️ Utils Module (`src/utils/`)

```
utils/
├── mod.rs              → Utility exports
├── config.rs           → AppConfig (load/save settings)
└── logging.rs          → Logging initialization

Config stored in:
~/.config/quantum_queue/config.json (Linux)
```

## 🔄 Data Flow Examples

### CPU Scheduling Flow
```
User Input
    │
    ▼
[Process List]
    │
    ▼
Select Algorithm
    │
    ▼
SchedulerType::create()
    │
    ▼
scheduler.schedule(&processes)
    │
    ▼
SchedulingResult {
    timeline,
    metrics,
    averages
}
    │
    ▼
Render in CPU View
    │
    ▼
Display: Gantt Chart, Metrics Table
```

### Page Replacement Flow
```
User Input
    │
    ▼
[Reference String, Frames]
    │
    ▼
Select Algorithm
    │
    ▼
ReplacerType::create()
    │
    ▼
replacer.replace(&ref_string, frames)
    │
    ▼
PageResult {
    steps,
    page_faults,
    statistics
}
    │
    ▼
Render in PRA View
    │
    ▼
Display: Steps Table, Fault Statistics
```

## 🏗️ Build & Test Structure

```
QuantumQueue/
├── src/                    → Main source code
├── tests/                  → Integration tests
│   ├── cpu_integration_tests.rs
│   └── pra_integration_tests.rs
├── benches/                → Performance benchmarks
│   └── scheduling_benchmarks.rs
├── Cargo.toml              → Dependencies & metadata
├── RUST_SKELETON.md        → Detailed documentation
├── QUICKSTART.md           → Quick start guide
├── TODO.md                 → Implementation checklist
└── build_and_run.sh        → Dev script
```

## 🎯 Trait Hierarchy

```
Scheduler Trait
    ├── schedule(&processes) → SchedulingResult
    ├── name() → &str
    └── calculate_metrics() → Vec<ProcessMetrics>
         ▲
         │ implements
         │
    ┌────┴────┬─────┬─────┬──────┬──────┬──────┐
    │         │     │     │      │      │      │
  FCFS      SJF   SRT   RR   FCFS+P  SJF+P  RR+P


PageReplacer Trait
    ├── replace(&ref_string, frames) → PageResult
    └── name() → &str
         ▲
         │ implements
         │
    ┌────┴────┬────┬─────┬──────┐
    │         │    │     │      │
  FIFO      LRU  OPT  Clock  2ndChance
```

## 📦 External Dependencies

```
GUI Layer:
    eframe ─→ egui (Immediate mode GUI)
                ↓
           Native Window

Data:
    serde ─→ serde_json (Serialization)

Utils:
    rand (Random generation)
    log + env_logger (Logging)
    dirs (Config paths)
    anyhow (Error handling)

Dev:
    criterion (Benchmarking)
```

## 🚀 Execution Flow

```
1. main()
    ↓
2. Initialize logging
    ↓
3. Load AppConfig
    ↓
4. Create eframe::NativeOptions
    ↓
5. Run eframe::run_native()
    ↓
6. Create QuantumQueueApp
    ↓
7. Event Loop:
    ├─→ update() called each frame
    ├─→ Apply theme
    ├─→ Render top panel (title bar)
    ├─→ Render sidebar (navigation)
    ├─→ Render central panel (current view)
    └─→ Handle user input
    ↓
8. On close: save()
```

## 🎓 Key Design Patterns

1. **Trait-based Polymorphism**: All algorithms implement common traits
2. **Enum Dispatch**: SchedulerType/ReplacerType for type-safe algorithm selection
3. **Immediate Mode GUI**: UI rebuilt each frame (egui pattern)
4. **Separation of Concerns**: Logic (cpu/pra) separate from UI
5. **Builder Pattern**: Used in config and options construction
6. **Result Type**: Consistent error handling with Result<T, E>

## 📈 Performance Characteristics

| Module | Complexity | Notes |
|--------|------------|-------|
| FCFS | O(n) | Simple linear scan |
| SJF | O(n²) | Selection per time unit |
| SRT | O(n²·t) | Selection per time unit |
| Round Robin | O(n·t/q) | Depends on quantum |
| FIFO | O(n·r) | Queue operations |
| LRU | O(n·r) | HashMap lookups |
| Optimal | O(n·r²) | Look-ahead search |
| Clock | O(n·r) | Circular scan |

Where:
- n = number of processes/pages
- t = total time
- q = quantum
- r = reference string length

---

This architecture provides:
✅ Clear separation of concerns
✅ Easy to test and extend
✅ Type-safe algorithm selection
✅ Modern UI with theming
✅ Cross-platform support
