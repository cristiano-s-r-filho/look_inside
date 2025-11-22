# Look Inside - A Data Analysis CLI Tool (Version 0.2.5 BETA)

**⚠️ BETA RELEASE: This project is currently in beta. Features may change, and bugs may be present. Your feedback is highly appreciated! ⚠️**

"Look Inside" is a powerful command-line interface (CLI) tool written in Rust, designed for efficient data analysis and visualization directly within your terminal. It provides a robust set of features for inspecting, filtering, and performing statistical analysis on various datasets, including blockchain data, with an intuitive text-based user interface (TUI).

## Features

*   **Interactive TUI**: Navigate and interact with your data using a responsive terminal user interface built with `ratatui`.
*   **Data Loading**: Load data from various sources, including CSV, JSON, and potentially blockchain data.
*   **Data Inspection**: View datasets in a paginated, scrollable table format.
*   **Statistical Analysis**: Generate descriptive statistics for numerical columns.
*   **Value Counts**: Analyze the distribution of categorical data.
*   **Null Value Analysis**: Identify and visualize missing data points.
*   **Data Filtering**: Apply filters to narrow down your dataset for focused analysis.
*   **Visualization (Planned/Basic)**: Basic terminal-based visualizations like histograms and bar charts.
*   **Extensible**: Modular design allowing for easy addition of new data sources, analysis methods, and visualizations.

## Getting Started

### Prerequisites

To build and run "Look Inside", you need to have the following installed:

*   **Rust**: [Install Rust](https://www.rust-lang.org/tools/install)
*   **Cargo**: Rust's package manager (comes with Rust installation).

### Installation

1.  **Clone the repository**:
    ```bash
    git clone https://github.com/your-username/look-inside.git
    cd look-inside
    ```

2.  **Build the project**:
    ```bash
    cargo build --release
    ```

3.  **Run the application**:
    ```bash
    cargo run --release
    ```
    Alternatively, you can run the compiled binary:
    ```bash
    ./target/release/look-inside
    ```

## Usage

Upon launching "Look Inside", you will be greeted by a start menu. From there, you can:

*   **Load Data**: Specify a path to your data file (e.g., CSV, JSON).
*   **View Data**: Browse the loaded dataset.
*   **Perform Analysis**: Access various analytical tools like statistics, value counts, and null analysis.
*   **Filter Data**: Apply custom filters.

### Example: Loading and Analyzing a CSV file

```bash
cargo run --release -- examples/sample_data.csv
```
This command will directly load `sample_data.csv` and open the data view.

## Examples

The `examples/` directory contains sample data files (`sample_data.csv`, `sample_data.json`) that you can use to test "Look Inside". We plan to add more diverse examples, including simulated blockchain data, to showcase the tool's full capabilities.

## Contributing

We welcome contributions to "Look Inside"! Please see our `CONTRIBUTING.md` (to be created) for guidelines on how to submit pull requests, report issues, and generally help improve the project.

## License

This project is licensed under the MIT License - see the `LICENSE` file (to be created) for details.

## Contact

For questions, feedback, or support, please open an issue on our GitHub repository.
