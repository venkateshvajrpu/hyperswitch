//! # Cost-aware payment routing
//!
//! Given a payment `(BIN, currency, amount)` and a set of candidate connectors, pick the
//! **cheapest** connector whose recent **success rate** clears a configured floor.
//!
//! Decision boundary:
//!   1. Keep only connectors that support the payment's currency.
//!   2. Of those, keep only connectors with `success_rate >= min_success_rate` (the floor).
//!   3. Rank survivors by *total cost* for this specific amount; pick the cheapest.
//!   4. Graceful degradation: if **no** connector clears the floor, fall back to the most
//!      reliable one instead of failing the payment.
//!
//! Every decision produces a [`RoutingTrace`] that explains *why* a connector was chosen,
//! including every candidate that was considered and why it was kept or dropped. The trace is
//! `serde`-serializable so it can be logged as JSON or returned from an API endpoint.
//!
//! Cost figures and the floor are **inputs** ([`RoutingConfig`]) — they are not hardcoded in
//! the decision logic, so new connectors or repriced fees are a config change, not a code change.

use serde::{Deserialize, Serialize};

/// Cost model for a single connector, expressed the way PSPs actually price:
/// a percentage fee (in basis points) plus a flat per-transaction fee (in the currency's
/// minor units, e.g. cents/paise).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectorCost {
    /// Connector identifier, e.g. `"stripe"`, `"adyen"`, `"razorpay"`.
    pub connector: String,
    /// Percentage fee in basis points. 290 = 2.90%.
    pub percent_bps: u32,
    /// Flat fee per transaction, in minor units (e.g. 30 = $0.30 when currency is USD).
    pub flat_fee_minor: u64,
}

impl ConnectorCost {
    /// Total fee this connector would charge for `amount_minor`, in minor units.
    ///
    /// `fee = amount * percent_bps / 10_000 + flat_fee`. Integer math keeps money exact —
    /// we never represent currency as a float.
    pub fn total_fee_minor(&self, amount_minor: u64) -> u64 {
        let percent_part = amount_minor.saturating_mul(self.percent_bps as u64) / 10_000;
        percent_part.saturating_add(self.flat_fee_minor)
    }
}

/// Live health + capability for a connector, supplied by the caller (e.g. from a rolling
/// success-rate window and the connector's configured currency support).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConnectorHealth {
    pub connector: String,
    /// Recent success rate in `[0.0, 1.0]`.
    pub success_rate: f64,
    /// Currencies this connector can process, as ISO 4217 codes, e.g. `["USD", "EUR"]`.
    pub supported_currencies: Vec<String>,
}

/// The payment we are routing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PaymentContext {
    /// Card BIN (first 6–8 digits). Carried in the trace for auditability; the current rule
    /// keys on currency + amount, but BIN is where network/country rules would plug in next.
    pub bin: String,
    /// ISO 4217 currency code, e.g. `"USD"`.
    pub currency: String,
    /// Payment amount in minor units.
    pub amount_minor: u64,
}

/// Tunable policy. Comes from configuration, not code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutingConfig {
    /// Minimum acceptable success rate. Connectors below this are excluded from the
    /// cost ranking (but may still be chosen as a last-resort fallback).
    pub min_success_rate: f64,
    /// Per-connector cost table.
    pub costs: Vec<ConnectorCost>,
}

impl RoutingConfig {
    fn cost_for(&self, connector: &str) -> Option<&ConnectorCost> {
        self.costs.iter().find(|c| c.connector == connector)
    }
}

/// Why a candidate was kept or dropped during evaluation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "status")]
pub enum CandidateOutcome {
    /// Passed all gates; `total_fee_minor` is its cost for this payment.
    Eligible { total_fee_minor: u64 },
    /// Connector does not support the payment currency.
    CurrencyUnsupported,
    /// Below the success-rate floor.
    BelowSuccessFloor { success_rate: f64, floor: f64 },
    /// No cost entry configured for this connector — cannot price it, so it is skipped.
    NoCostConfigured,
}

/// One row of the decision trace: a candidate and what happened to it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CandidateEvaluation {
    pub connector: String,
    pub success_rate: f64,
    pub outcome: CandidateOutcome,
}

