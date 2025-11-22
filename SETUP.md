# DATA ANALYSIS DASHBOARD - SETUP GUIDE

## A Rust-based TUI application for analyzing CSV/JSON datasets

## PROJECT STRUCTURE

look_inside/
├── Cargo.toml
├── src/
│   ├── main.rs                 # Application entry point
│   ├── core/                   # Core data structures and loading
│   │   ├── mod.rs
│   │   ├── loader.rs           # File loading and format detection
│   │   ├── analyzer.rs         # Main analysis engine
│   │   └── types.rs            # Common types and structs
│   ├── ui/                     # Terminal user interface
│   │   ├── mod.rs
│   │   ├── dashboard.rs        # Main dashboard layout
│   │   ├── components/         # Reusable UI components
│   │   │   ├── mod.rs
│   │   │   ├── data_preview.rs # Data table preview
│   │   │   ├── stats_panel.rs  # Statistics display
│   │   │   └── controls.rs     # User input controls
│   │   └── visualizations/     # Chart rendering
│   │       ├── mod.rs
│   │       ├── charts.rs       # Chart implementations
│   │       └── renderer.rs     # ASCII/Unicode rendering
│   ├── analysis/               # Analysis algorithms
│   │   ├── mod.rs
│   │   ├── statistics.rs       # Statistical calculations
│   │   ├── anomalies.rs        # Anomaly detection
│   │   ├── patterns.rs         # Pattern recognition
│   │   └── correlations.rs     # Correlation analysis
│   └── utils/                  # Utility functions
│       ├── mod.rs
│       ├── formatters.rs       # Data formatting
│       ├── validators.rs       # Input validation
│       └── config.rs           # Configuration handling
├── examples/                   # Sample data files
│   ├── sample_data.csv
│   └── sample_data.json
├── config/                     # Configuration files
│   └── default.toml
└── tests/                      # Test files
    └── test_data/

## DEPENDENCIES (Cargo.toml)

[package]
name = "lk-inside"
version = "0.1.0"
edition = "2021"

[dependencies]

### Data Processing

polars = { version = "0.35", features = ["lazy", "strings", "temporal", "describe", "pivot"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
csv = "1.3"
ndarray = "0.16"

### Statistical Analysis

statrs = "0.16"
linfa = "0.7"
rand = "0.8"

### UI Framework

ratatui = "0.25"
crossterm = "0.27"

### Async & Utilities

tokio = { version = "1.0", features = ["full"] }
rayon = "1.8"
chrono = { version = "0.4", features = ["serde"] }
regex = "1.10"
anyhow = "1.0"
thiserror = "1.0"

### Configuration

config = "0.13"
toml = "0.8"

## IMPLEMENTATION PHASES

### PHASE 1: FOUNDATION & DATA LOADING

- [ ] Set up basic project structure
- [ ] Implement file format detection (CSV/JSON)
- [ ] Create data loading with Polars
- [ ] Handle schema inference and validation
- [ ] Add basic error handling

### PHASE 2: DATA EXPLORATION & STATISTICS

- [ ] Implement data preview with pagination
- [ ] Add descriptive statistics (mean, median, mode, std dev)
- [ ] Create value counts for categorical data
- [ ] Add null value analysis
- [ ] Implement basic data filtering

### PHASE 3: TUI DASHBOARD

- [ ] Create main application loop with Crossterm
- [ ] Design dashboard layout with Ratatui
- [ ] Implement data preview component
- [ ] Add statistics panel
- [ ] Create navigation controls

### PHASE 4: VISUALIZATIONS & ANALYSIS

- [ ] Implement histogram rendering
- [ ] Add bar chart visualization
- [ ] Create correlation matrix display
- [ ] Add time series analysis (if temporal data)
- [ ] Implement data grouping and aggregation

### PHASE 5: ADVANCED FEATURES

- [ ] Add anomaly detection with Linfa
- [ ] Implement pattern recognition
- [ ] Create export functionality
- [ ] Add configuration management
- [ ] Implement performance optimizations

## KEY REFACTORING POINTS

### DATA LOADING REFACTOR

- Extract format-specific loading into separate modules
- Implement unified DataSource trait
- Add streaming support for large files
- Create caching layer for frequently accessed data

### UI COMPONENT REFACTOR

- Abstract common widget patterns
- Create reusable chart components
- Implement responsive layout system
- Add theme configuration support

### ANALYSIS ENGINE REFACTOR

- Create pluggable analysis module system
- Implement analysis result caching
- Add progress reporting for long-running operations
- Create analysis pipeline builder

## CONFIGURATION

### DEFAULT CONFIG (config/default.toml)

[ui]
theme = "dark"
page_size = 20
auto_refresh = true

[analysis]
default_sample_size = 10000
enable_anomaly_detection = true
correlation_threshold = 0.7

[visualization]
max_chart_width = 80
max_chart_height = 20
use_unicode = true

## USAGE EXAMPLES

### BASIC USAGE

cargo run -- data.csv
cargo run -- data.json

### WITH CONFIGURATION

cargo run -- --config myconfig.toml dataset.csv

### DEVELOPMENT MODE

cargo run -- --dev examples/sample_data.csv

## TESTING STRATEGY

### UNIT TESTS

- Data loading and validation
- Statistical calculations
- UI component rendering
- Configuration handling

### INTEGRATION TESTS

- End-to-end file processing
- UI interaction flows
- Analysis pipeline integration

### PERFORMANCE TESTS

- Large file handling
- Memory usage profiling
- Rendering performance

## BUILD & DEPLOYMENT

### DEVELOPMENT BUILD

cargo build

### RELEASE BUILD

cargo build --release

### CROSS-PLATFORM

## The application should work on

- Windows (with Windows Terminal recommended)
- Linux/macOS (any modern terminal)

## NEXT STEPS AFTER SETUP

1. Run `cargo new data-analyzer` to create project
2. Copy this structure and Cargo.toml dependencies
3. Start with Phase 1 implementation in `src/core/loader.rs`
4. Test with sample data files in `examples/`
5. Iterate through phases, testing each component

## PERFORMANCE CONSIDERATIONS

- Use Polars lazy evaluation for large datasets
- Implement incremental loading for files >100MB
- Cache analysis results to avoid recomputation
- Use Rayon for parallel data processing
- Monitor memory usage with `std::mem` tracking
