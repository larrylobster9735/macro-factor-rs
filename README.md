# macro-factor-rs

Unofficial Rust client for reading [MacroFactor](https://macrofactorapp.com/) data via the Firestore REST API.

## Setup

### Getting a refresh token

MacroFactor uses Firebase Auth. To get a refresh token, use mitmproxy to intercept the sign-in flow from an iOS device:

1. Start the proxy:
   ```
   mitmdump -s capture_all.py --ignore-hosts '.*apple\.com|.*icloud\.com|.*mzstatic\.com'
   ```
2. Configure your iPhone's Wi-Fi proxy to point at your Mac's IP on port 8080
3. Install and trust the mitmproxy CA cert (visit `http://mitm.it` in Safari)
4. Sign out of MacroFactor and sign back in
5. The refresh token will be saved to `refresh_token.txt`

### Usage

```rust
use macro_factor_api::client::MacroFactorClient;
use chrono::NaiveDate;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut client = MacroFactorClient::new("your_refresh_token".to_string());

    // Get user profile
    let profile = client.get_profile().await?;

    // Get weight entries
    let start = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let end = NaiveDate::from_ymd_opt(2025, 1, 31).unwrap();
    let weights = client.get_weight_entries(start, end).await?;

    // Get nutrition summaries
    let nutrition = client.get_nutrition(start, end).await?;

    // Get food log for a specific day
    let foods = client.get_food_log(start).await?;

    // Get step counts
    let steps = client.get_steps(start, end).await?;

    Ok(())
}
```

### Examples

```bash
export MACROFACTOR_REFRESH_TOKEN=$(cat refresh_token.txt)

# Discover Firestore schema
cargo run --example discover

# Test all API methods
cargo run --example test_api

# Fetch food log for a specific day
cargo run --example fetch_day
```

## API Methods

| Method | Description |
|--------|-------------|
| `get_profile()` | User profile (name, height, weight units, goals, etc.) |
| `get_weight_entries(start, end)` | Scale entries with weight in kg |
| `get_nutrition(start, end)` | Daily summaries (calories, protein, carbs, fat, sugar, fiber) |
| `get_food_log(date)` | Individual food entries for a day |
| `get_steps(start, end)` | Daily step counts |
| `sample_collection(path, limit)` | Raw document sampling for exploration |
| `get_raw_document(path)` | Fetch any Firestore document by path |

## Firestore Schema

Data lives under `users/{uid}/`:

- **`scale/{year}`** — weight entries keyed by `MMDD`
- **`nutrition/{year}`** — daily macro summaries keyed by `MMDD`
- **`food/{YYYY-MM-DD}`** — food log entries per day
- **`steps/{year}`** — step counts keyed by `MMDD`
- **`body/{year}`** — body measurements keyed by `MMDD`
- **`customFoods/{id}`** — user-created foods and recipes
