use anyhow::Result;
use chrono::NaiveDate;
use macro_factor_api::client::MacroFactorClient;

#[tokio::main]
async fn main() -> Result<()> {
    let refresh_token = std::env::var("MACROFACTOR_REFRESH_TOKEN")
        .expect("Set MACROFACTOR_REFRESH_TOKEN env var");

    let mut client = MacroFactorClient::new(refresh_token);

    let user_id = client.get_user_id().await?;
    println!("User: {}\n", user_id);

    // Test: Get recent weight entries
    let start = NaiveDate::from_ymd_opt(2025, 2, 1).unwrap();
    let end = NaiveDate::from_ymd_opt(2025, 2, 15).unwrap();
    println!("=== Weight entries ({} to {}) ===", start, end);
    let weights = client.get_weight_entries(start, end).await?;
    for w in &weights {
        println!(
            "  {} — {:.1} kg ({:.1} lbs)",
            w.date,
            w.weight,
            w.weight * 2.20462
        );
    }
    println!();

    // Test: Get recent nutrition
    println!("=== Nutrition ({} to {}) ===", start, end);
    let nutrition = client.get_nutrition(start, end).await?;
    for n in &nutrition {
        println!(
            "  {} — {:.0} kcal | P:{:.0}g C:{:.0}g F:{:.0}g",
            n.date,
            n.calories.unwrap_or(0.0),
            n.protein.unwrap_or(0.0),
            n.carbs.unwrap_or(0.0),
            n.fat.unwrap_or(0.0)
        );
    }
    println!();

    // Test: Get today's food log
    let today = NaiveDate::from_ymd_opt(2026, 2, 15).unwrap();
    println!("=== Food log for {} ===", today);
    match client.get_food_log(today).await {
        Ok(foods) => {
            if foods.is_empty() {
                println!("  (no entries)");
            }
            for f in &foods {
                println!(
                    "  {}:{} — {} ({}) — {:.0} kcal",
                    f.hour.as_deref().unwrap_or("?"),
                    f.minute.as_deref().unwrap_or("?"),
                    f.name.as_deref().unwrap_or("?"),
                    f.brand.as_deref().unwrap_or("?"),
                    f.calories.unwrap_or(0.0)
                );
            }
        }
        Err(e) => println!("  Error: {}", e),
    }
    println!();

    // Test: Get recent steps
    println!("=== Steps ({} to {}) ===", start, end);
    let steps = client.get_steps(start, end).await?;
    for s in &steps {
        println!("  {} — {} steps", s.date, s.steps);
    }

    println!("\n=== Done ===");
    Ok(())
}
