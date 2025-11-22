# Look Inside - Data Analysis TUI (Version 0.2.5 BETA)

## Introduction

Look Inside is a Terminal User Interface (TUI) application built with Rust, designed for interactive data analysis. It allows users to load datasets, perform various statistical analyses, filter data, and manage their workspace state directly from the command line. This version (0.2.5) is a **BETA** release, showcasing core functionalities and ongoing development.

## Features

This application provides the following key functionalities:

*   **Data Loading**: Load datasets from CSV and JSON files. The application intelligently detects file formats based on extension.
*   **Statistical Analysis**: Access a suite of statistical tools including:
    *   Descriptive Statistics
    *   Null Value Analysis
    *   Histograms for numerical columns
    *   Bar Charts for categorical columns (value counts)
*   **Interactive Data Filtering**: Apply sophisticated filters to your datasets based on column names, operators (==, !=, >, >=, <, <=), and values (numerical or string). The guided input system simplifies the filtering process.
*   **Workspace Management**: Save and load the entire application state (workspace), including loaded data (cached efficiently), applied filters, and generated analysis results, for seamless continuation of work.
*   **Responsive TUI**: Built using `ratatui` for a dynamic and interactive command-line experience.

## Installation

To install and run Look Inside, you need to have Rust and Cargo installed on your system.

1.  **Clone the repository**:
    ```bash
    git clone https://github.com/your_repo/lk-inside.git # Replace with actual repo URL
    cd lk-inside
    ```
2.  **Build the project**:
    ```bash
    cargo build --release
    ```
3.  **Run the application**:
    ```bash
    cargo run --release
    ```

## Usage

Navigate through the application using your keyboard. The bottom bar provides context-sensitive help and keybindings for the current screen.

### Global Keybindings

These keybindings are active across most screens:

*   **`Alt+Q`**: Return to the Start Menu.
*   **`Ctrl+S`**: Navigate to the Save Workspace screen.
*   **`Ctrl+O`**: Navigate to the Load Workspace screen.
*   **`?`**: Toggle the Help screen (this documentation).
*   **`Esc`**: Exit the application.

### Screens Overview

#### Start Menu

The initial screen, offering main navigation options.

*   **Structure**: Four sections: Title (ASCII art), Description, Options list, and a Help Bar.
*   **Navigation**:
    *   **`↑↓`**: Navigate through menu items.
    *   **`Enter`**: Select a highlighted menu item (e.g., Load Data, Statistics, Filter, Exit).

#### Load Data Screen

Allows selection of a data file to load.

*   **Navigation**:
    *   **`↑↓←→`**: Navigate through files and directories.
    *   **`Enter`**: Select a file to load or enter a directory.
    *   **`Esc`**: Go back to the Start Menu.

#### Statistics View Screen

Displays various statistical analyses of your loaded dataset.

*   **Actions**:
    *   **`s`**: Generate Descriptive Statistics and Null Analysis. (Automatically attempts to generate default histogram and bar chart if applicable).
    *   **`u`**: Generate Null Analysis.
    *   **`h`**: Enter column name for Histogram generation.
    *   **`b`**: Enter column name for Bar Chart generation.
    *   **`m`**: (Currently disabled) For Correlation Matrix.
    *   **`a`**: For Anomaly Detection (WIP).
    *   **`c`**: For Clustering (WIP).
*   **Input Modes (for h, b, m, a, c)**:
    *   **Any character**: Type input.
    *   **`Backspace`**: Delete character.
    *   **`Enter`**: Confirm input.
    *   **`Esc`**: Cancel input.

#### Filter View Screen

Guides you through applying filters to your data.

*   **Input Process**:
    *   **`f`**: Initiate the filtering process.
    *   **Step 1 - Column Selection**: Enter the column name you wish to filter by.
        *   **`Enter`**: Confirm column name and proceed to condition input.
        *   **`Esc`**: Cancel and return to normal mode.
    *   **Step 2 - Condition Input**: Enter the filter condition (e.g., `>10`, `=="text"`, `<5.5`).
        *   **`Enter`**: Apply the filter.
        *   **`Esc`**: Cancel condition input and return to normal mode.

#### Save State / Load State Screens

These screens allow you to save or load the application's current workspace.

*   **Navigation**: Accessible via global keybindings (`Ctrl+S` and `Ctrl+O`).
*   **Input Modes**: Follows standard input mode for file paths.
    *   **Any character**: Type file path.
    *   **`Backspace`**: Delete character.
    *   **`Enter`**: Confirm file path.
    *   **`Esc`**: Cancel input.

#### Help Screen

Provides context-sensitive keybinding information and general application help.

*   **Navigation**: Toggle with global `?` key.

## Architecture Highlights (Brief)

*   **Rust**: Provides performance, memory safety, and concurrency.
*   **Ratatui**: A Rust library for building rich terminal user interfaces.
*   **Polars**: A highly optimized DataFrame library for efficient in-memory data manipulation and analysis.
*   **Tokio**: An asynchronous runtime for non-blocking I/O operations, ensuring a responsive user experience during data loading and processing.
*   **Modular Design**: Application logic is separated into `data_core` (data handling), `analysis` (statistical algorithms), `ui` (user interface components and screens), and `utils` (configurations).

## Work In Progress / Future Plans

*   **Correlation Matrix**: Currently disabled in the UI but the underlying code is present. Will be re-enabled and enhanced in future releases.
*   **Anomaly Detection**: Basic functionality present, but will be improved with more advanced algorithms and visualization.
*   **Clustering**: Basic K-Means implementation present, with plans for more clustering algorithms.
*   **Export Screen**: Functionality to export processed data to various formats.
*   **Enhanced Display**: Further improvements to table rendering, chart visualizations, and user feedback.

## Contributing

(Details on how to contribute will be added in a future release.)

## License

(License information will be added here.)