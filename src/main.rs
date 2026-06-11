mod stats;

use axum::{
    routing::post,
    Json, Router,
};
use std::net::SocketAddr;
use crate::stats::{SimulationRequest, SimulationResponse, run_monte_carlo};

#[tokio::main]
async fn main() {
    println!("📊 Starting bgustsimulator (Monte Carlo & Decision Service)...");

    // Construir router con endpoint de simulación
    let app = Router::new()
        .route("/api/v1/simulate", post(handle_simulation));

    let addr = SocketAddr::from(([127, 0, 0, 1], 8002));
    println!("📡 Listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn handle_simulation(
    Json(payload): Json<SimulationRequest>,
) -> Json<SimulationResponse> {
    println!("📊 Received simulation request: num_docs={}, base_success_rate={}", payload.num_docs, payload.base_success_rate);
    let response = run_monte_carlo(payload);
    Json(response)
}
