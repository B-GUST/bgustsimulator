mod stats;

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

    // Construir router con endpoint de simulación
    let app = Router::new()
        .merge(swagger)
        .route("/api/v1/simulate", post(handle_simulation));

    let addr = SocketAddr::from(([127, 0, 0, 1], 8002));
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
    )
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
    ),
    components(
        schemas(
            SimulationRequest,
            SimulationResponse,
        )
    ),
    info(
        title = "bgustsimulator — Monte Carlo & Decision Service",
        description = "Pre-ingestion simulation service for Monte Carlo analysis of document processing costs, success rates, and risk assessment.",
        version = "0.1.0",
        contact(name = "B-GUST", email = "augustbenitogroup@gmail.com", url = "https://bgustops.com")
    ),
    servers(
        (url = "http://localhost:8002", description = "Local development"),
    ),
)]
struct ApiDoc;
