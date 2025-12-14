# QuantumQueue - Rust Skeleton

This is the Rust skeleton for rewriting the QuantumQueue project.

## 🏗️ Project Structure

```
src/
├── lib.rs                  # Library root with re-exports
├── main.rs                 # Application entry point
├── cpu/                    # CPU Scheduling module
│   ├── mod.rs
│   ├── models.rs          # Process, SchedulingResult, ProcessMetrics
│   ├── utils.rs           # Process generation, validation
│   └── algorithms/        # Scheduling algorithms
│       ├── mod.rs         # Scheduler trait and SchedulerType enum
│       ├── base.rs        # Base Scheduler trait
│       ├── fcfs.rs        # First Come First Served
│       ├── fcfs_priority.rs
│       ├── round_robin.rs # Round Robin with quantum
│       ├── round_robin_priority.rs
│       ├── sjf.rs         # Shortest Job First
│       ├── sjf_priority.rs
│       └── srt.rs         # Shortest Remaining Time
├── pra/                   # Page Replacement Algorithms module
│   ├── mod.rs
│   ├── models.rs          # Frame, PageResult, PageStep
│   ├── utils.rs           # Reference string generation, validation
│   └── algorithms/        # Page replacement algorithms
│       ├── mod.rs         # PageReplacer trait and ReplacerType enum
│       ├── base.rs        # Base PageReplacer trait
│       ├── fifo.rs        # First In First Out
│       ├── lru.rs         # Least Recently Used
│       ├── optimal.rs     # Optimal replacement
│       ├── clock.rs       # Clock algorithm
│       └── second_chance.rs # Second chance algorithm
├── ui/                    # User Interface module (egui)
│   ├── mod.rs
│   ├── app.rs             # Main application state and logic
│   ├── components/        # Reusable UI components
│   │   ├── mod.rs
│   │   ├── process_table.rs
│   │   └── timeline.rs
│   └── views/             # Application views/pages
│       ├── mod.rs
│       ├── cpu_view.rs    # CPU scheduling view
│       ├── pra_view.rs    # Page replacement view
│       ├── settings_view.rs # Settings page
│       └── help_view.rs   # Help/documentation page
├── themes/                # Theme management
│   └── mod.rs             # ThemeManager and Theme structs
└── utils/                 # Shared utilities
    ├── mod.rs
    ├── config.rs          # Application configuration
    └── logging.rs         # Logging utilities
```

## 🚀 Getting Started

### Prerequisites

- Rust 1.75 or higher
- Cargo (comes with Rust)

### Building the Project

```bash
# Check that everything compiles
cargo check

# Build in debug mode
cargo build

# Build in release mode (optimized)
cargo build --release

# Run the application
cargo run

# Run with release optimizations
cargo run --release
```

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run tests for a specific module
cargo test cpu::
cargo test pra::
```

### Development

```bash
# Check code without building
cargo check

# Format code
cargo fmt

# Run linter
cargo clippy

# Generate documentation
cargo doc --open
```

## 📚 Implementation Status

### ✅ Completed Structure
- [x] Project skeleton and module organization
- [x] Cargo.toml with dependencies
- [x] Data models for CPU scheduling (Process, SchedulingResult)
- [x] Data models for PRA (Frame, PageResult)
- [x] Base traits (Scheduler, PageReplacer)
- [x] Algorithm enums (SchedulerType, ReplacerType)
- [x] UI structure with egui
- [x] Theme management system
- [x] Configuration and logging utilities

### 🚧 To Be Implemented
- [ ] Complete algorithm implementations (marked with TODO)
- [ ] Enhanced UI components (Gantt charts, visualizations)
- [ ] Comprehensive tests for all algorithms
- [ ] Theme loading from JSON files
- [ ] Icon and asset loading
- [ ] Keyboard shortcuts
- [ ] Export results (JSON, CSV)
- [ ] Algorithm animations
- [ ] Comparison view (multiple algorithms side-by-side)

## 📦 Dependencies

The project uses the following main dependencies:

- **eframe/egui**: Modern, immediate-mode GUI framework
- **serde/serde_json**: Serialization for themes and config
- **rand**: Random process/page generation
- **log/env_logger**: Logging infrastructure
- **dirs**: Cross-platform config directory detection
- **anyhow/thiserror**: Error handling

## 🎨 GUI Framework Options

The skeleton currently uses **egui** (immediate mode). To switch to a different framework:

### Option 1: Iced (Declarative, Elm-inspired)
Uncomment in Cargo.toml and rewrite UI module using Iced patterns.

### Option 2: Slint (Custom UI language)
Uncomment in Cargo.toml and create .slint files for UI definitions.

## 🧪 Testing Strategy

Each module includes:
- Unit tests for data models
- Algorithm correctness tests
- Edge case handling
- Performance benchmarks (in benches/)

## 🔧 Configuration

The application stores configuration in:
- Linux: `~/.config/quantum_queue/config.json`
- macOS: `~/Library/Application Support/quantum_queue/config.json`
- Windows: `%APPDATA%\\quantum_queue\\config.json`

## 📖 Next Steps

1. **Implement Algorithms**: Complete the TODO sections in algorithm files
2. **Add Visualizations**: Enhance UI with Gantt charts and animations
3. **Write Tests**: Add comprehensive test coverage
4. **Optimize Performance**: Profile and optimize hot paths
5. **Add Features**: Export, comparison mode, tutorials
6. **Polish UI**: Custom widgets, better layouts
7. **Documentation**: Add detailed algorithm explanations

## 🤝 Contributing

When implementing features:
1. Follow the existing code structure
2. Add tests for new functionality
3. Update this README with progress
4. Use `cargo fmt` and `cargo clippy`

## 📄 License

Same as the original Python project.
