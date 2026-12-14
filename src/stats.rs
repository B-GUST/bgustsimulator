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

pub fn validate_request(req: &SimulationRequest) -> Result<(), String> {
    if !(1..=100_000).contains(&req.iterations) {
        return Err(format!(
            "iterations must be in 1..=100_000, got {}",
            req.iterations
        ));
    }
    if !(1..=1_000_000).contains(&req.num_docs) {
        return Err(format!(
            "num_docs must be in 1..=1_000_000, got {}",
            req.num_docs
        ));
    }
    match req.iterations.checked_mul(req.num_docs) {
        Some(total) if total <= 10_000_000 => {}
        Some(total) => {
            return Err(format!(
                "iterations * num_docs must be <= 10_000_000, got {total}"
            ));
        }
        None => {
            return Err("iterations * num_docs overflows usize".to_string());
        }
    }
    if !req.base_success_rate.is_finite() || !(0.0..=1.0).contains(&req.base_success_rate) {
        return Err(format!(
            "base_success_rate must be finite and in 0.0..=1.0, got {}",
            req.base_success_rate
        ));
    }
    if !req.token_cost_per_doc.is_finite() || req.token_cost_per_doc < 0.0 {
        return Err(format!(
            "token_cost_per_doc must be finite and >= 0.0, got {}",
            req.token_cost_per_doc
        ));
    }
    Ok(())
}

pub fn run_monte_carlo(req: SimulationRequest) -> Result<SimulationResponse, String> {
    validate_request(&req)?;

    use rand::Rng;
    let mut rng = rand::thread_rng();

    let total_trials = req.iterations * req.num_docs;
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

    let expected_success_rate = (total_successes as f64) / (total_trials as f64);
    let successful_docs = (req.num_docs as f64 * expected_success_rate).round() as usize;
    let failed_docs = req.num_docs - successful_docs;

    costs.sort_by(f64::total_cmp);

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

    Ok(SimulationResponse {
        expected_success_rate,
        successful_docs,
        failed_docs,
        estimated_total_cost,
        confidence_95_cost_lower,
        confidence_95_cost_upper,
        risk_level,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_request() -> SimulationRequest {
        SimulationRequest {
            iterations: 100,
            base_success_rate: 0.8,
            token_cost_per_doc: 0.05,
            num_docs: 10,
        }
    }

    #[test]
    fn rejects_zero_iterations() {
        let req = SimulationRequest {
            iterations: 0,
            ..valid_request()
        };
        assert!(run_monte_carlo(req).is_err());
    }

    #[test]
    fn rejects_zero_num_docs() {
        let req = SimulationRequest {
            num_docs: 0,
            ..valid_request()
        };
        assert!(run_monte_carlo(req).is_err());
    }

    #[test]
    fn rejects_too_many_iterations() {
        let req = SimulationRequest {
            iterations: 100_001,
            ..valid_request()
        };
        assert!(run_monte_carlo(req).is_err());
    }

    #[test]
    fn rejects_nan_base_success_rate() {
        let req = SimulationRequest {
            base_success_rate: f64::NAN,
            ..valid_request()
        };
        assert!(run_monte_carlo(req).is_err());
    }

    #[test]
    fn rejects_out_of_range_base_success_rate() {
        let req = SimulationRequest {
            base_success_rate: 1.5,
            ..valid_request()
        };
        assert!(run_monte_carlo(req).is_err());
    }

    #[test]
    fn rejects_negative_token_cost() {
        let req = SimulationRequest {
            token_cost_per_doc: -1.0,
            ..valid_request()
        };
        assert!(run_monte_carlo(req).is_err());
    }

    #[test]
    fn rejects_infinite_token_cost() {
        let req = SimulationRequest {
            token_cost_per_doc: f64::INFINITY,
            ..valid_request()
        };
        assert!(run_monte_carlo(req).is_err());
    }

    #[test]
    fn rejects_excessive_total_work() {
        let req = SimulationRequest {
            iterations: 100_000,
            num_docs: 1_000_000,
            ..valid_request()
        };
        assert!(run_monte_carlo(req).is_err());
    }

    #[test]
    fn accepts_valid_request() {
        let req = SimulationRequest {
            iterations: 100,
            num_docs: 10,
            base_success_rate: 0.8,
            token_cost_per_doc: 0.05,
        };
        let response = run_monte_carlo(req).expect("valid request must succeed");
        assert!(response.confidence_95_cost_lower <= response.confidence_95_cost_upper);
    }
}
