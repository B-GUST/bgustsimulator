use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SimulationRequest {
    pub iterations: usize,
    pub base_success_rate: f64,
    pub token_cost_per_doc: f64,
    pub num_docs: usize,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct SimulationResponse {
    pub expected_success_rate: f64,
    pub successful_docs: usize,
    pub failed_docs: usize,
    pub estimated_total_cost: f64,
    pub confidence_95_cost_lower: f64,
    pub confidence_95_cost_upper: f64,
    pub risk_level: String,
}

pub fn run_monte_carlo(req: SimulationRequest) -> SimulationResponse {
    use rand::Rng;
    let mut rng = rand::thread_rng();

    let mut total_successes = 0;
    let mut costs = Vec::with_capacity(req.iterations);

    for _ in 0..req.iterations {
        let mut sim_successes = 0;
        let mut sim_cost = 0.0;

        for _ in 0..req.num_docs {
            let rand_val: f64 = rng.gen();
            if rand_val <= req.base_success_rate {
                sim_successes += 1;
                sim_cost += req.token_cost_per_doc;
            } else {
                // Fallar incurre en coste de tokens parcial por reintento
                sim_cost += req.token_cost_per_doc * 0.15;
            }
        }

        total_successes += sim_successes;
        costs.push(sim_cost);
    }

    let expected_success_rate = (total_successes as f64) / ((req.iterations * req.num_docs) as f64);
    let successful_docs = (req.num_docs as f64 * expected_success_rate).round() as usize;
    let failed_docs = req.num_docs - successful_docs;

    costs.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let estimated_total_cost = costs.iter().sum::<f64>() / (req.iterations as f64);

    // Intervalo de Confianza del 95% (percentiles 2.5% y 97.5%)
    let lower_idx = (req.iterations as f64 * 0.025).round() as usize;
    let upper_idx = (req.iterations as f64 * 0.975).round() as usize;
    let confidence_95_cost_lower = costs[lower_idx.min(req.iterations - 1)];
    let confidence_95_cost_upper = costs[upper_idx.min(req.iterations - 1)];

    let failure_rate = 1.0 - expected_success_rate;
    let risk_level = if failure_rate > 0.3 {
        "High".to_string()
    } else if failure_rate > 0.1 {
        "Medium".to_string()
    } else {
        "Low".to_string()
    };

    SimulationResponse {
        expected_success_rate,
        successful_docs,
        failed_docs,
        estimated_total_cost,
        confidence_95_cost_lower,
        confidence_95_cost_upper,
        risk_level,
    }
}
