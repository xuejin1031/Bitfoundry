use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{sync::Arc, time::Duration};
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
struct PlayerAssets {
    #[sqlx(flatten)]
    user: User,
    user_id: i64,
    gold: i64,
    total_data: i64,
    storage_capacity: i64,
    used_storage: i64,
    current_cpu: i32,
    current_ram: i32,
    gold_efficiency_level: i32,
    collector_level: i32,
}

#[derive(Clone, Serialize, sqlx::FromRow)]
struct User {
    id: i64,
    username: String,
    level: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CollectParams {
    data_amount: Option<i64>,
    risk_level: Option<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProcessParams {
    data_amount: Option<i64>,
}

#[derive(Serialize, Deserialize)]
struct MarketEvent {
    name: String,
    modifier: f64,
    description: String,
}

#[derive(Serialize, Deserialize)]
struct CrawlRequest {
    risk_level: i32,
}

#[derive(Deserialize)]
struct CrawlResponse {
    data_amount: i32,
}

#[derive(Serialize, Deserialize)]
struct ProcessRequest {
    data_amount: i32,
    cpu_level: i32,
}

#[derive(Deserialize)]
struct ProcessResponse {
    gold_gain: i32,
}

struct AppState {
    pool: PgPool,
    simulation_url: String,
    client: reqwest::Client,
}

type SharedState = Arc<AppState>;

fn internal_error(error: sqlx::Error) -> Response {
    eprintln!("Database operation failed: {error}");
    StatusCode::INTERNAL_SERVER_ERROR.into_response()
}

async fn initialize_user(pool: &PgPool, user_id: i64) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO users (id, username, password_hash, level)
         VALUES ($1, $2, 'dev-placeholder', 1)
         ON CONFLICT (id) DO NOTHING",
    )
    .bind(user_id)
    .bind(format!("player{}", user_id))
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO player_assets
         (user_id, gold, total_data, storage_capacity, used_storage, current_cpu, current_ram,
          gold_efficiency_level, collector_level)
         VALUES ($1, 100, 0, 500, 0, 1, 2, 1, 0)
         ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

const SELECT_ASSETS: &str =
    "SELECT a.user_id::bigint, gold, total_data, storage_capacity, used_storage,
    current_cpu, current_ram, COALESCE(gold_efficiency_level,1) AS gold_efficiency_level,
    COALESCE(collector_level,0) AS collector_level, u.id::bigint, username, level
    FROM player_assets a JOIN users u ON u.id = a.user_id WHERE a.user_id = $1";

async fn get_assets(pool: &PgPool, user_id: i64) -> Result<Option<PlayerAssets>, sqlx::Error> {
    sqlx::query_as(SELECT_ASSETS)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

async fn lock_assets(
    pool: &PgPool,
    id: i64,
) -> Result<(sqlx::Transaction<'_, sqlx::Postgres>, PlayerAssets), Response> {
    let mut tx = pool.begin().await.map_err(internal_error)?;
    let assets = sqlx::query_as(&format!("{SELECT_ASSETS} FOR UPDATE OF a"))
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| StatusCode::NOT_FOUND.into_response())?;
    Ok((tx, assets))
}

async fn initialize(
    Path(user_id): Path<i64>,
    State(state): State<SharedState>,
) -> Result<Json<PlayerAssets>, Response> {
    initialize_user(&state.pool, user_id)
        .await
        .map_err(internal_error)?;
    get_assets(&state.pool, user_id)
        .await
        .map_err(internal_error)?
        .map(Json)
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Player not found").into_response())
}

async fn assets(
    Path(user_id): Path<i64>,
    State(state): State<SharedState>,
) -> Result<Json<PlayerAssets>, Response> {
    get_assets(&state.pool, user_id)
        .await
        .map_err(internal_error)?
        .map(Json)
        .ok_or_else(|| (StatusCode::NOT_FOUND, "Player not found").into_response())
}

async fn collect(
    Path(user_id): Path<i64>,
    Query(params): Query<CollectParams>,
    State(state): State<SharedState>,
) -> Result<Json<PlayerAssets>, Response> {
    let (mut tx, mut assets) = lock_assets(&state.pool, user_id).await?;
    let risk_level = params.risk_level.unwrap_or(1).max(1);

    let crawl_amount = match state
        .client
        .post(format!("{}/simulate-crawl", state.simulation_url))
        .json(&CrawlRequest { risk_level })
        .send()
        .await
    {
        Ok(response) => response
            .json::<CrawlResponse>()
            .await
            .map(|r| r.data_amount as i64)
            .unwrap_or_else(|_| 25 + i64::from(risk_level - 1) * 8),
        Err(_) => 25 + i64::from(risk_level - 1) * 8,
    };
    let amount = params.data_amount.unwrap_or(crawl_amount);
    let available = (assets.storage_capacity - assets.used_storage).max(0);
    let collected = amount
        .saturating_add(assets.current_cpu as i64 * 2)
        .min(available)
        .max(0);

    assets.total_data += collected;
    assets.used_storage += collected;
    sqlx::query("UPDATE player_assets SET total_data = $1, used_storage = $2 WHERE user_id = $3")
        .bind(assets.total_data)
        .bind(assets.used_storage)
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;
    tx.commit().await.map_err(internal_error)?;
    Ok(Json(assets))
}

async fn process(
    Path(user_id): Path<i64>,
    Query(params): Query<ProcessParams>,
    State(state): State<SharedState>,
) -> Result<Json<PlayerAssets>, Response> {
    let (mut tx, mut assets) = lock_assets(&state.pool, user_id).await?;
    let requested = params.data_amount.unwrap_or(assets.total_data);
    let amount = requested.max(1).min(assets.total_data);
    if amount <= 0 {
        return Ok(Json(assets));
    }

    let gold_gain = match state
        .client
        .post(format!("{}/simulate-processing", state.simulation_url))
        .json(&ProcessRequest {
            data_amount: amount.min(i64::from(i32::MAX)) as i32,
            cpu_level: assets.current_cpu,
        })
        .send()
        .await
    {
        Ok(response) => response
            .json::<ProcessResponse>()
            .await
            .map(|r| r.gold_gain as i64)
            .unwrap_or_else(|_| {
                (amount as f64 * (1.0 + assets.current_cpu as f64 * 0.08)).round() as i64
            }),
        Err(_) => (amount as f64 * (1.0 + assets.current_cpu as f64 * 0.08)).round() as i64,
    };
    let efficiency = 1.0 + (assets.gold_efficiency_level - 1).max(0) as f64 * 0.2;
    let gold_gain = (gold_gain as f64 * efficiency).round() as i64;

    assets.total_data -= amount;
    assets.used_storage = (assets.used_storage - amount).max(0);
    assets.gold += gold_gain;
    sqlx::query(
        "UPDATE player_assets SET total_data = $1, used_storage = $2, gold = $3 WHERE user_id = $4",
    )
    .bind(assets.total_data)
    .bind(assets.used_storage)
    .bind(assets.gold)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .map_err(internal_error)?;
    tx.commit().await.map_err(internal_error)?;
    Ok(Json(assets))
}

async fn upgrade(
    Path((user_id, kind)): Path<(i64, String)>,
    State(state): State<SharedState>,
) -> Result<Json<PlayerAssets>, Response> {
    let (mut tx, mut assets) = lock_assets(&state.pool, user_id).await?;

    let (cost, valid) = match kind.as_str() {
        "cpu" => (assets.current_cpu as i64 * 100 + 200, true),
        "storage" => (assets.storage_capacity / 2 + 150, true),
        "gold-efficiency" => (assets.gold_efficiency_level as i64 * 150 + 250, true),
        "collector" => (assets.collector_level as i64 * 200 + 300, true),
        _ => (0, false),
    };
    if !valid {
        return Err((StatusCode::NOT_FOUND, "Unknown upgrade").into_response());
    }
    if assets.gold < cost {
        let label = match kind.as_str() {
            "cpu" => "CPU",
            "gold-efficiency" => "gold efficiency",
            other => other,
        };
        return Err((
            StatusCode::BAD_REQUEST,
            format!("Insufficient gold to upgrade {label}."),
        )
            .into_response());
    }

    assets.gold -= cost;
    match kind.as_str() {
        "cpu" => assets.current_cpu += 1,
        "storage" => assets.storage_capacity += 200,
        "gold-efficiency" => assets.gold_efficiency_level += 1,
        "collector" => assets.collector_level += 1,
        _ => unreachable!(),
    }
    sqlx::query(
        "UPDATE player_assets SET gold = $1, storage_capacity = $2, current_cpu = $3,
         gold_efficiency_level = $4, collector_level = $5 WHERE user_id = $6",
    )
    .bind(assets.gold)
    .bind(assets.storage_capacity)
    .bind(assets.current_cpu)
    .bind(assets.gold_efficiency_level)
    .bind(assets.collector_level)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .map_err(internal_error)?;
    tx.commit().await.map_err(internal_error)?;
    Ok(Json(assets))
}

async fn market_events(
    Path(_user_id): Path<i64>,
    State(state): State<SharedState>,
) -> Json<Vec<MarketEvent>> {
    match state
        .client
        .get(format!("{}/market-events", state.simulation_url))
        .send()
        .await
        .and_then(|response| response.error_for_status())
    {
        Ok(response) => match response.json::<Vec<MarketEvent>>().await {
            Ok(events) if !events.is_empty() => Json(events),
            _ => Json(vec![MarketEvent {
                name: "本地預設事件".into(),
                modifier: 1.0,
                description: "模擬服務目前不可用，已切換為本地預設事件。".into(),
            }]),
        },
        Err(_) => Json(vec![MarketEvent {
            name: "本地預設事件".into(),
            modifier: 1.0,
            description: "模擬服務目前不可用，已切換為本地預設事件。".into(),
        }]),
    }
}

async fn ensure_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(include_str!("../../../database/schema.sql"))
        .execute(pool)
        .await?;
    Ok(())
}

