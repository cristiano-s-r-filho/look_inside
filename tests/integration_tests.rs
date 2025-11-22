use lk_inside::data_core::loader;
use lk_inside::data_core::analyzer::DataFrameAnalyzer;
use std::path::PathBuf;
use anyhow::Result;
use polars::prelude::*; // Use wildcard import for all prelude items

#[tokio::test]
async fn test_csv_data_loading_and_validation() -> Result<()> {
    let file_path = PathBuf::from("examples/large_sample.csv");
    let format = loader::detect_file_format(&file_path);
    let df = loader::load_data(file_path.clone(), format).await?;

    loader::validate_dataframe(&df)?;

    assert_eq!(df.height(), 20); // Based on large_sample.csv content
    assert_eq!(df.width(), 5); // id, name, value, category, timestamp
    Ok(())
}

#[tokio::test]
async fn test_json_data_loading_and_validation() -> Result<()> {
    let file_path = PathBuf::from("examples/sample_data.json");
    let format = loader::detect_file_format(&file_path);
    let df = loader::load_data(file_path.clone(), format).await?;

    loader::validate_dataframe(&df)?;

    assert_eq!(df.height(), 3); // Based on sample_data.json content
    assert_eq!(df.width(), 3); // Based on sample_data.json content
    Ok(())
}

#[tokio::test]
async fn test_data_ranking() -> Result<()> {
    let file_path = PathBuf::from("examples/large_sample.csv");
    let format = loader::detect_file_format(&file_path);
    let df = loader::load_data(file_path.clone(), format).await?;

    loader::validate_dataframe(&df)?;

    let analyzer = DataFrameAnalyzer::new(df);
    let ranked_df = analyzer.rank_by_column("value")?; // Rank by 'value' column from large_sample.csv

    assert_eq!(ranked_df.height(), 20); // Should still have 20 rows
    assert_eq!(ranked_df.width(), 5); // Should still have 5 columns

    // Assert that the 'value' column is sorted in descending order
    let values: Vec<f64> = ranked_df.column("value")?
        .f64()?
        .into_iter()
        .filter_map(|x| x)
        .collect();
    
    // Expected sorted values from large_sample.csv 'value' column in descending order
    assert_eq!(values, vec![310.10, 300.10, 260.00, 250.00, 210.75, 200.75, 185.60, 175.60, 160.20, 150.20, 130.90, 120.90, 110.50, 100.50, 100.25, 90.30, 90.25, 80.30, 60.00, 50.00]); 

    Ok(())
}

// #[test]
// fn test_descriptive_statistics() -> Result<()> {
//     let file_path = PathBuf::from("examples/sample_data.csv");
//     let format = loader::detect_file_format(&file_path);
//     let df = futures::executor::block_on(loader::load_data(&file_path, format))?;

//     const REQUIRED_COLUMNS: &[&str] = &["id", "name", "price"];
//     loader::validate_dataframe(&df, REQUIRED_COLUMNS)?;

//     let analyzer = DataFrameAnalyzer::new(df);
//     let stats_df = analyzer.get_descriptive_statistics()?; // This call will fail compilation

//     // Basic assertions (will need to be refined once the actual output is known)
//     assert_eq!(stats_df.height(), 9); // Expected rows for describe (count, mean, std, min, q1, med, q3, max, null_count)
//     assert!(stats_df.width() >= 3); // At least original columns + 'statistic' column

//     Ok(())
// }

#[test]
fn test_data_grouping_and_aggregation() -> Result<()> {
    // Create a dummy DataFrame
    let df = DataFrame::new(vec![
        polars::prelude::Series::new("category".into(), &["A", "B", "A", "C", "B"]).into(),
        polars::prelude::Series::new("value".into(), &[10, 20, 15, 5, 25]).into(),
    ])?;

    let analyzer = DataFrameAnalyzer::new(df);

    // Call the (to-be-created) group_and_aggregate method
    // This will initially cause a compilation error.
    let grouped_df = analyzer.group_and_aggregate(
        "category",
        &[("value", "sum")] // Aggregate 'value' column by 'sum'
    )?;

    // Expected output:
    // +----------+-------+
    // | category | value |
    // +----------+-------+
    // | A        | 25    |
    // | B        | 45    |
    // | C        | 5     |
    // +----------+-------+

    assert_eq!(grouped_df.height(), 3);
    assert_eq!(grouped_df.column("category").unwrap().str().unwrap().sort(false).into_series(), polars::prelude::Series::new("category".into(), &["A", "B", "C"]));
    assert_eq!(grouped_df.column("value").unwrap().i32().unwrap().sort(false).into_series(), polars::prelude::Series::new("value".into(), &[5, 25, 45]));

    Ok(())
}
