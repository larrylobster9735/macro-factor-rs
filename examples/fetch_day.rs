use anyhow::Result;
use chrono::NaiveDate;
use macro_factor_api::client::MacroFactorClient;

#[tokio::main]
async fn main() -> Result<()> {
    let refresh_token = std::env::var("MACROFACTOR_REFRESH_TOKEN")
        .expect("Set MACROFACTOR_REFRESH_TOKEN env var");

    let mut client = MacroFactorClient::new(refresh_token);
    let date = NaiveDate::from_ymd_opt(2026, 2, 5).unwrap();

    println!("=== Food log for {} ===", date);
    let foods = client.get_food_log(date).await?;
    if foods.is_empty() {
        println!("  (no entries)");
    }
    for f in &foods {
        println!(
            "  {}:{:02} — {} ({}) — {:.0} kcal | P:{:.0}g C:{:.0}g F:{:.0}g",
            f.hour.as_deref().unwrap_or("?"),
            f.minute.as_deref().unwrap_or("0").parse::<u32>().unwrap_or(0),
            f.name.as_deref().unwrap_or("?"),
            f.brand.as_deref().unwrap_or("?"),
            f.calories.unwrap_or(0.0),
            f.protein.unwrap_or(0.0),
            f.carbs.unwrap_or(0.0),
            f.fat.unwrap_or(0.0),
        );
    }

    // Also check raw document
    let uid = client.get_user_id().await?;
    println!("\n=== Raw document ===");
    let raw = client.get_raw_document(&format!("users/{}/food/2026-02-05", uid)).await?;
    println!("{}", serde_json::to_string_pretty(&raw)?);

    Ok(())
}
