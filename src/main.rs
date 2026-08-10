mod stats;
mod nash;
mod diagnostic;

use axum::{
    routing::post,
    Json, Router,
};
use std::net::SocketAddr;
use utoipa::OpenApi;
use crate::stats::{SimulationRequest, SimulationResponse, run_monte_carlo};

#[tokio::main]
async fn main() {
    println!("📊 Starting bgustsimulator (Monte Carlo & Decision Service)...");

    let swagger = utoipa_swagger_ui::SwaggerUi::new("/docs")
        .url("/api/openapi.json", ApiDoc::openapi());

    let app = Router::new()
        .merge(swagger)
        .route("/api/v1/simulate", post(handle_simulation))
        .route("/api/v1/simulate/nash", post(nash::handle_nash))
        .route("/api/v1/diagnostic/volume-forecast", post(diagnostic::handle_volume_forecast))
        .route("/api/v1/diagnostic/binarization", post(diagnostic::handle_binarization));

    let preferred = bgust_common::config::env_or("BGUST_SIMULATOR_PORT", "8002")
        .parse::<u16>()
        .unwrap_or(8002);
    let port = bgust_common::registry::bind_available(preferred, 100);
    let _ = bgust_common::registry::register_service(
        "bgustsimulator",
        &format!("http://127.0.0.1:{port}"),
        "/docs",
        "/api/openapi.json",
        "Monte Carlo & Decision Service",
        &["simulator", "stats", "nash"],
    );

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("📡 Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[utoipa::path(
    post,
    path = "/api/v1/simulate",
    request_body = SimulationRequest,
    responses(
        (status = 200, description = "Monte Carlo simulation results", body = SimulationResponse)
    ),
    tag = "Monte Carlo"
)]
async fn handle_simulation(
    Json(payload): Json<SimulationRequest>,
) -> Json<SimulationResponse> {
    println!("📊 Received simulation request: num_docs={}, base_success_rate={}", payload.num_docs, payload.base_success_rate);
    let response = run_monte_carlo(payload);
    Json(response)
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
