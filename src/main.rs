use arrow::util::pretty::pretty_format_batches;
use datafusion::arrow;
use datafusion::prelude::SessionContext;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ctx = SessionContext::new();

    let results = ctx
        // Read the source file
        .read_parquet("data/flights.parquet", Default::default())
        .await?
        // Take only the first 10 rows
        .limit(0, Some(10))?
        // Execute and collect the results
        .collect()
        .await?;

    // Format and print the results
    let pretty_results = pretty_format_batches(&results)?.to_string();
    println!("{pretty_results}");

    Ok(())
}
