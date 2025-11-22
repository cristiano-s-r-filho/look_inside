use polars::prelude::{DataFrame, col, lit, IntoLazy};
use anyhow::{Result, anyhow};

pub fn apply_filter(df: &DataFrame, filter_expr: &str) -> Result<DataFrame> {
    let parts: Vec<&str> = filter_expr.split_whitespace().collect();

    if parts.len() == 3 {
        let column_name = parts[0];
        let operator = parts[1];
        let value_str = parts[2];

        // We can create a Literal Expression from the value_str directly,
        // Polars' expression engine is smart enough to cast it to the column's type during evaluation.
        let literal_value_expr = lit(value_str);

        let filter_expression = match operator {
            "==" => col(column_name).eq(literal_value_expr),
            "!=" => col(column_name).neq(literal_value_expr),
            ">" => col(column_name).gt(literal_value_expr),
            ">=" => col(column_name).gt_eq(literal_value_expr),
            "<" => col(column_name).lt(literal_value_expr),
            "<=" => col(column_name).lt_eq(literal_value_expr),
            _ => return Err(anyhow!("Unsupported operator: {}", operator)),
        };

        df.clone().lazy() // Clone to allow lazy evaluation
            .filter(filter_expression)
            .collect()
            .map_err(|e| anyhow!("Failed to apply filter: {}", e))
    } else {
        Err(anyhow!("Invalid filter expression format. Expected 'column_name operator value'"))
    }
}
