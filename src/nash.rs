use axum::Json;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct PayoffMatrix {
    pub row_label: String,
    pub col_label: String,
    pub row_payoffs: Vec<Vec<f64>>,
    pub col_payoffs: Vec<Vec<f64>>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct NashRequest {
    pub matrix: PayoffMatrix,
    pub max_iterations: Option<usize>,
    pub tolerance: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct NashResponse {
    pub row_strategy: Vec<f64>,
    pub col_strategy: Vec<f64>,
    pub row_expected_payoff: f64,
    pub col_expected_payoff: f64,
    pub iterations_used: usize,
    pub converged: bool,
}

fn fictitious_play(
    row_payoffs: &[Vec<f64>],
    col_payoffs: &[Vec<f64>],
    max_iterations: usize,
    tolerance: f64,
) -> NashResponse {
    let n_rows = row_payoffs.len();
    let n_cols = if n_rows > 0 { row_payoffs[0].len() } else { 0 };

    let mut row_counts = vec![0.0; n_rows];
    let mut col_counts = vec![0.0; n_cols];

    // Initialize with uniform strategy
    for i in 0..n_rows { row_counts[i] = 1.0; }
    for j in 0..n_cols { col_counts[j] = 1.0; }

    let mut prev_row_strat = vec![0.0; n_rows];
    let mut prev_col_strat = vec![0.0; n_cols];

    for iter in 0..max_iterations {
        for i in 0..n_rows { prev_row_strat[i] = row_counts[i]; }
        for j in 0..n_cols { prev_col_strat[j] = col_counts[j]; }

        let total_r: f64 = row_counts.iter().sum();
        let total_c: f64 = col_counts.iter().sum();

        let row_strat: Vec<f64> = row_counts.iter().map(|c| c / total_r).collect();
        let col_strat: Vec<f64> = col_counts.iter().map(|c| c / total_c).collect();

        // Best response for row player
        let mut best_row = 0;
        let mut best_row_val = f64::NEG_INFINITY;
        for i in 0..n_rows {
            let mut val = 0.0;
            for j in 0..n_cols {
                val += row_payoffs[i][j] * col_strat[j];
            }
            if val > best_row_val {
                best_row_val = val;
                best_row = i;
            }
        }

        // Best response for col player
        let mut best_col = 0;
        let mut best_col_val = f64::NEG_INFINITY;
        for j in 0..n_cols {
            let mut val = 0.0;
            for i in 0..n_rows {
                val += col_payoffs[i][j] * row_strat[i];
            }
            if val > best_col_val {
                best_col_val = val;
                best_col = j;
            }
        }

        row_counts[best_row] += 1.0;
        col_counts[best_col] += 1.0;

        // Check convergence
        let mut max_diff = 0.0;
        for i in 0..n_rows {
            let diff = (row_counts[i] / (iter as f64 + n_rows as f64)
                - prev_row_strat[i] / (iter.max(1) as f64 + n_rows as f64 - 1.0)).abs();
            if diff > max_diff { max_diff = diff; }
        }
        for j in 0..n_cols {
            let diff = (col_counts[j] / (iter as f64 + n_cols as f64)
                - prev_col_strat[j] / (iter.max(1) as f64 + n_cols as f64 - 1.0)).abs();
            if diff > max_diff { max_diff = diff; }
        }

        if max_diff < tolerance {
            let total_r = row_counts.iter().sum::<f64>();
            let total_c = col_counts.iter().sum::<f64>();
            let row_strat: Vec<f64> = row_counts.iter().map(|c| c / total_r).collect();
            let col_strat: Vec<f64> = col_counts.iter().map(|c| c / total_c).collect();

            let row_payoff = compute_expected_payoff(row_payoffs, &row_strat, &col_strat);
            let col_payoff = compute_expected_payoff(col_payoffs, &row_strat, &col_strat);

            return NashResponse {
                row_strategy: row_strat,
                col_strategy: col_strat,
                row_expected_payoff: row_payoff,
                col_expected_payoff: col_payoff,
                iterations_used: iter + 1,
                converged: true,
            };
        }
    }

    let total_r = row_counts.iter().sum::<f64>();
    let total_c = col_counts.iter().sum::<f64>();
    let row_strat: Vec<f64> = row_counts.iter().map(|c| c / total_r).collect();
    let col_strat: Vec<f64> = col_counts.iter().map(|c| c / total_c).collect();

    let row_payoff = compute_expected_payoff(row_payoffs, &row_strat, &col_strat);
    let col_payoff = compute_expected_payoff(col_payoffs, &row_strat, &col_strat);

    NashResponse {
        row_strategy: row_strat,
        col_strategy: col_strat,
        row_expected_payoff: row_payoff,
        col_expected_payoff: col_payoff,
        iterations_used: max_iterations,
        converged: false,
    }
}

fn compute_expected_payoff(payoffs: &[Vec<f64>], row_strat: &[f64], col_strat: &[f64]) -> f64 {
    let mut total = 0.0;
    for i in 0..payoffs.len() {
        for j in 0..payoffs[i].len() {
            total += payoffs[i][j] * row_strat[i] * col_strat[j];
        }
    }
    total
}

#[utoipa::path(
    post,
    path = "/api/v1/simulate/nash",
    request_body = NashRequest,
    responses(
        (status = 200, description = "Nash equilibrium computed", body = NashResponse),
        (status = 400, description = "Invalid payoff matrix"),
    ),
    tag = "Nash"
)]
pub async fn handle_nash(
    Json(payload): Json<NashRequest>,
) -> Result<Json<NashResponse>, (axum::http::StatusCode, String)> {
    let n_rows = payload.matrix.row_payoffs.len();
    if n_rows == 0 {
        return Err((axum::http::StatusCode::BAD_REQUEST, "Empty payoff matrix".to_string()));
    }

    let n_cols = payload.matrix.row_payoffs[0].len();
    if n_cols == 0 {
        return Err((axum::http::StatusCode::BAD_REQUEST, "Empty payoff columns".to_string()));
    }

    for row in &payload.matrix.row_payoffs {
        if row.len() != n_cols {
            return Err((axum::http::StatusCode::BAD_REQUEST, "Inconsistent row dimensions".to_string()));
        }
    }
    for row in &payload.matrix.col_payoffs {
        if row.len() != n_cols {
            return Err((axum::http::StatusCode::BAD_REQUEST, "Inconsistent column dimensions".to_string()));
        }
    }

    let result = fictitious_play(
        &payload.matrix.row_payoffs,
        &payload.matrix.col_payoffs,
        payload.max_iterations.unwrap_or(10000),
        payload.tolerance.unwrap_or(1e-6),
    );

    Ok(Json(result))
}