/// The reason the chosen connector won.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionReason {
    /// Cheapest connector among those that cleared the floor.
    LowestCostAboveFloor,
    /// No connector cleared the floor; picked the most reliable one so the payment can proceed.
    FallbackMostReliable,
}

/// Full, serializable explanation of a routing decision.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutingTrace {
    pub bin: String,
    pub currency: String,
    pub amount_minor: u64,
    pub min_success_rate: f64,
    /// Connector that was chosen, or `None` if there were no usable candidates at all.
    pub chosen: Option<String>,
    pub reason: Option<DecisionReason>,
    /// Chosen connector's total fee for this payment, if one was chosen and priced.
    pub chosen_total_fee_minor: Option<u64>,
    /// Every candidate considered, in the order supplied.
    pub candidates: Vec<CandidateEvaluation>,
}

/// Result of routing: the chosen connector (if any) plus the trace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutingDecision {
    pub chosen: Option<String>,
    pub trace: RoutingTrace,
}

/// Decide which connector to route `payment` through.
///
/// `health` lists the candidate connectors and their live state; `config` carries the floor
/// and cost table. The returned [`RoutingDecision`] always includes a full [`RoutingTrace`],
/// even when nothing could be chosen.
pub fn decide(
    payment: &PaymentContext,
    health: &[ConnectorHealth],
    config: &RoutingConfig,
) -> RoutingDecision {
    let mut candidates = Vec::with_capacity(health.len());
    // (connector, total_fee) for connectors that cleared every gate.
    let mut eligible: Vec<(String, u64)> = Vec::new();

    for h in health {
        let outcome = if !h
            .supported_currencies
            .iter()
            .any(|c| c.eq_ignore_ascii_case(&payment.currency))
        {
            CandidateOutcome::CurrencyUnsupported
        } else if h.success_rate < config.min_success_rate {
            CandidateOutcome::BelowSuccessFloor {
                success_rate: h.success_rate,
                floor: config.min_success_rate,
            }
        } else if let Some(cost) = config.cost_for(&h.connector) {
            let fee = cost.total_fee_minor(payment.amount_minor);
            eligible.push((h.connector.clone(), fee));
            CandidateOutcome::Eligible {
                total_fee_minor: fee,
            }
        } else {
            CandidateOutcome::NoCostConfigured
        };

        candidates.push(CandidateEvaluation {
            connector: h.connector.clone(),
            success_rate: h.success_rate,
            outcome,
        });
    }

    let (chosen, reason, chosen_fee) = if !eligible.is_empty() {
        // Cheapest wins. Tie-break deterministically on connector name so the choice is stable.
        eligible.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        let (name, fee) = eligible[0].clone();
        (
            Some(name),
            Some(DecisionReason::LowestCostAboveFloor),
            Some(fee),
        )
    } else {
        // Graceful degradation: nobody cleared the floor. Rather than drop the payment,
        // fall back to the most reliable currency-supporting connector.
        let best = health
            .iter()
            .filter(|h| {
                h.supported_currencies
                    .iter()
                    .any(|c| c.eq_ignore_ascii_case(&payment.currency))
            })
            .max_by(|a, b| {
                a.success_rate
                    .partial_cmp(&b.success_rate)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| b.connector.cmp(&a.connector)) // stable tie-break
            });
        match best {
            Some(h) => {
                let fee = config
                    .cost_for(&h.connector)
                    .map(|c| c.total_fee_minor(payment.amount_minor));
                (
                    Some(h.connector.clone()),
                    Some(DecisionReason::FallbackMostReliable),
                    fee,
                )
            }
            None => (None, None, None),
        }
    };

    let trace = RoutingTrace {
        bin: payment.bin.clone(),
        currency: payment.currency.clone(),
        amount_minor: payment.amount_minor,
        min_success_rate: config.min_success_rate,
        chosen: chosen.clone(),
        reason,
        chosen_total_fee_minor: chosen_fee,
        candidates,
    };

    RoutingDecision { chosen, trace }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn health(name: &str, sr: f64, currencies: &[&str]) -> ConnectorHealth {
        ConnectorHealth {
            connector: name.to_string(),
            success_rate: sr,
            supported_currencies: currencies.iter().map(|s| s.to_string()).collect(),
        }
    }

    fn cost(name: &str, bps: u32, flat: u64) -> ConnectorCost {
        ConnectorCost {
            connector: name.to_string(),
            percent_bps: bps,
            flat_fee_minor: flat,
        }
    }

    fn payment(amount: u64) -> PaymentContext {
        PaymentContext {
            bin: "411111".to_string(),
            currency: "USD".to_string(),
            amount_minor: amount,
        }
    }

    /// Happy path: two connectors both clear the floor → the cheaper one is chosen.
    #[test]
    fn chooses_cheapest_when_both_clear_floor() {
        let cfg = RoutingConfig {
            min_success_rate: 0.85,
            costs: vec![cost("stripe", 290, 30), cost("adyen", 260, 11)],
        };
        let health = vec![
            health("stripe", 0.91, &["USD"]),
            health("adyen", 0.88, &["USD"]),
        ];

        let d = decide(&payment(5000), &health, &cfg);

        // adyen: 5000*260/10000 + 11 = 130 + 11 = 141
        // stripe: 5000*290/10000 + 30 = 145 + 30 = 175  -> adyen cheaper
        assert_eq!(d.chosen.as_deref(), Some("adyen"));
        assert_eq!(d.trace.reason, Some(DecisionReason::LowestCostAboveFloor));
        assert_eq!(d.trace.chosen_total_fee_minor, Some(141));
    }

    /// Edge case: the *cheaper* connector is below the floor, so it is excluded even though it
    /// costs less — the pricier but reliable connector wins.
    #[test]
    fn excludes_cheaper_connector_below_floor() {
        let cfg = RoutingConfig {
            min_success_rate: 0.85,
            costs: vec![cost("cheapo", 100, 0), cost("adyen", 260, 11)],
        };
        let health = vec![
            health("cheapo", 0.70, &["USD"]), // cheapest, but unreliable
            health("adyen", 0.88, &["USD"]),
        ];

        let d = decide(&payment(5000), &health, &cfg);

        assert_eq!(d.chosen.as_deref(), Some("adyen"));
        assert_eq!(d.trace.reason, Some(DecisionReason::LowestCostAboveFloor));
        // cheapo must be recorded as dropped for the stated reason.
        let cheapo = d
            .trace
            .candidates
            .iter()
            .find(|c| c.connector == "cheapo")
            .unwrap();
        assert!(matches!(
            cheapo.outcome,
            CandidateOutcome::BelowSuccessFloor { .. }
        ));
    }

    /// Failure mode: NObody clears the floor → degrade gracefully to the most reliable
    /// connector instead of dropping the payment.
    #[test]
    fn falls_back_to_most_reliable_when_none_clear_floor() {
        let cfg = RoutingConfig {
            min_success_rate: 0.95,
            costs: vec![cost("stripe", 290, 30), cost("adyen", 260, 11)],
        };
        let health = vec![
            health("stripe", 0.80, &["USD"]),
            health("adyen", 0.90, &["USD"]), // highest, still below 0.95
        ];

        let d = decide(&payment(5000), &health, &cfg);

        assert_eq!(d.chosen.as_deref(), Some("adyen"));
        assert_eq!(d.trace.reason, Some(DecisionReason::FallbackMostReliable));
    }

    /// No candidate supports the currency → nothing chosen, but we still get a full trace.
    #[test]
    fn no_candidate_supports_currency() {
        let cfg = RoutingConfig {
            min_success_rate: 0.85,
            costs: vec![cost("razorpay", 200, 0)],
        };
        let health = vec![health("razorpay", 0.99, &["INR"])];

        let d = decide(&payment(5000), &health, &cfg);

        assert_eq!(d.chosen, None);
        assert_eq!(d.trace.reason, None);
        assert_eq!(d.trace.candidates.len(), 1);
    }

    /// The trace serializes to JSON (needed for log lines and the optional routing-trace API).
    #[test]
    fn trace_serializes_to_json() {
        let cfg = RoutingConfig {
            min_success_rate: 0.85,
            costs: vec![cost("adyen", 260, 11)],
        };
        let health = vec![health("adyen", 0.88, &["USD"])];

        let d = decide(&payment(5000), &health, &cfg);
        let json = serde_json::to_string(&d.trace).unwrap();
        assert!(json.contains("\"chosen\":\"adyen\""));
        assert!(json.contains("lowest_cost_above_floor"));
    }
}
