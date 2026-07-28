use axum::Json;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct VolumeForecastRequest {
    pub daily_volume: Vec<usize>,
    pub current_cost_per_doc: f64,
    pub volume_discount_rate: f64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct DailyForecast {
    pub day: usize,
    pub volume: usize,
    pub cost_per_doc: f64,
    pub daily_cost: f64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct VolumeForecastResponse {
    pub forecasts: Vec<DailyForecast>,
    pub total_volume: usize,
    pub total_cost: f64,
    pub average_cost_per_doc: f64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct BinarizationRequest {
    pub page_count: usize,
    pub dpi: f64,
    pub color_depth_bits: usize,
    pub has_images: bool,
    pub language: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct BinarizationResponse {
    pub estimated_success_rate: f64,
    pub recommended_dpi: f64,
    pub expected_processing_time_ms: f64,
    pub risk_factors: Vec<String>,
}

#[utoipa::path(
    post,
    path = "/api/v1/diagnostic/volume-forecast",
    request_body = VolumeForecastRequest,
    responses(
        (status = 200, description = "Volume-based cost forecast", body = VolumeForecastResponse),
    ),
    tag = "Diagnostic"
)]
pub async fn handle_volume_forecast(
    Json(payload): Json<VolumeForecastRequest>,
) -> Json<VolumeForecastResponse> {
    let mut forecasts = Vec::new();
    let mut total_volume = 0;
    let mut total_cost = 0.0;

    for (day, &volume) in payload.daily_volume.iter().enumerate() {
        let discount = 1.0 - (payload.volume_discount_rate * (day as f64).min(10.0) / 10.0);
        let cost_per_doc = payload.current_cost_per_doc * discount.max(0.5);
        let daily_cost = volume as f64 * cost_per_doc;

        forecasts.push(DailyForecast {
            day: day + 1,
            volume,
            cost_per_doc,
            daily_cost,
        });

        total_volume += volume;
        total_cost += daily_cost;
    }

    let avg_cost = if total_volume > 0 { total_cost / total_volume as f64 } else { 0.0 };

    Json(VolumeForecastResponse {
        forecasts,
        total_volume,
        total_cost,
        average_cost_per_doc: avg_cost,
    })
}

#[utoipa::path(
    post,
    path = "/api/v1/diagnostic/binarization",
    request_body = BinarizationRequest,
    responses(
        (status = 200, description = "Binarization success prediction", body = BinarizationResponse),
    ),
    tag = "Diagnostic"
)]
pub async fn handle_binarization(
    Json(payload): Json<BinarizationRequest>,
) -> Json<BinarizationResponse> {
    let mut risk_factors = Vec::new();

    // Base success rate
    let mut rate: f64 = 0.95;

    // Page count impact
    if payload.page_count > 50 {
        rate -= 0.15;
        risk_factors.push("High page count (>50) increases failure risk".to_string());
    } else if payload.page_count > 20 {
        rate -= 0.05;
    }

    // DPI impact
    let recommended_dpi = if payload.dpi < 200.0 {
        rate -= 0.10;
        risk_factors.push("Low DPI (<200) reduces OCR accuracy".to_string());
        300.0
    } else if payload.dpi > 600.0 {
        rate -= 0.05;
        risk_factors.push("Very high DPI (>600) may slow processing".to_string());
        300.0
    } else {
        300.0
    };

    // Color depth impact
    if payload.color_depth_bits < 8 {
        rate -= 0.08;
        risk_factors.push("Low color depth (<8 bits) may lose detail".to_string());
    }

    // Image content
    if payload.has_images {
        rate -= 0.03;
    }

    // Language complexity
    let lang_impact = match payload.language.to_lowercase().as_str() {
        "chinese" | "japanese" | "korean" => {
            risk_factors.push("CJK languages require specialized OCR".to_string());
            0.10
        }
        "arabic" => {
            risk_factors.push("Right-to-left text may need preprocessing".to_string());
            0.08
        }
        _ => 0.0,
    };
    rate -= lang_impact;

    let estimated_time = payload.page_count as f64 * (2500.0 / payload.dpi.max(1.0)) * 0.5;

    Json(BinarizationResponse {
        estimated_success_rate: rate.max(0.0).min(1.0),
        recommended_dpi,
        expected_processing_time_ms: estimated_time,
        risk_factors,
    })
}
