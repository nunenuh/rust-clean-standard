//! Routes, handlers, wire types and error mapping in one file.

use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::modules::pricing::domain::{DiscountCode, Line, PricingError, PricingRejection, Quote};
use crate::modules::pricing::usecase::PricingUseCase;
use crate::shared::http::envelope::{Envelope, respond};
use crate::shared::http::error::{ApiError, into_response};
use crate::shared::http::extract::Json;
use crate::shared::money::Money;

pub fn routes(usecase: PricingUseCase) -> Router {
    Router::new()
        .route("/v1/pricing/quote", post(quote))
        .with_state(usecase)
}

#[derive(Debug, Deserialize)]
struct QuoteRequest {
    lines: Vec<LineRequest>,
    #[serde(default)]
    discount_code: Option<DiscountCode>,
}

/// `unit_price` is a decimal string ("12.50"), never a float.
#[derive(Debug, Deserialize)]
struct LineRequest {
    unit_price: Decimal,
    quantity: u32,
}

#[derive(Debug, Serialize)]
struct QuoteResponse {
    subtotal: Money,
    discount: Money,
    tax: Money,
    total: Money,
}

impl From<Quote> for QuoteResponse {
    fn from(q: Quote) -> Self {
        QuoteResponse {
            subtotal: q.subtotal,
            discount: q.discount,
            tax: q.tax,
            total: q.total,
        }
    }
}

async fn quote(
    State(usecase): State<PricingUseCase>,
    Json(request): Json<QuoteRequest>,
) -> Result<Response, PricingError> {
    let lines = request
        .lines
        .iter()
        .map(|l| {
            let unit_price = Money::new(l.unit_price).ok_or(PricingRejection::NegativePrice)?;
            Ok(Line {
                unit_price,
                quantity: l.quantity,
            })
        })
        .collect::<Result<Vec<_>, PricingRejection>>()?;
    let quote = usecase.quote(&lines, request.discount_code)?;
    Ok(respond(
        StatusCode::OK,
        Envelope::ok(QuoteResponse::from(quote)),
    ))
}

impl ApiError for PricingError {
    fn status(&self) -> StatusCode {
        match self {
            PricingError::Rejected(_) => StatusCode::UNPROCESSABLE_ENTITY,
        }
    }

    fn code(&self) -> &'static str {
        match self {
            PricingError::Rejected(r) => r.code(),
        }
    }
}

impl IntoResponse for PricingError {
    fn into_response(self) -> Response {
        into_response(&self)
    }
}
