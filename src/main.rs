mod stats;
mod nash;
mod diagnostic;

use axum::{
    extract::DefaultBodyLimit,
    http::StatusCode,
    middleware,
    routing::{get, post},
    Json, Router,
};
use std::net::SocketAddr;
use utoipa::OpenApi;
use crate::stats::{SimulationRequest, SimulationResponse, run_monte_carlo};

const MAX_BODY_LIMIT_BYTES: usize = 2 * 1024 * 1024;

#[tokio::main]
async fn main() {
    println!("📊 Starting bgustsimulator (Monte Carlo & Decision Service)...");

    let swagger = utoipa_swagger_ui::SwaggerUi::new("/docs")
        .url("/api/openapi.json", ApiDoc::openapi());

    // Rutas protegidas (requieren autenticación)
    let protected = Router::new()
        .route("/api/v1/simulate", post(handle_simulation))
        .route("/api/v1/simulate/nash", post(nash::handle_nash))
        .route("/api/v1/diagnostic/volume-forecast", post(diagnostic::handle_volume_forecast))
        .route("/api/v1/diagnostic/binarization", post(diagnostic::handle_binarization))
        .route_layer(middleware::from_fn(bgust_common::auth::auth_middleware));

    // Rutas públicas (/health, /docs, /api/openapi.json vía swagger)
    let public = Router::new().route("/health", get(handle_health));

    let app = public
        .merge(protected)
        .merge(swagger)
        .layer(bgust_common::config::cors_layer())
        .layer(DefaultBodyLimit::max(MAX_BODY_LIMIT_BYTES));

    let preferred = bgust_common::config::env_or("BGUST_SIMULATOR_PORT", "8002")
        .parse::<u16>()
        .unwrap_or(8002);
    let port = bgust_common::registry::bind_available(preferred, 100);
    let _ = bgust_common::registry::register_service(
        "bgustsimulator",
        &format!("http://127.0.0.1:{port}"),
        "/health",
        "/api/openapi.json",
        "Monte Carlo & Decision Service",
        &["simulator", "stats", "nash"],
    );

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("📡 Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

/// Health check público (sin autenticación).
async fn handle_health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status": "ok", "service": "bgustsimulator"}))
}

#[utoipa::path(
    post,
    path = "/api/v1/simulate",
    request_body = SimulationRequest,
    responses(
        (status = 200, description = "Monte Carlo simulation results", body = SimulationResponse),
        (status = 400, description = "Invalid simulation request"),
        (status = 500, description = "Internal task failure")
    ),
    tag = "Monte Carlo"
)]
async fn handle_simulation(
    Json(payload): Json<SimulationRequest>,
) -> Result<Json<SimulationResponse>, (StatusCode, String)> {
    println!("📊 Received simulation request: num_docs={}, base_success_rate={}", payload.num_docs, payload.base_success_rate);
    match tokio::task::spawn_blocking(move || run_monte_carlo(payload)).await {
        Ok(Ok(response)) => Ok(Json(response)),
        Ok(Err(validation_error)) => Err((StatusCode::BAD_REQUEST, validation_error)),
        Err(join_error) => Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("simulation task failed: {join_error}"),
        )),
    }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        handle_simulation,
        nash::handle_nash,
        diagnostic::handle_volume_forecast,
        diagnostic::handle_binarization,
    ),
    components(
        schemas(
            SimulationRequest,
            SimulationResponse,
            nash::NashRequest,
            nash::NashResponse,
            nash::PayoffMatrix,
            diagnostic::VolumeForecastRequest,
            diagnostic::VolumeForecastResponse,
            diagnostic::DailyForecast,
            diagnostic::BinarizationRequest,
            diagnostic::BinarizationResponse,
        )
    ),
    info(
        title = "bgustsimulator — Simulation & Diagnostic Service",
        description = "Pre-ingestion simulation and diagnostic service. Provides Monte Carlo analysis, Nash equilibrium game theory, volume-based cost forecasting, and binarization success prediction.",
        version = "0.2.0",
        contact(name = "B-GUST", email = "augustbenitogroup@gmail.com", url = "https://bgustops.com")
    ),
    servers(
        (url = "http://localhost:8002", description = "Local development"),
    ),
    tags(
        (name = "Monte Carlo", description = "Monte Carlo document processing simulation"),
        (name = "Nash", description = "Nash equilibrium game theory simulation"),
        (name = "Diagnostic", description = "Pre-ingestion diagnostic and forecasting"),
    ),
)]
struct ApiDoc;
