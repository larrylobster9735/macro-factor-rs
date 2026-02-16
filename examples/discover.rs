use anyhow::Result;
use macro_factor_api::client::MacroFactorClient;

#[tokio::main]
async fn main() -> Result<()> {
    let refresh_token = std::env::var("MACROFACTOR_REFRESH_TOKEN")
        .expect("Set MACROFACTOR_REFRESH_TOKEN env var");

    let mut client = MacroFactorClient::new(refresh_token);

    let user_id = client.get_user_id().await?;
    println!("=== Authenticated as user: {} ===\n", user_id);

    // Probe common sub-collection names under the user document
    let candidates = [
        "bodyEntries",
        "body",
        "bodyMetrics",
        "weightEntries",
        "weight",
        "weights",
        "scaleEntries",
        "scale",
        "dayEntries",
        "days",
        "dailySummary",
        "dailySummaries",
        "nutritionEntries",
        "nutrition",
        "foodEntries",
        "food",
        "foodLog",
        "foods",
        "meals",
        "mealEntries",
        "goals",
        "goalEntries",
        "expenditure",
        "expenditureEntries",
        "tdee",
        "tdeeEntries",
        "macd",
        "macdEntries",
        "recipes",
        "customFoods",
        "custom",
        "favorites",
        "settings",
        "steps",
        "stepEntries",
        "activity",
        "activityEntries",
        "plates",
        "quickAdd",
    ];

    for name in &candidates {
        let path = format!("users/{}/{}", user_id, name);
        match client.sample_collection(&path, 1).await {
            Ok(docs) => {
                if docs.is_empty() {
                    println!("[EMPTY]  {}", name);
                } else {
                    println!("[FOUND]  {} ({} doc(s))", name, docs.len());
                    for doc in &docs {
                        println!(
                            "{}",
                            serde_json::to_string_pretty(doc).unwrap_or_default()
                        );
                    }
                    println!();
                }
            }
            Err(e) => {
                let err = e.to_string();
                if err.contains("404") {
                    // Collection doesn't exist
                    println!("[MISS]   {}", name);
                } else if err.contains("403") {
                    println!("[DENIED] {}", name);
                } else {
                    println!("[ERROR]  {}: {}", name, err);
                }
            }
        }
    }

    println!("\n=== Discovery complete ===");
    Ok(())
}
