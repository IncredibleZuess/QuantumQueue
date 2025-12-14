# Quick Start Guide - QuantumQueue Rust Skeleton

## 🎯 What's Been Created

A complete, compilable Rust skeleton for rewriting QuantumQueue with:

### ✅ Core Modules
1. **CPU Scheduling** (`src/cpu/`)
   - All 7 scheduling algorithms (FCFS, SJF, SRT, Round Robin, Priority variants)
   - Process and SchedulingResult models
   - Base Scheduler trait for polymorphism
   - Utility functions for process generation

2. **Page Replacement** (`src/pra/`)
   - All 5 replacement algorithms (FIFO, LRU, Optimal, Clock, Second Chance)
   - Frame and PageResult models
   - Base PageReplacer trait
   - Reference string generation utilities

3. **User Interface** (`src/ui/`)
   - Modern egui-based GUI
   - Sidebar navigation
   - CPU and PRA views
   - Settings and Help pages
   - Reusable components structure

4. **Theme System** (`src/themes/`)
   - ThemeManager with 5 built-in themes
   - Support for custom themes
   - Easy theme switching

5. **Utilities** (`src/utils/`)
   - Configuration management
   - Logging infrastructure
   - Helper functions

## 🚀 First Steps

### 1. Verify Compilation
```bash
cd /home/zuess/Documents/code/QuantumQueue
cargo check
```

### 2. Run Tests
```bash
cargo test
```

### 3. Try Running (will compile and show window)
```bash
cargo run
```

### 4. Build Optimized Version
```bash
cargo build --release
./target/release/quantum_queue
```

## 📝 Implementation Roadmap

### Phase 1: Complete Algorithms (Start Here)
The skeleton has working implementations for:
- ✅ FCFS
- ✅ Round Robin
- ✅ SJF
- ✅ SRT
- ✅ FIFO
- ✅ LRU
- ✅ Optimal
- ✅ Clock
- ✅ Second Chance

Some have "TODO" markers for enhancements. Priority implementations:
1. [fcfs_priority.rs](src/cpu/algorithms/fcfs_priority.rs) - Complete implementation
2. [round_robin_priority.rs](src/cpu/algorithms/round_robin_priority.rs) - Complete implementation
3. [sjf_priority.rs](src/cpu/algorithms/sjf_priority.rs) - Complete implementation

### Phase 2: Enhance UI
Current UI is functional but basic. Improve:
1. **Gantt Chart Visualization** - Visual timeline for CPU scheduling
2. **Frame Display** - Visual representation of memory frames for PRA
3. **Better Tables** - Enhanced process/step tables
4. **Animations** - Step-through mode with animations

### Phase 3: Polish Features
1. Export results (JSON, CSV)
2. Load themes from JSON files
3. Keyboard shortcuts
4. Algorithm comparison view
5. Statistics and charts

## 🔍 Code Organization

### Adding a New Algorithm

For CPU scheduling:
```rust
// 1. Create src/cpu/algorithms/my_algorithm.rs
use crate::cpu::algorithms::Scheduler;
use crate::cpu::models::{Process, SchedulingResult};

pub struct MyAlgorithm;

impl Scheduler for MyAlgorithm {
    fn schedule(&self, processes: &[Process]) -> SchedulingResult {
        // Your implementation
    }
    
    fn name(&self) -> &str {
        "My Algorithm"
    }
}

// 2. Add to src/cpu/algorithms/mod.rs
mod my_algorithm;
pub use my_algorithm::MyAlgorithm;

// 3. Add to SchedulerType enum
pub enum SchedulerType {
    // ... existing
    MyAlgorithm,
}
```

### Adding a New UI View

```rust
// 1. Create src/ui/views/my_view.rs
pub struct MyView { /* state */ }

impl MyView {
    pub fn render(&mut self, ui: &mut egui::Ui) {
        // Your UI code
    }
}

// 2. Add to src/ui/views/mod.rs
mod my_view;
pub use my_view::MyView;

// 3. Add to View enum in src/ui/app.rs
pub enum View {
    // ... existing
    MyView,
}
```

## 🧪 Testing

Run specific test modules:
```bash
cargo test cpu::        # CPU scheduling tests
cargo test pra::        # PRA tests
cargo test --test cpu_integration_tests
cargo test --test pra_integration_tests
```

Run benchmarks:
```bash
cargo bench
```

## 🎨 Themes

Current themes: Dark, Light, Nord, Dracula, Gruvbox

To add a new theme:
```rust
let custom_theme = Theme {
    name: "My Theme".to_string(),
    dark_mode: true,
    primary_color: [66, 135, 245],
    secondary_color: [100, 100, 100],
    background_color: [30, 30, 30],
    text_color: [255, 255, 255],
    accent_color: [255, 107, 107],
};

theme_manager.add_theme(custom_theme);
```

## 📚 Key Files

| File | Purpose |
|------|---------|
| `src/lib.rs` | Library root, re-exports |
| `src/main.rs` | Application entry point |
| `Cargo.toml` | Dependencies and config |
| `src/cpu/algorithms/mod.rs` | All CPU schedulers |
| `src/pra/algorithms/mod.rs` | All page replacers |
| `src/ui/app.rs` | Main UI application |
| `RUST_SKELETON.md` | Detailed documentation |
| `TODO.md` | Implementation checklist |

## 🔧 Development Tools

Format code:
```bash
cargo fmt
```

Lint code:
```bash
cargo clippy
```

Generate documentation:
```bash
cargo doc --open
```

Quick dev cycle:
```bash
./build_and_run.sh
```

## 💡 Tips

1. **Start Small**: Implement one algorithm at a time, test thoroughly
2. **Use Tests**: Write tests first, then implement
3. **Check Examples**: Look at working algorithms (FCFS, FIFO) as templates
4. **Profile**: Use `cargo flamegraph` to find performance bottlenecks
5. **Read Docs**: `cargo doc --open` shows all documentation

## 🆘 Troubleshooting

**Compilation errors?**
- Run `cargo clean` then `cargo build`
- Check Rust version: `rustc --version` (need 1.75+)

**UI not showing?**
- Check graphics drivers
- Try software rendering: `LIBGL_ALWAYS_SOFTWARE=1 cargo run`

**Tests failing?**
- Some algorithms have placeholder implementations
- Expected during development phase

## 📖 Next Actions

1. ✅ Skeleton is complete and compiling
2. 🔄 Implement remaining priority-based algorithms
3. 🔄 Add comprehensive tests
4. 🔄 Enhance UI visualizations
5. 🔄 Polish and optimize

## 🎓 Learning Resources

- [Rust Book](https://doc.rust-lang.org/book/)
- [egui Documentation](https://docs.rs/egui/)
- [CPU Scheduling](https://en.wikipedia.org/wiki/Scheduling_(computing))
- [Page Replacement](https://en.wikipedia.org/wiki/Page_replacement_algorithm)

---

**Ready to code!** Start with completing the priority algorithms, then move on to UI enhancements. The skeleton provides a solid foundation with proper architecture, testing, and documentation. 🚀