async fn tick(pool: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "WITH locked AS (
        SELECT *, GREATEST(1, total_data / 10) AS n FROM player_assets
        WHERE total_data > 0 ORDER BY user_id FOR UPDATE
    ) UPDATE player_assets a SET total_data = l.total_data - n,
        used_storage = GREATEST(0, l.used_storage - n),
        gold = l.gold + round(n * (1 + l.current_cpu * 0.05) *
            (1 + (COALESCE(l.gold_efficiency_level,1) - 1) * 0.2) * (0.9 + random() * 0.2))::bigint
        FROM locked l WHERE a.user_id = l.user_id",
    )
    .execute(&mut *tx)
    .await?;
    sqlx::query("WITH locked AS (
        SELECT *, LEAST(storage_capacity - used_storage, collector_level::bigint * 12 + current_cpu::bigint * 3) AS n
        FROM player_assets WHERE collector_level > 0 AND used_storage < storage_capacity
        ORDER BY user_id FOR UPDATE
    ) UPDATE player_assets a SET total_data = l.total_data + n, used_storage = l.used_storage + n
        FROM locked l WHERE a.user_id = l.user_id").execute(&mut *tx).await?;
    tx.commit().await
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind(
        std::env::var("BACKEND_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into()),
    )
    .await
    .expect("failed to bind backend port");
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres@localhost:5432/data_alchemist".into());
    let simulation_url =
        std::env::var("SIMULATION_URL").unwrap_or_else(|_| "http://127.0.0.1:8001".into());

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("failed to connect to PostgreSQL");
    ensure_schema(&pool)
        .await
        .expect("failed to ensure database schema");

    let state = Arc::new(AppState {
        pool,
        simulation_url,
        client: reqwest::Client::builder()
            .timeout(Duration::from_secs(3))
            .build()
            .expect("HTTP client"),
    });

    let scheduler_state = state.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(5));
        loop {
            interval.tick().await;
            if let Err(error) = tick(&scheduler_state.pool).await {
                eprintln!("Background update failed: {error}");
            }
        }
    });

    let app = Router::new()
        .route("/api/player/{userId}/initialize", post(initialize))
        .route("/api/player/{userId}/assets", get(assets))
        .route("/api/player/{userId}/collect", post(collect))
        .route("/api/player/{userId}/process", post(process))
        .route("/api/player/{userId}/market-events", get(market_events))
        .route("/api/player/{userId}/upgrade/{kind}", post(upgrade))
        .layer(
            CorsLayer::new()
                .allow_origin(
                    "http://localhost:5173"
                        .parse::<axum::http::HeaderValue>()
                        .unwrap(),
                )
                .allow_methods([axum::http::Method::GET, axum::http::Method::POST])
                .allow_headers(Any),
        )
        .with_state(state);

    axum::serve(listener, app)
        .await
        .expect("backend service stopped");
}
