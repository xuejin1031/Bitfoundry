use axum::{
    Json, Router,
    routing::{get, post},
};
use rand::{Rng, seq::SliceRandom};
use serde::{Deserialize, Serialize};

fn one() -> i64 {
    1
}

#[derive(Deserialize)]
struct CrawlRequest {
    #[serde(default = "one")]
    risk_level: i64,
}

#[derive(Deserialize)]
struct ProcessRequest {
    data_amount: i64,
    #[serde(default = "one")]
    cpu_level: i64,
}

#[derive(Serialize)]
struct CrawlResponse {
    risk_level: i64,
    success_rate: f64,
    data_amount: i64,
    message: &'static str,
}

#[derive(Serialize)]
struct ProcessResponse {
    data_amount: i64,
    cpu_level: i64,
    gold_gain: i64,
    message: &'static str,
}

#[derive(Clone, Serialize)]
struct MarketEvent {
    name: &'static str,
    modifier: f64,
    description: &'static str,
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "Data Alchemist Simulation Engine"
    }))
}

async fn market_events() -> Json<Vec<MarketEvent>> {
    let events = [
        MarketEvent {
            name: "科技黑天鵝",
            modifier: 1.35,
            description: "市場對高價值資料的需求暴增，收益顯著提升。",
        },
        MarketEvent {
            name: "數位風暴",
            modifier: 0.85,
            description: "市場出現震盪，資料變現效率暫時下降。",
        },
        MarketEvent {
            name: "雲端優化週期",
            modifier: 1.10,
            description: "系統調校完成，整體資料處理表現上升。",
        },
    ];
    let mut rng = rand::thread_rng();
    let selected: Vec<_> = (0..3)
        .map(|_| events.choose(&mut rng).unwrap().clone())
        .collect();
    Json(selected)
}

async fn simulate_crawl(Json(request): Json<CrawlRequest>) -> Json<CrawlResponse> {
    let risk_level = request.risk_level;
    let base_data = 25.0;
    let risk_bonus = (risk_level as f64 - 1.0).max(0.0) * 8.0;
    let success_rate = (0.6 + risk_level as f64 * 0.1).min(0.98);
    let jitter = rand::thread_rng().gen_range(-4.0..=4.0);

    Json(CrawlResponse {
        risk_level,
        success_rate: (success_rate * 100.0).round() / 100.0,
        data_amount: (base_data + risk_bonus + jitter).max(1.0) as i64,
        message: "模擬採集完成，資料已送回主系統。",
    })
}

async fn simulate_processing(Json(request): Json<ProcessRequest>) -> Json<ProcessResponse> {
    let base_rate = 1.0 + request.cpu_level as f64 * 0.08;
    let random_factor = rand::thread_rng().gen_range(0.9..=1.15);
    let gold_gain = (request.data_amount as f64 * base_rate * random_factor) as i64;

    Json(ProcessResponse {
        data_amount: request.data_amount,
        cpu_level: request.cpu_level,
        gold_gain,
        message: "模擬處理完成，已計算本次金幣收益。",
    })
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health))
        .route("/market-events", get(market_events))
        .route("/simulate-crawl", post(simulate_crawl))
        .route("/simulate-processing", post(simulate_processing));

    let listener = tokio::net::TcpListener::bind(
        std::env::var("SIMULATION_BIND").unwrap_or_else(|_| "127.0.0.1:8001".into()),
    )
    .await
    .expect("failed to bind simulation port");
    axum::serve(listener, app)
        .await
        .expect("simulation service stopped");
}
